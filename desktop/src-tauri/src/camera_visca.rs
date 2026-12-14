use std::{
    net::{Ipv4Addr, SocketAddrV4},
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};
use tokio::{net::UdpSocket, time::timeout};

const OFFLINE: &str = "Ngoại tuyến hoặc không có phản hồi VISCA qua UDP 52381.";
const INVALID: &str = "Phản hồi VISCA không hợp lệ.";
static SEQUENCE: AtomicU32 = AtomicU32::new(1);

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
pub struct Reading {
    vendor: u16,
    model: u16,
    rom: u16,
    backlight: bool,
}

// One connected ephemeral socket per operation, independent of the panel listener.
pub(super) async fn exchange(socket: &UdpSocket, payload: &[u8]) -> Result<Vec<u8>, String> {
    let seq = SEQUENCE.fetch_add(1, Ordering::Relaxed).to_be_bytes();
    let inquiry = payload[1] == 9;
    // CAM_VersionInq is a VISCA device setting command (Sony FR7 command list).
    let kind = match (payload[1], payload[2]) {
        (9, 0) => 0x20,
        (9, _) => 0x10,
        _ => 0,
    };
    let mut request = vec![1, kind, 0, payload.len() as u8];
    request.extend(seq);
    request.extend(payload);
    timeout(Duration::from_millis(1500), async {
        socket.send(&request).await.map_err(|_| OFFLINE)?;
        let mut buf = [0; 64];
        let mut ack = None;
        loop {
            let n = socket.recv(&mut buf).await.map_err(|_| OFFLINE)?;
            if n < 8 || buf[4..8] != seq {
                continue;
            }
            if buf[..4] != [1, 17, 0, (n - 8) as u8] {
                return Err(INVALID.into());
            }
            match &buf[8..n] {
                [0x90, 0x60..=0x6f, code, 0xff] => {
                    return Err(format!("Camera từ chối lệnh VISCA (0x{code:02X})."))
                }
                [0x90, 0x50, data @ .., 0xff] if inquiry => return Ok(data.to_vec()),
                [0x90, s @ 0x41..=0x4f, 0xff] if !inquiry => ack = Some(s & 15),
                [0x90, s @ 0x51..=0x5f, 0xff] if !inquiry && ack.is_none_or(|a| a == s & 15) => {
                    return Ok(vec![])
                }
                _ => return Err(INVALID.into()),
            }
        }
    })
    .await
    .map_err(|_| OFFLINE)?
}

async fn backlight(socket: &UdpSocket) -> Result<bool, String> {
    match exchange(socket, &[0x81, 9, 4, 0x33, 0xff])
        .await?
        .as_slice()
    {
        [2] => Ok(true),
        [3] => Ok(false),
        _ => Err(INVALID.into()),
    }
}

async fn operate(
    socket: &UdpSocket,
    previous: Option<Reading>,
    check: impl Fn() -> Result<(), String>,
) -> Result<Reading, String> {
    let data = exchange(socket, &[0x81, 9, 0, 2, 0xff]).await?;
    let [a, b, c, d, e, f, _] = data[..] else {
        return Err(INVALID.into());
    };
    let mut reading = Reading {
        vendor: u16::from_be_bytes([a, b]),
        model: u16::from_be_bytes([c, d]),
        rom: u16::from_be_bytes([e, f]),
        backlight: backlight(socket).await?,
    };
    if let Some(old) = previous {
        if old != reading {
            return Err("Thiết bị hoặc bù sáng đã thay đổi. Đọc lại VISCA.".into());
        }
        check()?;
        let value = if old.backlight { 3 } else { 2 };
        exchange(socket, &[0x81, 1, 4, 0x33, value, 0xff]).await?;
        reading.backlight = backlight(socket).await?;
        if reading.backlight == old.backlight {
            return Err("Camera chưa đổi bù sáng. Kiểm tra chế độ phơi sáng.".into());
        }
    }
    check()?;
    Ok(reading)
}

#[tauri::command]
pub async fn camera_visca(
    state: tauri::State<'_, crate::Shared>,
    device: u64,
    version: u64,
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
    previous: Option<Reading>,
) -> Result<Reading, String> {
    let lookup = || {
        state
            .lock()
            .unwrap()
            .lab
            .settings
            .registry
            .visca_target(device, version)
    };
    let (target, serial) = lookup()?;
    crate::identity::check_lan(index, ip, prefix, target)?;
    if previous.is_some() {
        if let Some(expected) = serial {
            if crate::identity::camera_identity(index, ip, prefix, target)
                .await?
                .serial
                != expected
            {
                return Err("Serial ONVIF không khớp. Đã chặn lệnh VISCA.".into());
            }
        }
    }
    let socket = UdpSocket::bind((ip, 0))
        .await
        .map_err(|_| "Chọn lại card mạng.")?;
    socket
        .connect(SocketAddrV4::new(target, 52381))
        .await
        .map_err(|_| OFFLINE)?;
    operate(&socket, previous, || lookup().map(|_| ())).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::async_runtime::block_on;

    fn pair() -> (UdpSocket, UdpSocket) {
        block_on(async {
            let client = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            client.connect(server.local_addr().unwrap()).await.unwrap();
            server.connect(client.local_addr().unwrap()).await.unwrap();
            (client, server)
        })
    }

    async fn reply(server: &UdpSocket, kind: u8, payload: &[u8], responses: &[&[u8]]) {
        let mut buf = [0; 64];
        let n = timeout(Duration::from_secs(3), server.recv(&mut buf))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(buf[..4], [1, kind, 0, payload.len() as u8]);
        assert_eq!(&buf[8..n], payload);
        for body in responses {
            let mut frame = vec![1, 17, 0, body.len() as u8];
            frame.extend_from_slice(&buf[4..8]);
            frame.extend_from_slice(body);
            frame[7] ^= 1;
            server.send(&frame).await.unwrap();
            frame[7] ^= 1;
            server.send(&frame).await.unwrap();
        }
    }

    async fn read(server: &UdpSocket, value: u8) {
        reply(
            server,
            16,
            &[0x81, 9, 4, 0x33, 255],
            &[&[144, 80, value, 255]],
        )
        .await;
    }

    #[test]
    fn read_change_restore_and_reject_stale_state() {
        let (client, server) = pair();
        let peer = std::thread::spawn(move || {
            block_on(async {
                for (before, after) in [(3, None), (3, Some(2)), (2, Some(3)), (2, None)] {
                    reply(
                        &server,
                        32,
                        &[129, 9, 0, 2, 255],
                        &[&[144, 80, 0, 1, 5, 30, 1, 2, 2, 255]],
                    )
                    .await;
                    read(&server, before).await;
                    if let Some(value) = after {
                        reply(
                            &server,
                            0,
                            &[129, 1, 4, 51, value, 255],
                            &[&[144, 65, 255], &[144, 81, 255]],
                        )
                        .await;
                        read(&server, value).await;
                    }
                }
            })
        });
        let mut previous = None;
        for expected in [false, true, false] {
            let result = block_on(operate(&client, previous, || Ok(()))).unwrap();
            assert_eq!(
                (result.vendor, result.model, result.rom, result.backlight),
                (1, 0x051e, 0x0102, expected)
            );
            previous = Some(result);
        }
        assert!(block_on(operate(&client, previous, || Ok(())))
            .unwrap_err()
            .contains("đã thay đổi"));
        peer.join().unwrap();
    }

    #[test]
    fn camera_error_and_invalid_value() {
        let (client, server) = pair();
        let peer = std::thread::spawn(move || {
            block_on(async {
                reply(&server, 16, &[129, 9, 4, 51, 255], &[&[144, 96, 65, 255]]).await;
                read(&server, 4).await;
            })
        });
        assert!(block_on(backlight(&client)).unwrap_err().contains("0x41"));
        assert_eq!(block_on(backlight(&client)).unwrap_err(), INVALID);
        peer.join().unwrap();
    }

    #[test]
    fn timeout_does_not_resend() {
        let (client, server) = pair();
        assert_eq!(block_on(backlight(&client)).unwrap_err(), OFFLINE);
        block_on(server.recv(&mut [0; 64])).unwrap();
        assert!(server.try_recv(&mut [0; 64]).is_err());
    }
}
