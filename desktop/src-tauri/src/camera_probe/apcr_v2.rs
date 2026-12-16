//! Direct APC-R telemetry and motion. The V2 link uses wire revision 1 in Middle Control 4.2.0.
pub mod motion;
use super::*;
use std::{io::ErrorKind, net::UdpSocket, sync::Mutex, time::Instant};
use uuid::Uuid;

const PORT: u16 = 11582;
const LOST: &str = "Mất telemetry V2. Kiểm tra IP, firmware và cổng UDP 11582.";
const WAITING: &str = "Đang chờ telemetry V2…";
const EXPIRED: &str = "Phiên telemetry đã hết hạn. Bật lại theo dõi.";
const IDLE: Duration = Duration::from_secs(2);

fn crc(bytes: &[u8]) -> u16 {
    let mut value = 0x3aa3u16;
    for &byte in bytes {
        value ^= u16::from(byte);
        for _ in 0..8 {
            value = (value >> 1) ^ if value & 1 != 0 { 0xa001 } else { 0 };
        }
    }
    value
}

fn subscription(port: u16) -> [u8; 9] {
    let [lo, hi] = port.to_le_bytes();
    let mut frame = [0xac, 0x71, 1, 1, lo, hi, 30, 0, 0];
    let checksum = crc(&frame[..7]);
    frame[7..].copy_from_slice(&checksum.to_le_bytes());
    frame
}

#[derive(Debug)]
struct Sample {
    seq: u16,
    flags: u16,
    angles: [i16; 3],
    lens: [Option<i16>; 3],
    camera: Option<u8>,
    battery: Option<u8>,
    temperature: Option<i8>,
    system: Option<u8>,
    limits: Option<[u8; 6]>,
}

fn decode(frame: &[u8]) -> Option<Sample> {
    if frame.len() < 16 || !frame.starts_with(&[0xac, 0x71, 1, 2]) {
        return None;
    }
    let (body, sum) = frame.split_at(frame.len() - 2);
    if crc(body).to_le_bytes() != sum {
        return None;
    }
    let p = &body[4..];
    let signed = |i: usize| Some(i16::from_le_bytes(p.get(i..i + 2)?.try_into().ok()?));
    let limits = match p.get(20..27) {
        Some(&[1, a, b, c, d, e, f]) => Some([
            a.min(155),
            b.min(90),
            c.min(180),
            d.min(180),
            e.min(30),
            f.min(30),
        ]),
        _ => None,
    };
    Some(Sample {
        seq: u16::from_le_bytes([p[0], p[1]]),
        flags: u16::from_le_bytes([p[2], p[3]]),
        angles: [signed(4)?, signed(6)?, signed(8)?],
        lens: [signed(10), signed(12), signed(14)],
        camera: p.get(16).copied(),
        battery: p.get(17).copied(),
        temperature: p.get(18).map(|n| *n as i8),
        system: p.get(19).copied(),
        limits,
    })
}

impl Sample {
    fn display(&self) -> String {
        let can = self.flags & 1 != 0;
        let sleeping = self.system.is_some_and(|s| s & 1 != 0);
        let mut fields = vec![
            format!("V2 #{}", self.seq),
            if can {
                "CAN đã kết nối"
            } else {
                "CAN đã ngắt"
            }
            .to_owned(),
            if self.flags & 2 != 0 {
                "Camera BLE đã gắn"
            } else {
                "Camera BLE chưa gắn"
            }
            .to_owned(),
        ];
        if sleeping {
            fields.push("Đang ngủ".into());
        }
        if can && !sleeping {
            for (name, n) in ["Pan", "Tilt", "Roll"].into_iter().zip(self.angles) {
                fields.push(format!("{name} {:.1}°", f64::from(n) / 10.));
            }
            for (name, value) in ["Zoom", "Focus", "Iris"].into_iter().zip(self.lens) {
                if let Some(n) = value {
                    fields.push(format!("{name} {n}"));
                }
            }
        }
        if let Some(n) = self.battery {
            fields.push(format!("Pin {n}"));
        }
        if let Some(n) = self.temperature {
            fields.push(format!("{n} °C"));
        }
        if let Some(n) = self.camera {
            fields.push(format!("Camera 0x{n:02X}"));
        }
        if let Some(n) = self.system {
            fields.push(format!("Hệ thống 0x{n:02X}"));
        }
        if let Some([t, b, r, l, x, y]) = self.limits {
            fields.push(format!(
                "Giới hạn (°) Tilt +{t}/−{b}, Pan +{r}/−{l}, Roll +{x}/−{y}"
            ));
        }
        fields.join(" · ")
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Owner {
    pub id: Uuid,
    pub device: u64,
    pub cam: u8,
    pub version: u64,
    pub index: u32,
    pub local: Ipv4Addr,
    pub prefix: u8,
    pub target: SocketAddrV4,
}

struct Stream {
    owner: Owner,
    socket: UdpSocket,
    next_sub: Instant,
    last_poll: Instant,
    last_valid: Instant,
    sample: Option<Sample>,
    motion: motion::Motion,
}

impl Stream {
    fn open(owner: Owner, port: u16, now: Instant) -> ReadResult<Self> {
        let socket = UdpSocket::bind((owner.local, port))
            .map_err(|_| "Không mở được UDP 11582. Đóng ứng dụng đang giữ cổng.")?;
        socket.set_nonblocking(true).map_err(|_| OFFLINE)?;
        Ok(Self {
            owner,
            socket,
            next_sub: now,
            last_poll: now,
            last_valid: now,
            sample: None,
            motion: Default::default(),
        })
    }

    fn poll(&mut self, now: Instant) -> ReadResult<String> {
        if now.duration_since(self.last_poll) >= motion::FRESH && self.motion.last.is_some() {
            self.release(self.motion.press)?;
        }
        if now.duration_since(self.last_poll) >= IDLE {
            return Err(EXPIRED);
        }
        self.last_poll = now;
        if now >= self.next_sub {
            let port = self.socket.local_addr().map_err(|_| OFFLINE)?.port();
            self.socket
                .send_to(&subscription(port), self.owner.target)
                .map_err(|_| OFFLINE)?;
            self.next_sub += Duration::from_secs(1);
        }
        // The original receiver identifies the sender by IP, not its UDP source port.
        let mut buf = [0; 512];
        for _ in 0..128 {
            let (n, from) = match self.socket.recv_from(&mut buf) {
                Ok(v) => v,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => return Err(LOST),
            };
            if from.ip() != *self.owner.target.ip() || n == buf.len() {
                continue;
            }
            let Some(value) = decode(&buf[..n]) else {
                continue;
            };
            if self
                .sample
                .as_ref()
                .is_some_and(|prev| !matches!(value.seq.wrapping_sub(prev.seq), 1..=32767))
            {
                continue;
            }
            if self.motion.last.is_some()
                && (value.flags & 1 == 0 || value.system.is_some_and(|n| n & 1 != 0))
            {
                self.release(self.motion.press)?;
            }
            self.sample = Some(value);
            self.last_valid = now;
        }
        if self.motion.last.is_some() && !self.permitted(now, "velocity") {
            self.release(self.motion.press)?;
        }
        let age = now.duration_since(self.last_valid);
        if age >= Duration::from_millis(1500) {
            return Err(LOST);
        }
        match &self.sample {
            None => Ok(WAITING.into()),
            Some(_) if age >= Duration::from_millis(250) => {
                Ok("Telemetry V2 bị trễ, đang chờ mẫu mới…".into())
            }
            Some(sample) => Ok(sample.display()),
        }
    }
}

// Only one receiver owns UDP 11582. A delayed stop cannot close a replacement stream.
static LIVE: Mutex<Option<Stream>> = Mutex::new(None);

pub fn shutdown() {
    *LIVE.lock().unwrap() = None;
}

#[tauri::command]
pub fn stop_apcr_v2(token: String) {
    if let Ok(id) = Uuid::parse_str(&token) {
        let mut live = LIVE.lock().unwrap();
        if live.as_ref().is_some_and(|s| s.owner.id == id) {
            *live = None;
        }
    }
}

pub(super) fn read(
    owner: Owner,
    start: bool,
    drive: Option<motion::Drive>,
) -> ReadResult<serde_json::Value> {
    let mut live = LIVE.lock().unwrap();
    let now = Instant::now();
    if start {
        if live.is_some() {
            return Err("UDP 11582 đang theo dõi một phiên APC-R khác.");
        }
        let id = owner.id;
        *live = Some(Stream::open(owner, PORT, now)?);
        // Release the socket even when a WebView disappears without sending stop.
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(motion::TICK).await;
                let mut live = LIVE.lock().unwrap();
                let Some(s) = live.as_mut().filter(|s| s.owner.id == id) else {
                    break;
                };
                s.watchdog(Instant::now());
                if s.last_poll.elapsed() >= IDLE {
                    *live = None;
                    break;
                }
            }
        });
    } else if live.as_ref().is_none_or(|s| s.owner != owner) {
        return Err(EXPIRED);
    }
    let s = live.as_mut().ok_or(EXPIRED)?;
    let result = s.poll(now).and_then(|text| {
        if let Some(d) = drive {
            s.drive(d, now)?;
        }
        Ok(serde_json::json!({
            "text":text,
            "ready":s.permitted(now,"velocity"),
            "wake":s.permitted(now,"wake"),
            "ble":s.permitted(now,"ble_rescan"),
            "stopping":s.motion.zeros>0,
            "released":s.motion.released
        }))
    });
    if result.is_err() {
        *live = None
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    // Synthetic wire vectors calculated independently of the driver.
    const BASIC: [u8; 16] = [
        0xac, 0x71, 1, 2, 255, 255, 3, 0, 123, 0, 211, 255, 10, 0, 0x29, 0x72,
    ];
    pub(super) const NO_CAN: [u8; 16] = [
        0xac, 0x71, 1, 2, 0, 0, 2, 0, 123, 0, 211, 255, 10, 0, 0x98, 0xb9,
    ];
    pub(super) const FULL: [u8; 33] = [
        0xac, 0x71, 1, 2, 1, 0, 3, 0, 123, 0, 211, 255, 10, 0, 0, 16, 69, 3, 28, 0, 128, 90, 251,
        0, 1, 80, 40, 120, 120, 20, 20, 0x40, 0x61,
    ];

    #[test]
    fn subscription_and_frame_integrity() {
        assert_eq!(
            subscription(PORT),
            [0xac, 0x71, 1, 1, 0x3e, 0x2d, 30, 0x30, 0x13]
        );
        for i in 0..BASIC.len() {
            assert!(decode(&BASIC[..i]).is_none());
            let mut damaged = BASIC;
            damaged[i] ^= 1;
            assert!(decode(&damaged).is_none());
        }
        for i in 0..4 {
            let mut foreign = BASIC;
            foreign[i] ^= 1;
            let sum = crc(&foreign[..14]);
            foreign[14..].copy_from_slice(&sum.to_le_bytes());
            assert!(decode(&foreign).is_none());
        }
    }

    #[test]
    fn optional_fields_and_can_are_independent() {
        let short = decode(&BASIC).unwrap();
        assert_eq!(short.seq, 65535);
        assert_eq!(short.angles, [123, -45, 10]);
        assert_eq!(short.lens, [None; 3]);
        assert_eq!(short.system, None);
        assert_eq!(short.limits, None);
        assert!(short.display().contains("Tilt -4.5°"));
        let offline = decode(&NO_CAN).unwrap().display();
        assert!(offline.contains("CAN đã ngắt") && offline.contains("BLE đã gắn"));
        assert!(!offline.contains("Pan "));
        let full = decode(&FULL).unwrap();
        assert_eq!(full.lens, [Some(4096), Some(837), Some(28)]);
        assert_eq!(full.camera, Some(128));
        assert_eq!(full.battery, Some(90));
        assert_eq!(full.temperature, Some(-5));
        assert_eq!(full.limits, Some([80, 40, 120, 120, 20, 20]));
        let mut asleep = FULL;
        asleep[23] = 1;
        asleep[25..31].fill(255);
        let sum = crc(&asleep[..31]);
        asleep[31..].copy_from_slice(&sum.to_le_bytes());
        let sample = decode(&asleep).unwrap();
        assert_eq!(sample.limits, Some([155, 90, 180, 180, 30, 30]));
        assert!(sample.display().contains("Đang ngủ"));
        assert!(!sample.display().contains("Pan 12.3"));
    }

    pub(super) fn owner(target: SocketAddrV4) -> Owner {
        Owner {
            id: Uuid::new_v4(),
            device: 3,
            cam: 1,
            version: 4,
            index: 7,
            local: Ipv4Addr::LOCALHOST,
            prefix: 8,
            target,
        }
    }

    #[test]
    fn loopback_renews_filters_and_times_out() {
        let ip = Ipv4Addr::LOCALHOST;
        let device = UdpSocket::bind((ip, 0)).unwrap();
        device
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let addr = SocketAddrV4::new(ip, device.local_addr().unwrap().port());
        let start = Instant::now();
        let mut stream = Stream::open(owner(addr), 0, start).unwrap();
        let local = stream.socket.local_addr().unwrap();
        assert!(Stream::open(owner(addr), local.port(), start).is_err());
        let receive = || {
            let mut buf = [0; 32];
            let (n, from) = device.recv_from(&mut buf).unwrap();
            assert_eq!(from, local);
            assert_eq!(buf[..n], subscription(local.port()));
        };
        let poll = |s: &mut Stream, ms| s.poll(start + Duration::from_millis(ms));
        assert_eq!(poll(&mut stream, 0).unwrap(), WAITING);
        receive();
        let other = UdpSocket::bind((Ipv4Addr::new(127, 0, 0, 2), 0)).unwrap();
        other.send_to(&FULL, local).unwrap();
        device.send_to(b"APCR123|not binary", local).unwrap();
        device.send_to(&BASIC, local).unwrap();
        assert!(poll(&mut stream, 100).unwrap().contains("V2 #65535"));
        device.send_to(&NO_CAN, local).unwrap();
        device.send_to(&BASIC, local).unwrap();
        assert!(poll(&mut stream, 200).unwrap().contains("CAN đã ngắt"));
        device.send_to(&FULL, local).unwrap();
        assert!(poll(&mut stream, 300).unwrap().contains("Zoom 4096"));
        device.send_to(&FULL, local).unwrap();
        assert!(poll(&mut stream, 550).unwrap().contains("bị trễ"));
        poll(&mut stream, 1000).unwrap();
        receive();
        assert_eq!(poll(&mut stream, 1800), Err(LOST));
        drop(stream);
        UdpSocket::bind(local).unwrap();
    }

    #[test]
    fn stop_only_releases_its_own_session() {
        let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 2390);
        let key = owner(addr);
        let id = key.id;
        let start = Instant::now();
        let stream = Stream::open(key, 0, start).unwrap();
        let local = stream.socket.local_addr().unwrap();
        *LIVE.lock().unwrap() = Some(stream);
        stop_apcr_v2(Uuid::new_v4().to_string());
        let mut wrong = owner(addr);
        wrong.id = id;
        wrong.cam = 2;
        assert_eq!(read(wrong, false, None), Err(EXPIRED));
        assert!(LIVE.lock().unwrap().is_some());
        stop_apcr_v2(id.to_string());
        assert!(LIVE.lock().unwrap().is_none());
        UdpSocket::bind(local).unwrap();
    }
}
