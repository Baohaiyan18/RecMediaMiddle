use super::*;
use std::sync::Mutex;
use tokio::net::UdpSocket;

pub(super) const UNSUPPORTED: &str =
    "Lệnh hoặc giá trị không được hỗ trợ trên đường điều khiển này.";
pub(super) const SENT: &str = "Đã gửi lệnh. Kiểm tra phản hồi trên máy.";
pub(super) const UNCERTAIN: &str = "Chưa xác nhận được kết quả. Kiểm tra máy trước khi gửi tiếp.";
#[derive(serde::Deserialize)]
pub struct Panel {
    cam: u8,
    device: u64,
    version: u64,
    gimbal: bool,
    route: String,
    op: String,
    value: i32,
    nic: Option<Nic>,
    switcher: Option<atem::Switcher>,
    #[serde(default)]
    user: String,
    #[serde(default)]
    password: String,
    #[serde(default)]
    saved_password: bool,
    mac: Option<String>,
    model: Option<String>,
    session: Option<String>,
    drive: Option<apcr_v2::motion::Drive>,
}
#[derive(serde::Deserialize)]
struct Nic {
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
}

// Never queue writes behind a pending device call. This also covers a second window.
static ACTIVE: Mutex<Vec<u64>> = Mutex::new(Vec::new());
struct Busy(u64);
impl Busy {
    fn take(id: u64) -> Result<Self, String> {
        let mut active = ACTIVE.lock().unwrap();
        if active.contains(&id) {
            return Err("Thiết bị đang xử lý lệnh khác.".into());
        }
        active.push(id);
        Ok(Self(id))
    }
}
impl Drop for Busy {
    fn drop(&mut self) {
        ACTIVE.lock().unwrap().retain(|id| *id != self.0)
    }
}

// Telemetry and continuous motion repeat many times per second.
fn frequent(op: &str) -> bool {
    matches!(op, "status" | "velocity" | "subscribe")
}

// Last error per (device, op) of frequent commands, so an offline device logs once.
static LAST_ERROR: Mutex<Vec<(u64, String, String)>> = Mutex::new(Vec::new());

/// Returns whether this outcome should be logged, updating the dedupe table.
fn changed(device: u64, op: &str, error: Option<&str>) -> bool {
    let mut last = LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner());
    let at = last.iter().position(|(d, o, _)| *d == device && o == op);
    match (at, error) {
        (Some(i), Some(e)) if last[i].2 == e => false,
        (Some(i), Some(e)) => {
            last[i].2 = e.to_owned();
            true
        }
        (None, Some(e)) => {
            last.push((device, op.to_owned(), e.to_owned()));
            true
        }
        (Some(i), None) => {
            last.swap_remove(i);
            true
        }
        (None, None) => false,
    }
}

fn short(value: &serde_json::Value) -> String {
    let text = match value {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    match text.char_indices().nth(200) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text,
    }
}

#[tauri::command]
pub async fn panel_command(
    app: tauri::AppHandle,
    state: tauri::State<'_, crate::Shared>,
    request: Panel,
) -> Result<serde_json::Value, String> {
    // Never include user/password/session in the summary.
    let summary = format!(
        "CAM{} thiết bị {}{} route={} op={} value={}",
        request.cam,
        request.device,
        if request.gimbal { " (APC-R)" } else { "" },
        request.route,
        request.op,
        request.value
    );
    let (device, op) = (request.device, request.op.clone());
    let started = std::time::Instant::now();
    let result = execute(app, state, request).await;
    let ms = started.elapsed().as_millis();
    match &result {
        Ok(v) if frequent(&op) => {
            if changed(device, &op, None) {
                log::info!("{summary} → phục hồi ({ms} ms)");
            }
            log::trace!("{summary} → {} ({ms} ms)", short(v));
        }
        Ok(v) => log::info!("{summary} → {} ({ms} ms)", short(v)),
        Err(e) if frequent(&op) => {
            if changed(device, &op, Some(e)) {
                log::warn!("{summary} → LỖI: {e} ({ms} ms)");
            }
        }
        Err(e) => log::warn!("{summary} → LỖI: {e} ({ms} ms)"),
    }
    result
}

async fn execute(
    app: tauri::AppHandle,
    state: tauri::State<'_, crate::Shared>,
    request: Panel,
) -> Result<serde_json::Value, String> {
    let mut p = request;
    let lookup = || {
        let guard = state.lock().unwrap();
        let reg = &guard.lab.settings.registry;
        let links = if p.gimbal {
            &reg.apcr_bindings
        } else {
            &reg.bindings
        };
        if links.get(&p.cam) != Some(&p.device) {
            return Err("Liên kết CAM đã đổi.".to_owned());
        }
        if p.gimbal {
            reg.apcr_target(p.device, p.version)
                .map(|ip| (ip, "apcr".to_string(), None))
        } else {
            reg.camera_target(p.device, p.version)
        }
    };
    let (target, kind, expected) = lookup()?;
    // Read-only telemetry must continue while a discrete REST action is pending.
    let _busy = if p.route == "apcr_v2" && p.op == "status" && p.drive.is_none() {
        None
    } else {
        Some(Busy::take(p.device)?)
    };
    let op = p.op.as_str();
    let v = p.value;
    let check = || lookup().map(|_| ());
    if let Some(port) = match p.route.as_str() {
        "companion" => Some(11580),
        "external" => Some(11584),
        _ => None,
    } {
        let msg = bridge::execute(port, p.cam, p.gimbal, op, v, check).await?;
        check()?;
        return Ok(msg.into());
    }
    #[cfg(windows)]
    if matches!(
        (kind.as_str(), p.route.as_str()),
        ("sony", "sdk") | ("panasonic-aw-cx", "p2") | ("telycam", "tracking")
    ) {
        if matches!(op, "remember" | "forget") {
            return Ok(account::account(&kind, target, p.device, &p.user, &p.password, op)?.into());
        }
        if p.saved_password {
            p.password = account::account(&kind, target, p.device, &p.user, "", "load")?;
        }
    }
    let nic = p.nic.as_ref().ok_or("Chọn card mạng.")?;
    let local = nic.ip;
    if p.route == "atem" && kind == "blackmagic" {
        let switcher = p.switcher.ok_or(INVALID)?;
        let verify = || {
            check()?;
            crate::identity::check_lan(nic.index, local, nic.prefix, switcher.ip)
        };
        verify()?;
        let result = tokio::time::timeout(
            Duration::from_secs(10),
            switcher.execute(app, local, op, v, verify),
        )
        .await
        .map_err(|_| UNCERTAIN)??;
        verify()?;
        return Ok(result.into());
    }
    let validate = || {
        check()?;
        crate::identity::check_lan(nic.index, local, nic.prefix, target)
    };
    validate()?;
    let addr = |port| SocketAddrV4::new(target, port);
    if p.route == "apcr_v2" {
        if kind != "apcr" || !p.gimbal || (p.drive.is_some() && op != "velocity") {
            return Err(UNSUPPORTED.into());
        }
        let owner = apcr_v2::Owner {
            id: uuid::Uuid::parse_str(p.session.as_deref().ok_or(INVALID)?).map_err(|_| INVALID)?,
            device: p.device,
            cam: p.cam,
            version: p.version,
            index: nic.index,
            local,
            prefix: nic.prefix,
            target: addr(2390),
        };
        let result = match op {
            "subscribe" | "status" => apcr_v2::read(owner, op == "subscribe", None)?,
            "velocity" if p.drive.is_some() => apcr_v2::read(owner, false, p.drive)?,
            _ => apcr_v2::motion::action(&owner, op).await?.into(),
        };
        check()?;
        return Ok(result);
    }
    if let Some(serial) = expected.as_ref() {
        if !matches!(p.route.as_str(), "p2" | "sdk")
            && crate::identity::camera_identity(nic.index, local, nic.prefix, target)
                .await?
                .serial
                != *serial
        {
            return Err("Serial ONVIF không khớp. Đã chặn lệnh.".into());
        }
    }
    validate()?;
    let msg = match (kind.as_str(), p.route.as_str()) {
        ("apcr", "apcr_status") if op == "status" => {
            let report = apcr::read(local, addr(80), addr(2390), 11582).await?;
            validate()?;
            let mut fields = Vec::new();
            if let Some(serial) = report.serial {
                fields.push(format!("Serial {serial}"));
            }
            if let Some(version) = report.firmware {
                fields.push(format!("Firmware {version}"));
            }
            fields.extend(
                report
                    .values
                    .into_iter()
                    .map(|(label, value)| format!("{label} · {value}")),
            );
            fields.join(" | ")
        }
        ("blackmagic", "bmd")
        | ("z-cam", "zcam")
        | ("canon-eos-r", "ccapi")
        | ("lumix", "lumix")
        | ("birddog", "bird")
        | ("sony-legacy" | "sony", "legacy") => {
            let port = if matches!(kind.as_str(), "canon-eos-r" | "birddog") {
                8080
            } else {
                80
            };
            direct::command(
                local,
                addr(port),
                &kind,
                op,
                v,
                expected.as_deref(),
                validate,
            )
            .await?
        }
        ("canon", "xc") => lens::xc(local, addr(80), op, v, validate).await?,
        ("panasonic-aw-cx", "aw") => lens::aw(local, addr(80), op, v, validate).await?,
        ("panasonic-aw-cx", "p2") => {
            let info = p2::read(local, addr(49152), &p.user, &p.password).await?;
            if expected.is_some() && info.serial != expected {
                return Err("Serial CX không khớp.".into());
            }
            validate()?;
            p2::control(local, addr(49152), &p.user, &p.password, op, v, validate).await?
        }
        ("telycam", "tracking") => {
            web_control::tracking(local, addr(80), &p.user, &p.password, op, v, validate).await?
        }
        ("obsbot", "rest") if op == "status" => {
            lens::summary(read(local, addr(80), "obsbot").await?)
        }
        ("obsbot", "rest") => web_control::obsbot(local, addr(80), op, v, validate).await?,
        (
            "aida" | "obsbot" | "telycam" | "ptzoptics" | "birddog" | "visca_ip",
            "52381" | "1259",
        ) => {
            let raw = p.route == "1259";
            if op == "status" {
                let mut report = visca_summary(
                    local,
                    addr(if raw { 1259 } else { 52381 }),
                    raw,
                    true,
                    validate,
                )
                .await?;
                if kind == "aida" {
                    validate()?;
                    aida::read(local, addr(80), &mut report).await?;
                }
                if matches!(kind.as_str(), "aida" | "obsbot" | "telycam") {
                    vendor::profile(&kind, &mut report)?;
                }
                validate()?;
                return Ok(lens::summary(report).into());
            }
            let profile = if kind == "aida" && matches!(op, "iris" | "shutter" | "gain") {
                let mut info = Report::default();
                aida::read(local, addr(80), &mut info).await?.check(op, v)?;
                "aida_table"
            } else {
                &kind
            };
            visca(
                local,
                addr(if raw { 1259 } else { 52381 }),
                raw,
                profile,
                op,
                v,
                validate,
            )
            .await?
        }
        ("sony", "sdk") => {
            let login = sony::Login {
                user: p.user,
                password: p.password,
                model: p.model.ok_or(INVALID)?,
                mac: p.mac.ok_or(INVALID)?,
            };
            let owner = if let Some(token) = p.session {
                Some(sony::Owner {
                    token: uuid::Uuid::parse_str(&token).map_err(|_| INVALID)?,
                    device: p.device,
                    version: p.version,
                    cam: p.cam,
                    index: nic.index,
                    local,
                    target,
                    mac: login.mac.clone(),
                    model: login.model.clone(),
                })
            } else {
                None
            };
            let r = sony::operate(
                local,
                target,
                expected.as_deref(),
                Some(login),
                Some((op, v)),
                owner,
                validate,
            )
            .await?;
            r.values.last().ok_or(INVALID)?.1.clone()
        }
        _ => return Err(UNSUPPORTED.into()),
    };
    check()?;
    Ok(msg.into())
}

type ViscaPacket = (Vec<u8>, Option<(u8, Vec<u8>)>);
fn nibbles(v: i32) -> [u8; 4] {
    [12, 8, 4, 0].map(|shift| ((v >> shift) & 15) as u8)
}
fn visca_packet(kind: &str, op: &str, v: i32) -> ReadResult<ViscaPacket> {
    let max = if kind == "telycam" { 13 } else { 12 };
    let code = match (op, v) {
        ("switch_target", 0 | 1) if kind == "telycam" => {
            return Ok((vec![129, 1, 4, 0xca, if v == 0 { 3 } else { 2 }, 255], None));
        }
        ("save_tracking", 251 | 253..=255) if kind == "telycam" => {
            return Ok((vec![129, 1, 4, 0x3f, 1, 15, (v & 15) as u8, 255], None));
        }
        ("step_pan" | "step_tilt", -64..=64) if v != 0 => {
            let (pan, tilt) = if op == "step_pan" { (v, 0) } else { (0, v) };
            let mut packet = vec![129, 1, 6, 3, 5, 5];
            packet.extend(nibbles(pan));
            packet.extend(nibbles(tilt));
            packet.push(255);
            return Ok((packet, None));
        }
        ("center", 0) => return Ok((vec![129, 1, 6, 4, 255], None)),
        ("stop", 0) => return Ok((vec![129, 1, 6, 1, 1, 1, 3, 3, 255], None)),
        ("iris", 0..=13) if kind == "aida_table" => 0x4b,
        ("shutter", 1..=21) if kind == "aida_table" => 0x4a,
        ("iris", 1..=13) if v <= max => 0x4b,
        ("gain", 0..=15) if kind != "obsbot" || v < 8 => 0x4c,
        ("shutter", 1..=17) if kind != "telycam" => 0x4a,
        ("shutter", 5..=21) if kind == "telycam" => 0x4a,
        ("zoom", 0..=16384) => 0x47,
        ("focus", 0..=49152) => 0x48,
        ("af" | "backlight", 0 | 1) => {
            let code = if op == "af" { 0x38 } else { 0x33 };
            let mode = if v == 1 { 2 } else { 3 };
            return Ok((vec![129, 1, 4, code, mode, 255], Some((code, vec![mode]))));
        }
        ("wb_mode", 0..=5) => {
            return Ok((
                vec![129, 1, 4, 0x35, v as u8, 255],
                Some((0x35, vec![v as u8])),
            ))
        }
        ("recall" | "save", 1..=8) => {
            return Ok((
                vec![
                    129,
                    1,
                    4,
                    0x3f,
                    if op == "save" { 1 } else { 2 },
                    v as u8,
                    255,
                ],
                None,
            ))
        }
        _ => return Err(UNSUPPORTED),
    };
    let digits = nibbles(v).to_vec();
    let mut packet = vec![129, 1, 4, code];
    packet.extend(&digits);
    packet.push(255);
    Ok((packet, Some((code, digits))))
}

async fn transfer(socket: &UdpSocket, raw: bool, bytes: &[u8]) -> Result<Vec<u8>, String> {
    if !raw {
        return crate::camera_visca::exchange(socket, bytes).await;
    }
    let mut buf = [0; 64];
    let mut ack = None;
    tokio::time::timeout(Duration::from_millis(1500), async {
        socket.send(bytes).await.map_err(|_| UNCERTAIN)?;
        loop {
            let n = socket.recv(&mut buf).await.map_err(|_| UNCERTAIN)?;
            match &buf[..n] {
                [144, socket_id @ 0x41..=0x4f, 255] if bytes[1] == 1 => ack = Some(socket_id & 15),
                [144, socket_id @ 0x51..=0x5f, 255]
                    if bytes[1] == 1 && ack.is_none_or(|a| a == socket_id & 15) =>
                {
                    return Ok(vec![])
                }
                [144, 0x50, result @ .., 255] if bytes[1] == 9 => return Ok(result.to_vec()),
                _ => return Err(UNCERTAIN.to_string()),
            }
        }
    })
    .await
    .map_err(|_| UNCERTAIN)?
}

async fn visca(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    raw: bool,
    kind: &str,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let (packet, verify) = visca_packet(kind, op, v)?;
    let open = || async {
        let socket = UdpSocket::bind((local, 0)).await.map_err(|_| OFFLINE)?;
        socket.connect(addr).await.map_err(|_| UNCERTAIN)?;
        Ok::<_, String>(socket)
    };
    let socket = open().await?;
    check()?;
    transfer(&socket, raw, &packet).await?;
    if let Some((code, expected)) = verify {
        check()?;
        let reply = transfer(&open().await?, raw, &[129, 9, 4, code, 255]).await?;
        if reply != expected {
            return Err(UNCERTAIN.into());
        }
        return Ok(format!("VISCA đã đọc lại đúng giá trị {v}."));
    }
    Ok("Camera báo hoàn tất lệnh VISCA.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frequent_errors_log_once_until_recovery() {
        // Device ids are unique to this test because LAST_ERROR is process-wide.
        let (a, b) = (9_000_001, 9_000_002);
        assert!(!changed(a, "status", None), "first success is quiet");
        assert!(changed(a, "status", Some("timeout")));
        assert!(
            !changed(a, "status", Some("timeout")),
            "same error repeats quietly"
        );
        assert!(
            changed(a, "status", Some("refused")),
            "a different error logs"
        );
        assert!(
            changed(b, "status", Some("timeout")),
            "devices are independent"
        );
        assert!(
            changed(a, "velocity", Some("timeout")),
            "ops are independent"
        );
        assert!(changed(a, "status", None), "recovery logs once");
        assert!(!changed(a, "status", None));
        assert!(
            changed(a, "status", Some("timeout")),
            "fresh failure logs again"
        );
    }
    #[test]
    fn telycam_tracking_is_separate_from_normal_presets() {
        for (v, direction) in [(0, 3), (1, 2)] {
            assert_eq!(
                visca_packet("telycam", "switch_target", v).unwrap().0,
                [129, 1, 4, 0xca, direction, 255]
            );
        }
        for v in [251, 253, 254, 255] {
            assert_eq!(
                visca_packet("telycam", "save_tracking", v).unwrap().0,
                [129, 1, 4, 63, 1, 15, (v & 15) as u8, 255]
            );
            assert!(visca_packet("telycam", "save", v).is_err());
            assert!(visca_packet("aida", "save_tracking", v).is_err());
        }
        for v in [0, 250, 252, 256] {
            assert!(visca_packet("telycam", "save_tracking", v).is_err());
        }
        assert!(visca_packet("telycam", "switch_target", 2).is_err());
    }
    #[test]
    fn visca_vendor_ranges_and_device_exclusion() {
        assert!(visca_packet("obsbot", "gain", 8).is_err());
        assert!(visca_packet("aida", "iris", 13).is_err());
        assert!(visca_packet("telycam", "shutter", 4).is_err());
        assert_eq!(
            visca_packet("telycam", "shutter", 21).unwrap().0,
            [129, 1, 4, 74, 0, 0, 1, 5, 255]
        );
        assert_eq!(
            visca_packet("telycam", "step_pan", -16).unwrap().0,
            [129, 1, 6, 3, 5, 5, 15, 15, 15, 0, 0, 0, 0, 0, 255]
        );
        assert!(visca_packet("aida", "step_tilt", 65).is_err());
        let guard = Busy::take(777).unwrap();
        assert!(Busy::take(777).is_err());
        drop(guard);
        assert!(Busy::take(777).is_ok());
    }
    #[test]
    fn visca_raw_verifies_readback_after_completion() {
        tauri::async_runtime::block_on(async {
            for returned in [2, 3] {
                let local = Ipv4Addr::LOCALHOST;
                let s = UdpSocket::bind((local, 0)).await.unwrap();
                let addr = SocketAddrV4::new(local, s.local_addr().unwrap().port());
                let peer = tauri::async_runtime::spawn(async move {
                    let mut buf = [0; 64];
                    let (n, from) = s.recv_from(&mut buf).await.unwrap();
                    assert_eq!(&buf[..n], &[129, 1, 4, 56, 2, 255]);
                    for code in [65, 81] {
                        s.send_to(&[144, code, 255], from).await.unwrap();
                    }
                    let (n, from) = s.recv_from(&mut buf).await.unwrap();
                    assert_eq!(&buf[..n], &[129, 9, 4, 56, 255]);
                    s.send_to(&[144, 80, returned, 255], from).await.unwrap();
                });
                let r = visca(local, addr, true, "aida", "af", 1, || Ok(())).await;
                assert_eq!(r.is_ok(), returned == 2);
                peer.await.unwrap();
            }
        })
    }
}
