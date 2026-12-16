use super::super::control::{UNCERTAIN, UNSUPPORTED};
use super::*;

pub(super) const TICK: Duration = Duration::from_millis(66);
pub(super) const FRESH: Duration = Duration::from_millis(250);
const BLOCKED: &str = "Cần telemetry mới, CAN đã kết nối và gimbal đang thức.";

#[derive(serde::Deserialize)]
pub(crate) struct Drive {
    press: u32,
    axes: [i16; 4],
}

// V2 Control carries all four signed velocities in a single frame, mask 0x0f.
fn frame(axes: [i16; 4]) -> [u8; 15] {
    let mut data = [0; 15];
    data[..5].copy_from_slice(&[0xac, 0x71, 1, 3, 15]);
    for (pair, value) in data[5..13].as_chunks_mut::<2>().0.iter_mut().zip(axes) {
        *pair = value.to_le_bytes();
    }
    let sum = crc(&data[..13]);
    data[13..].copy_from_slice(&sum.to_le_bytes());
    data
}

#[derive(Default)]
pub(super) struct Motion {
    pub(super) press: u32,
    pub(super) released: u32,
    pub(super) last: Option<Instant>,
    pub(super) zeros: u8,
}

impl Stream {
    fn send_velocity(&self, axes: [i16; 4]) -> ReadResult<()> {
        self.socket
            .send_to(&frame(axes), self.owner.target)
            .map_err(|_| UNCERTAIN)?;
        Ok(())
    }
    pub(super) fn permitted(&self, now: Instant, op: &str) -> bool {
        let Some(s) = &self.sample else { return false };
        if now.duration_since(self.last_valid) >= FRESH {
            return false;
        }
        match op {
            "ble_rescan" => true,
            "wake" => s.system.is_none_or(|n| n & 1 != 0),
            _ => s.flags & 1 != 0 && s.system.is_none_or(|n| n & 1 == 0),
        }
    }
    pub(super) fn drive(&mut self, d: Drive, now: Instant) -> ReadResult<()> {
        // A release can overtake an IPC call already in flight.
        if d.press <= self.motion.released || d.press < self.motion.press {
            return Ok(());
        }
        if d.axes[..3].iter().any(|v| v.unsigned_abs() > 2024)
            || d.axes[3].unsigned_abs() > 2048
            || d.axes == [0; 4]
        {
            return Err(UNSUPPORTED);
        }
        self.motion.press = d.press;
        if !self.permitted(now, "velocity")
            || self
                .motion
                .last
                .is_some_and(|t| now.duration_since(t) >= FRESH)
        {
            self.release(d.press)?;
            return Ok(());
        }
        self.motion.last = Some(now);
        self.motion.zeros = 0;
        self.send_velocity(d.axes)
    }
    fn zero(&mut self) -> ReadResult<()> {
        self.motion.zeros -= 1;
        self.send_velocity([0; 4])
    }
    pub(super) fn release(&mut self, press: u32) -> ReadResult<()> {
        if press < self.motion.press {
            return Ok(());
        }
        self.motion.released = self.motion.released.max(press);
        if self.motion.last.take().is_some() {
            self.motion.zeros = 15;
            self.zero()?;
        }
        Ok(())
    }
    pub(super) fn watchdog(&mut self, now: Instant) {
        if self
            .motion
            .last
            .is_some_and(|t| now.duration_since(t) >= FRESH || !self.permitted(now, "velocity"))
        {
            let _ = self.release(self.motion.press);
        } else if self.motion.zeros > 0 {
            let _ = self.zero();
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // Flush remaining stops before relinquishing the original NIC and port.
        let _ = self.release(self.motion.press);
        while self.motion.zeros > 0 {
            let _ = self.zero();
        }
    }
}

#[tauri::command]
pub fn halt_apcr_v2(token: String, press: u32, force: bool) -> Result<(), String> {
    let id = Uuid::parse_str(&token).map_err(|_| INVALID)?;
    let mut live = LIVE.lock().unwrap();
    if let Some(stream) = live.as_mut().filter(|s| s.owner.id == id) {
        let idle = stream.motion.last.is_none();
        // Invalidate outstanding presses even when the first zero datagram fails.
        stream.release(press)?;
        if force && idle && press >= stream.motion.press {
            stream.motion.zeros = 15;
            stream.zero()?;
        }
    }
    Ok(())
}

fn path(op: &str) -> ReadResult<&'static str> {
    match op {
        "center" => Ok("ptz/recenter"),
        "track" => Ok("ptz/track"),
        "calibrate" => Ok("gimbal/calibrate"),
        "sleep" => Ok("gimbal/sleep"),
        "wake" => Ok("gimbal/wake"),
        "ble_rescan" => Ok("system/ble/rescan"),
        _ => Err(UNSUPPORTED),
    }
}

pub(in crate::camera_probe) async fn action(owner: &Owner, op: &str) -> ReadResult<String> {
    let endpoint = path(op)?;
    let client = http_client(owner.local)?;
    {
        let mut live = LIVE.lock().unwrap();
        let s = live.as_mut().filter(|s| s.owner == *owner).ok_or(EXPIRED)?;
        let now = Instant::now();
        s.poll(now)?;
        if s.motion.last.is_some() || s.motion.zeros > 0 {
            return Err("Chờ gimbal dừng trước khi gửi lệnh.");
        }
        if !s.permitted(now, op) {
            return Err(BLOCKED);
        }
    }
    post(&client, SocketAddrV4::new(*owner.target.ip(), 80), endpoint).await
}
async fn post(client: &Client, addr: SocketAddrV4, endpoint: &str) -> ReadResult<String> {
    let response = client
        .post(format!("http://{addr}/api/v1/{endpoint}"))
        .send()
        .await
        .map_err(|_| UNCERTAIN)?;
    if !response.status().is_success() {
        return Err("APC-R từ chối lệnh REST. Kiểm tra firmware và trạng thái gimbal.");
    }
    Ok("APC-R đã nhận lệnh REST. Kiểm tra kết quả trên thiết bị.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    const STOP: [u8; 15] = [0xac, 0x71, 1, 3, 15, 0, 0, 0, 0, 0, 0, 0, 0, 0x45, 0xe8];
    const MOVE: [u8; 15] = [
        0xac, 0x71, 1, 3, 15, 128, 0, 128, 255, 1, 0, 0, 252, 0x47, 0xe1,
    ];

    fn drive(press: u32) -> Drive {
        Drive {
            press,
            axes: [128, -128, 1, -1024],
        }
    }
    fn pair() -> (Stream, UdpSocket, Instant) {
        let now = Instant::now();
        let ip = Ipv4Addr::LOCALHOST;
        let peer = UdpSocket::bind((ip, 0)).unwrap();
        peer.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        let addr = SocketAddrV4::new(ip, peer.local_addr().unwrap().port());
        let mut s = Stream::open(super::super::tests::owner(addr), 0, now).unwrap();
        s.sample = decode(&super::super::tests::FULL);
        s.next_sub = now + Duration::from_secs(1);
        (s, peer, now)
    }
    fn receive(peer: &UdpSocket, expected: [u8; 15]) {
        let mut bytes = [0; 32];
        let n = peer.recv(&mut bytes).unwrap();
        assert_eq!(bytes[..n], expected)
    }
    fn empty(peer: &UdpSocket) {
        peer.set_nonblocking(true).unwrap();
        assert_eq!(
            peer.recv(&mut [0; 32]).unwrap_err().kind(),
            ErrorKind::WouldBlock
        );
    }
    #[test]
    fn combined_velocity_and_release_burst() {
        let (mut s, peer, now) = pair();
        s.drive(drive(1), now).unwrap();
        receive(&peer, MOVE);
        s.release(1).unwrap();
        receive(&peer, STOP);
        for n in 1..=14 {
            s.watchdog(now + TICK * n);
            receive(&peer, STOP);
        }
        s.watchdog(now + TICK * 15);
        s.release(2).unwrap();
        s.drive(drive(2), now + TICK * 16).unwrap();
        empty(&peer);
    }
    #[test]
    fn closing_a_moving_session_flushes_stop_to_its_original_peer() {
        let (mut s, peer, now) = pair();
        s.drive(drive(1), now).unwrap();
        receive(&peer, MOVE);
        drop(s);
        for _ in 0..15 {
            receive(&peer, STOP);
        }
        empty(&peer);
    }

    #[test]
    fn watchdog_and_can_loss_require_a_new_press() {
        let (mut s, peer, now) = pair();
        s.drive(drive(1), now).unwrap();
        receive(&peer, MOVE);
        let later = now + FRESH;
        s.watchdog(later);
        receive(&peer, STOP);
        s.last_valid = later;
        s.drive(drive(1), later).unwrap();
        s.drive(drive(2), later).unwrap();
        receive(&peer, MOVE);
        s.release(1).unwrap();
        let sample = s.sample.as_mut().unwrap();
        sample.seq = 65535;
        peer.send_to(&super::super::tests::NO_CAN, s.socket.local_addr().unwrap())
            .unwrap();
        s.poll(later + TICK).unwrap();
        receive(&peer, STOP);
        assert!(!s.permitted(later + TICK, "velocity"));
        assert!(s.permitted(later + TICK, "ble_rescan"));
        drop(s);
        for _ in 0..14 {
            receive(&peer, STOP)
        }
        empty(&peer);
    }
    #[test]
    fn refuse_stale_sleep_and_invalid_speed() {
        let (mut s, peer, now) = pair();
        for axes in [
            [0; 4],
            [2025, 0, 0, 0],
            [0, -2025, 0, 0],
            [0, 0, i16::MIN, 0],
            [0, 0, 0, 2049],
        ] {
            assert_eq!(s.drive(Drive { press: 1, axes }, now), Err(UNSUPPORTED));
        }
        s.drive(drive(1), now + FRESH).unwrap();
        s.last_valid = now + FRESH;
        s.sample.as_mut().unwrap().system = Some(1);
        assert!(s.permitted(now + FRESH, "wake"));
        assert!(!s.permitted(now + FRESH, "center"));
        s.drive(drive(2), now + FRESH).unwrap();
        empty(&peer);
    }
    #[test]
    fn discrete_commands_are_empty_post_requests_without_retries() {
        tauri::async_runtime::block_on(async {
            use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
            let ip = Ipv4Addr::LOCALHOST;
            let srv = tokio::net::TcpListener::bind((ip, 0)).await.unwrap();
            let addr = SocketAddrV4::new(ip, srv.local_addr().unwrap().port());
            let client = http_client(ip).unwrap();
            assert!(path("restart").is_err());
            for (op, url, ok) in [
                ("center", "ptz/recenter", true),
                ("track", "ptz/track", true),
                ("calibrate", "gimbal/calibrate", true),
                ("sleep", "gimbal/sleep", true),
                ("wake", "gimbal/wake", true),
                ("ble_rescan", "system/ble/rescan", true),
                ("center", "ptz/recenter", false),
            ] {
                let endpoint = path(op).unwrap();
                let client = client.clone();
                let task =
                    tauri::async_runtime::spawn(async move { post(&client, addr, endpoint).await });
                let (mut socket, _) = tokio::time::timeout(Duration::from_secs(2), srv.accept())
                    .await
                    .unwrap()
                    .unwrap();
                let mut lines = BufReader::new(&mut socket).lines();
                assert_eq!(
                    lines.next_line().await.unwrap().unwrap(),
                    format!("POST /api/v1/{url} HTTP/1.1")
                );
                while let Some(line) = lines.next_line().await.unwrap() {
                    if line.is_empty() {
                        break;
                    }
                    if line.to_ascii_lowercase().starts_with("content-length:") {
                        assert!(line.ends_with(" 0"));
                    }
                }
                let status = if ok {
                    "204 No Content"
                } else {
                    "403 Forbidden"
                };
                socket
                    .write_all(
                        format!(
                            "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        )
                        .as_bytes(),
                    )
                    .await
                    .unwrap();
                assert_eq!(task.await.unwrap().is_ok(), ok);
            }
        });
    }
}
