use super::*;
use serde_json::Value;
use tokio::net::UdpSocket;

fn flag(v: &str) -> Option<&'static str> {
    match v {
        "1" | "true" => Some("Đã kết nối"),
        "0" | "false" => Some("Đã ngắt"),
        _ => None,
    }
}

fn legacy(body: &str, target: Ipv4Addr) -> ReadResult<Report> {
    let parts: Vec<_> = body
        .trim_end_matches(['\r', '\n', '\0'])
        .split('|')
        .collect();
    if !(6..20).contains(&parts.len())
        || !parts[0].starts_with("APCR")
        || parts[3].parse::<Ipv4Addr>().ok() != Some(target)
    {
        return Err(INVALID);
    }
    let mut r = Report {
        serial: Some(clean(parts[0])?),
        firmware: Some(clean(parts[4])?),
        ..Report::default()
    };
    r.values.push(("LAN APC-R", clean(parts[2])?));
    if let Ok(name) = clean(parts[1]) {
        r.values.push(("Tên", name))
    }
    if let Some(v) = flag(parts[5]) {
        r.values.push(("Bluetooth", v.into()))
    }
    if let Some(id) = parts.get(6).and_then(|v| v.parse::<u8>().ok()) {
        r.values.push(("CAM trên APC-R", id.to_string()))
    }
    if let Some(v) = parts.get(7).and_then(|s| flag(s)) {
        r.values.push(("Gimbal · CAN", v.into()))
    }
    if parts.get(8) == Some(&"2") {
        r.model = Some("APC-R Mini Lite".into())
    }
    Ok(r)
}

async fn udp(local: Ipv4Addr, addr: SocketAddrV4, source: u16) -> ReadResult<Report> {
    let socket = UdpSocket::bind((local, source))
        .await
        .map_err(|_| "Không mở được UDP 11582. Kiểm tra ứng dụng đang dùng cổng.")?;
    socket.send_to(b"okAPCR", addr).await.map_err(|_| INVALID)?;
    tokio::time::timeout(Duration::from_millis(1500), async {
        let mut buf = [0; 1024];
        loop {
            let (n, from) = socket.recv_from(&mut buf).await.map_err(|_| INVALID)?;
            if from.ip() != *addr.ip() || n == buf.len() {
                continue;
            }
            if let Some(r) = std::str::from_utf8(&buf[..n])
                .ok()
                .and_then(|s| legacy(s, *addr.ip()).ok())
            {
                return Ok(r);
            }
        }
    })
    .await
    .map_err(|_| "Không nhận được trạng thái APC-R qua UDP 2390.")?
}

fn number(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str()?.parse().ok())
}
fn status(body: &str) -> ReadResult<Report> {
    let v: Value = serde_json::from_str(body).map_err(|_| INVALID)?;
    let mut r = Report::default();
    let get = |k: &str| clean(v[k].as_str().ok_or(INVALID)?);
    r.firmware = Some(get("version").or_else(|_| get("firmware"))?);
    if v.get("serial").is_some() {
        r.serial = Some(get("serial")?)
    }
    let lan = get("interface")?;
    let ble = flag(&v["ble"].to_string())
        .or_else(|| flag(v["ble"].as_str()?))
        .ok_or(INVALID)?;
    r.values.push(("LAN APC-R", lan));
    r.values.push(("Bluetooth", ble.into()));
    if let Ok(name) = get("name") {
        r.values.push(("Tên", name))
    }
    if let Some(db) = number(&v["rssi"]) {
        r.values.push(("RSSI", format!("{db} dBm")))
    }
    if let Some(id) = camera_id(&v) {
        r.values.push(("CAM trên APC-R", id))
    }
    Ok(r)
}
fn camera_id(v: &Value) -> Option<String> {
    let id = number(&v["camId"]).or_else(|| number(&v["camid"]))?;
    (1..=255).contains(&id).then(|| id.to_string())
}
fn state(r: &mut Report, body: &str) -> ReadResult<()> {
    let v: Value = serde_json::from_str(body).map_err(|_| INVALID)?;
    let id = camera_id(&v).ok_or(INVALID)?;
    r.values.retain(|(k, _)| *k != "CAM trên APC-R");
    r.values.push(("CAM trên APC-R", id));
    for (key, label) in [
        ("recording", "Ghi hình"),
        ("tallyBrightness", "Độ sáng tally"),
        ("joystickMode", "Chế độ joystick"),
        ("maxTransitionMs", "Chuyển cảnh tối đa (ms)"),
    ] {
        if let Some(n) = number(&v[key]) {
            r.values.push((label, n.to_string()))
        }
    }
    Ok(())
}

pub(super) async fn read(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    datagram: SocketAddrV4,
    source: u16,
) -> ReadResult<Report> {
    let legacy = udp(local, datagram, source).await;
    let client = http_client(local)?;
    let rest = get(&client, addr, "/api/v1/status")
        .await
        .and_then(|s| status(&s));
    let mut r = merge(rest, legacy)?;
    if let Err(e) = get(&client, addr, "/api/v1/state")
        .await
        .and_then(|body| state(&mut r, &body))
    {
        r.values.push(("REST state", e.into()))
    }
    Ok(r)
}

fn merge(rest: ReadResult<Report>, legacy: ReadResult<Report>) -> ReadResult<Report> {
    const UNREACHABLE:&str="Không nhận được trạng thái APC-R hợp lệ qua HTTP 80 hoặc UDP 2390. Kiểm tra card mạng và cổng 11582.";
    let mut r = match (rest, legacy) {
        (Ok(mut r), Ok(mut u)) => {
            if r.serial
                .as_ref()
                .is_some_and(|s| Some(s) != u.serial.as_ref())
            {
                return Err("Serial APC-R qua HTTP và UDP không khớp.");
            }
            if let Some(version) = u.firmware.take() {
                if Some(&version) != r.firmware.as_ref() {
                    r.values.push(("Firmware UDP", version));
                    r.values.push((
                        "Đối chiếu",
                        "Phiên bản UDP và REST khác nhau. Kiểm tra trước khi bật V2.".into(),
                    ));
                }
            }
            r.serial = u.serial.take();
            r.model = u.model.take();
            r.values
                .extend(u.values.into_iter().filter(|(k, _)| *k == "Gimbal · CAN"));
            r
        }
        (Ok(mut r), Err(e)) => {
            r.values.push(("UDP", e.into()));
            r
        }
        (Err(e), Ok(mut r)) => {
            r.values.push(("REST", e.into()));
            r
        }
        (Err(_), Err(_)) => return Err(UNREACHABLE),
    };
    if !r.values.iter().any(|(k, _)| *k == "Gimbal · CAN") {
        r.values.push(("Gimbal · CAN", "Chưa xác minh".into()))
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::async_runtime::block_on;
    #[test]
    fn apcr_fallback_and_serial_conflict() {
        let rest =
            || status(r#"{"interface":"ethernet","ble":1,"version":"2.0","serial":"APCR2"}"#);
        let udp = || legacy("APCR1|A|ETH|127.0.0.1|2.0|1|1|0", Ipv4Addr::LOCALHOST);
        assert!(merge(rest(), udp()).unwrap_err().contains("Serial"));
        let old = legacy("APCR2|A|ETH|127.0.0.1|1.9|1|1|0", Ipv4Addr::LOCALHOST);
        let info = merge(rest(), old).unwrap();
        assert_eq!(info.firmware.as_deref(), Some("2.0"));
        assert!(info.values.contains(&("Firmware UDP", "1.9".to_string())));
        assert!(merge(rest(), Err(INVALID))
            .unwrap()
            .values
            .contains(&("Gimbal · CAN", "Chưa xác minh".into())));
        assert!(merge(Err(INVALID), udp())
            .unwrap()
            .values
            .contains(&("Gimbal · CAN", "Đã ngắt".into())));
        assert!(merge(Err(INVALID), Err(INVALID)).is_err());
    }

    #[test]
    fn apcr_unicast_legacy_and_rest_are_independent() {
        block_on(async {
            let ip = Ipv4Addr::LOCALHOST;
            let peer = UdpSocket::bind((ip, 0)).await.unwrap();
            let udp = SocketAddrV4::new(ip, peer.local_addr().unwrap().port());
            let http = tokio::net::TcpListener::bind((ip, 0)).await.unwrap();
            let addr = SocketAddrV4::new(ip, http.local_addr().unwrap().port());
            let task = tauri::async_runtime::spawn(async move {
                use tokio::io::{AsyncReadExt, AsyncWriteExt};
                let mut buf = [0; 512];
                let (n, to) = peer.recv_from(&mut buf).await.unwrap();
                assert_eq!(&buf[..n], b"okAPCR");
                peer.send_to(b"APCR001|A|ETH|127.0.0.1|2.0.1|1|2|0|2|", to)
                    .await
                    .unwrap();
                for (path, body) in [
                    (
                        "status",
                        r#"{"serial":"APCR001","interface":"ethernet","version":"2.0.1","ble":1,"camId":2}"#,
                    ),
                    (
                        "state",
                        r#"{"camid":"3","recording":0,"tallyBrightness":88}"#,
                    ),
                ] {
                    let (mut s, _) = http.accept().await.unwrap();
                    let mut req = Vec::new();
                    while !req.ends_with(b"\r\n\r\n") {
                        let n = s.read(&mut buf).await.unwrap();
                        assert_ne!(n, 0);
                        req.extend_from_slice(&buf[..n])
                    }
                    assert!(req.starts_with(format!("GET /api/v1/{path} HTTP/1.1").as_bytes()));
                    s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
                }
            });
            let r = read(ip, addr, udp, 0).await.unwrap();
            task.await.unwrap();
            assert_eq!(r.serial.as_deref(), Some("APCR001"));
            for (name, v) in [
                ("LAN APC-R", "ethernet"),
                ("Bluetooth", "Đã kết nối"),
                ("Gimbal · CAN", "Đã ngắt"),
                ("CAM trên APC-R", "3"),
            ] {
                assert!(r.values.contains(&(name, v.into())))
            }
        })
    }
    #[test]
    fn apcr_rejects_foreign_ip_and_never_derives_can_from_ble() {
        assert!(legacy("APCR123|A|ETH|192.0.2.9|1.0|1|1|1", Ipv4Addr::LOCALHOST).is_err());
        let r = status(r#"{"interface":"wifi","ble":"1","firmware":"2.0","rssi":-47}"#).unwrap();
        assert!(!r.values.iter().any(|(k, _)| k.contains("CAN")));
        assert!(status(r#"{"version":"1"}"#).is_err());
    }
}
