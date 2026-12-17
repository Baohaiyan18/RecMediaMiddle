#[cfg(windows)]
mod account;
mod aida;
mod apcr;
pub mod apcr_firmware;
pub mod apcr_v2;
mod atem;
pub mod atem_link;
mod bridge;
pub mod control;
mod direct;
mod lens;
mod p2;
pub mod savonar;
pub mod sony;
pub mod vendor;
mod web_control;
use reqwest::Client;
use std::{
    net::{Ipv4Addr, SocketAddrV4},
    time::Duration,
};

const INVALID: &str = "Phản hồi không đúng giao thức hoặc thiếu thông tin camera.";
const OFFLINE: &str = "Ngoại tuyến hoặc không có phản hồi HTTP trên cổng đã chọn.";
type ReadResult<T> = std::result::Result<T, &'static str>;

#[derive(serde::Serialize, Debug, Default)]
pub struct Report {
    model: Option<String>,
    firmware: Option<String>,
    serial: Option<String>,
    values: Vec<(&'static str, String)>,
}

fn clean(value: &str) -> ReadResult<String> {
    let v = value.trim();
    if v.is_empty() || v.len() > 128 || v.chars().any(char::is_control) {
        return Err(INVALID);
    }
    Ok(v.into())
}

fn field<'a>(
    mut pairs: impl Iterator<Item = (&'a str, &'a str)>,
    key: &str,
) -> ReadResult<Option<String>> {
    let mut items = pairs.by_ref().filter(|(k, _)| *k == key);
    let value = items.next().map(|(_, v)| clean(v)).transpose()?;
    if items.next().is_some() {
        return Err(INVALID);
    }
    Ok(value)
}

fn parse(kind: &str, text: &str) -> ReadResult<Report> {
    let mut r = Report::default();
    match kind {
        "canon" => {
            let get = |key| field(text.lines().filter_map(|s| s.split_once(":=")), key);
            r.model = Some(get("s.hardware")?.ok_or(INVALID)?);
            r.firmware = Some(get("s.firmware")?.ok_or(INVALID)?);
            for (key, label) in [
                ("c.1.exp", "Phơi sáng"),
                ("f.rec", "Ghi hình"),
                ("c.1.me.diaphragm", "Iris"),
                ("c.1.me.gain", "Gain"),
                ("c.1.me.shutter", "Shutter"),
                ("c.1.nd.filter", "ND"),
                ("c.1.me.fno", "Khẩu độ (×100)"),
                ("c.1.wb", "WB"),
                ("c.1.wb.mode", "Chế độ WB"),
                ("c.1.pan", "Pan"),
                ("c.1.tilt", "Tilt"),
                ("c.1.zoom", "Zoom"),
                ("c.1.focus", "Chế độ lấy nét"),
                ("c.1.focus.value", "Vị trí lấy nét"),
            ] {
                if let Some(v) = get(key)? {
                    r.values.push((label, v))
                }
            }
        }
        "sony" | "sony-legacy" => {
            let get = |key| {
                field(
                    text.trim().split('&').filter_map(|s| s.split_once('=')),
                    key,
                )
            };
            r.model = Some(get("ModelName")?.ok_or(INVALID)?);
            r.firmware = Some(get("SoftVersion")?.ok_or(INVALID)?);
            r.serial = get("Serial")?;
        }
        "panasonic-aw-cx" => {
            let model = clean(text.trim().strip_prefix("OID:").ok_or(INVALID)?)?;
            if !model.starts_with("AW-") {
                return Err(INVALID);
            }
            r.model = Some(model);
        }
        "lumix" => {
            let doc = roxmltree::Document::parse(text).map_err(|_| INVALID)?;
            let root = doc.root_element();
            let get = |key| {
                field(
                    root.descendants()
                        .filter(|n| n.is_element())
                        .filter_map(|n| Some((n.tag_name().name(), n.text()?))),
                    key,
                )
            };
            if !root.has_tag_name("camrply") || get("result")?.as_deref() != Some("ok") {
                return Err(INVALID);
            }
            r.values.push(("Chế độ", get("cammode")?.ok_or(INVALID)?));
            r.firmware = get("version")?;
            if let Some(rec) = get("rec")? {
                r.values.push(("Ghi hình", rec))
            }
            if let Some(battery) = get("batt")? {
                r.values.push(("Pin", battery))
            }
        }
        _ => {
            let json: serde_json::Value = serde_json::from_str(text).map_err(|_| INVALID)?;
            let json = if kind == "ptzoptics" {
                if json["status"] != 200 {
                    return Err(INVALID);
                }
                &json["data"]
            } else {
                &json
            };
            let get = |k: &str| clean(json.get(k).and_then(|v| v.as_str()).ok_or(INVALID)?);
            let (model, fw, sn) = match kind {
                "canon-eos-r" => ("productname", "firmwareversion", "serialnumber"),
                "blackmagic" => ("productName", "softwareVersion", ""),
                "z-cam" if json.get("code").is_none_or(|c| c == 0) => ("model", "sw", "sn"),
                "ptzoptics" => ("device_model", "versioninfo", "serial_num"),
                "birddog" => ("", "FirmwareVersion", "SerialNumber"),
                _ => return Err(INVALID),
            };
            if model.is_empty() {
                r.values.push(("Host", get("HostName")?))
            } else {
                r.model = Some(get(model)?)
            }
            r.firmware = Some(get(fw)?);
            if !sn.is_empty() && json.get(sn).is_some() {
                r.serial = Some(get(sn)?)
            }
        }
    }
    Ok(r)
}

async fn get(client: &Client, addr: SocketAddrV4, path: &str) -> ReadResult<String> {
    request_text(client.get(format!("http://{addr}{path}"))).await
}

async fn request_text(request: reqwest::RequestBuilder) -> ReadResult<String> {
    let mut response = request.send().await.map_err(|_| OFFLINE)?;
    match response.status().as_u16() {
        200 | 204 => (),
        401 | 403 => return Err("Cần xác thực hoặc camera từ chối truy cập."),
        404 | 501 => return Err("Camera không hỗ trợ đường dẫn này. Kiểm tra model và giao thức."),
        _ => return Err("Camera từ chối yêu cầu HTTP hoặc chuyển hướng."),
    }
    if response
        .headers()
        .get("Livescope-Status")
        .is_some_and(|v| v != "0")
    {
        return Err(INVALID);
    }
    let mut body = Vec::new();
    while let Some(bytes) = response.chunk().await.map_err(|_| OFFLINE)? {
        if body.len() + bytes.len() > 65536 {
            return Err(INVALID);
        }
        body.extend_from_slice(&bytes)
    }
    String::from_utf8(body).map_err(|_| INVALID)
}

fn aw_position(body: &str, prefix: &str) -> ReadResult<String> {
    let value = body.trim().strip_prefix(prefix).ok_or(INVALID)?;
    let (digits, mode) = if prefix == "gi" {
        if let Some(pos) = value.strip_suffix('0') {
            (pos, " · Thủ công")
        } else if let Some(pos) = value.strip_suffix('1') {
            (pos, " · Tự động")
        } else {
            return Err(INVALID);
        }
    } else {
        (value, "")
    };
    if digits == "---" {
        return Ok("Tắt nguồn".into());
    }
    if digits.len() != 3
        || !digits.bytes().all(|b| b.is_ascii_hexdigit())
        || u16::from_str_radix(digits, 16).map_err(|_| INVALID)? < 0x555
    {
        return Err(INVALID);
    }
    Ok(format!("0x{digits}{mode}"))
}

async fn obsbot(client: &Client, addr: SocketAddrV4) -> ReadResult<Report> {
    async fn json(
        client: &Client,
        addr: SocketAddrV4,
        path: &str,
    ) -> ReadResult<serde_json::Value> {
        let body = get(client, addr, path).await?;
        serde_json::from_str(&body).map_err(|_| INVALID)
    }
    let info = json(client, addr, "/camera/sdk/device_info").await?;
    let mut r = Report::default();
    for (key, label) in [("device_name", "Tên thiết bị"), ("mac", "MAC")] {
        r.values
            .push((label, clean(info[key].as_str().ok_or(INVALID)?)?));
    }
    let fw = json(client, addr, "/camera/sdk/setting_info")
        .await
        .and_then(|v| {
            let version = v
                .get("cur_ver")
                .or_else(|| v.pointer("/firmware/cur_ver"))
                .ok_or(INVALID)?;
            clean(version.as_str().ok_or(INVALID)?)
        });
    match fw {
        Ok(v) => r.firmware = Some(v),
        Err(e) => r.values.push(("Phiên bản", e.into())),
    }
    for (path, key, label, allowed) in [
        (
            "/camera/sdk/ndi-rtsp-srt/control",
            "control",
            "Đầu ra",
            &["ndi", "rtsp", "srt", "off"][..],
        ),
        (
            "/camera/sdk/record/control",
            "recording",
            "Ghi hình",
            &["on", "off"],
        ),
        (
            "/camera/sdk/image/af/mode",
            "mode",
            "Lấy nét",
            &["afc", "afs", "mf"],
        ),
    ] {
        let value = json(client, addr, path).await.and_then(|v| {
            let s = v[key].as_str().ok_or(INVALID)?;
            if !allowed.contains(&s) {
                return Err(INVALID);
            }
            Ok(s.to_owned())
        });
        r.values.push((label, value.unwrap_or_else(|e| e.into())));
    }
    Ok(r)
}

async fn read(local: Ipv4Addr, addr: SocketAddrV4, kind: &str) -> ReadResult<Report> {
    let path = match kind {
        "obsbot" => return obsbot(&http_client(local)?, addr).await,
        "canon" => "/-wvhttp-01-/info.cgi?item=s&item=c",
        "canon-eos-r" => "/ccapi/ver100/deviceinformation",
        "panasonic-aw-cx" => "/cgi-bin/aw_cam?cmd=QID&res=1",
        "lumix" => "/cam.cgi?mode=getstate",
        "blackmagic" => "/control/api/v1/system/product",
        "sony" | "sony-legacy" => "/command/inquiry.cgi?inq=system",
        "z-cam" => "/info",
        "ptzoptics" => "/cgi-bin/param.cgi?get_device_conf",
        "birddog" => "/about",
        _ => return Err("Chưa hỗ trợ giao thức HTTP cho loại camera này."),
    };
    let client = http_client(local)?;
    let mut report = parse(kind, &get(&client, addr, path).await?)?;
    if kind == "panasonic-aw-cx" {
        report.firmware = Some(aw_firmware(&client, addr).await?);
        for (name, prefix, path) in [
            ("Zoom", "gz", "/cgi-bin/aw_ptz?cmd=%23GZ&res=1"),
            ("Focus", "gf", "/cgi-bin/aw_ptz?cmd=%23GF&res=1"),
            ("Iris", "gi", "/cgi-bin/aw_ptz?cmd=%23GI&res=1"),
        ] {
            let result = get(&client, addr, path)
                .await
                .and_then(|v| aw_position(&v, prefix));
            report
                .values
                .push((name, result.unwrap_or_else(|e| e.into())));
        }
    }
    if kind == "blackmagic" {
        let wb = get(&client, addr, "/control/api/v1/video/whiteBalance").await;
        let kelvin = wb
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|j| j["whiteBalance"].as_u64());
        report.values.push((
            "WB",
            kelvin
                .map(|k| format!("{k} K"))
                .unwrap_or_else(|| "Không đọc được".into()),
        ));
    }
    Ok(report)
}

fn http_client(local: Ipv4Addr) -> ReadResult<Client> {
    Client::builder()
        .retry(reqwest::retry::never())
        .local_address(std::net::IpAddr::V4(local))
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|_| OFFLINE)
}

async fn aw_firmware(client: &Client, addr: SocketAddrV4) -> ReadResult<String> {
    let fw = get(client, addr, "/cgi-bin/aw_cam?cmd=QSV&res=1").await?;
    clean(fw.trim().strip_prefix("OSV:").ok_or(INVALID)?)
}

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AwFocus {
    model: String,
    firmware: String,
    auto: bool,
}

async fn focus_mode(client: &Client, addr: SocketAddrV4) -> ReadResult<bool> {
    match get(client, addr, "/cgi-bin/aw_ptz?cmd=%23D1&res=1")
        .await?
        .trim()
    {
        "d10" => Ok(false),
        "d11" => Ok(true),
        _ => Err(INVALID),
    }
}

async fn aw_focus(
    client: &Client,
    addr: SocketAddrV4,
    previous: Option<AwFocus>,
    check: impl Fn() -> Result<(), String>,
) -> Result<AwFocus, String> {
    let body = get(client, addr, "/cgi-bin/aw_cam?cmd=QID&res=1").await?;
    let mut state = AwFocus {
        model: parse("panasonic-aw-cx", &body)?.model.ok_or(INVALID)?,
        firmware: aw_firmware(client, addr).await?,
        auto: focus_mode(client, addr).await?,
    };
    if let Some(old) = previous {
        if state != old {
            return Err("Model, firmware hoặc chế độ lấy nét đã thay đổi. Đọc lại camera.".into());
        }
        check()?;
        let (path, expected) = if state.auto {
            ("/cgi-bin/aw_ptz?cmd=%23D10&res=1", "d10")
        } else {
            ("/cgi-bin/aw_ptz?cmd=%23D11&res=1", "d11")
        };
        let uncertain = "Chưa xác nhận được thay đổi. Kiểm tra lấy nét trên camera và đọc lại.";
        if get(client, addr, path).await.map_err(|_| uncertain)?.trim() != expected {
            return Err(uncertain.into());
        }
        state.auto = focus_mode(client, addr).await.map_err(|_| uncertain)?;
        if state.auto == old.auto {
            return Err(uncertain.into());
        }
    }
    check()?;
    Ok(state)
}

#[tauri::command]
pub async fn camera_aw_focus(
    state: tauri::State<'_, crate::Shared>,
    device: u64,
    version: u64,
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
    previous: Option<AwFocus>,
) -> Result<AwFocus, String> {
    let lookup = || {
        state
            .lock()
            .unwrap()
            .lab
            .settings
            .registry
            .camera_target(device, version)
    };
    let (target, kind, serial) = lookup()?;
    if kind != "panasonic-aw-cx" {
        return Err("Chỉ hỗ trợ Panasonic AW.".into());
    }
    crate::identity::check_lan(index, ip, prefix, target)?;
    if previous.is_some() {
        if let Some(expected) = serial {
            if crate::identity::camera_identity(index, ip, prefix, target)
                .await?
                .serial
                != expected
            {
                return Err("Serial ONVIF không khớp. Đã chặn thay đổi lấy nét.".into());
            }
        }
    }
    aw_focus(
        &http_client(ip)?,
        SocketAddrV4::new(target, 80),
        previous,
        || {
            lookup()?;
            crate::identity::check_lan(index, ip, prefix, target)
        },
    )
    .await
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Inquiry {
    Zoom,
    Focus,
    Iris,
    Wb,
    Version,
    Backlight,
    Shutter,
    Gain,
}

impl Inquiry {
    fn query(self) -> [u8; 5] {
        let code = match self {
            Self::Zoom => 0x47,
            Self::Focus => 0x48,
            Self::Iris => 0x4b,
            Self::Wb => 0x35,
            Self::Gain => 0x4c,
            Self::Shutter => 0x4a,
            Self::Backlight => 0x33,
            Self::Version => return [0x81, 9, 0, 2, 0xff],
        };
        [0x81, 9, 4, code, 0xff]
    }

    fn decode(self, data: &[u8]) -> ReadResult<Report> {
        let mut r = Report::default();
        match (self, data) {
            (Self::Version, [a, b, c, d, e, f, _]) => {
                for (label, bytes) in [
                    ("Mã hãng", [*a, *b]),
                    ("Mã model", [*c, *d]),
                    ("ROM", [*e, *f]),
                ] {
                    r.values
                        .push((label, format!("0x{:04X}", u16::from_be_bytes(bytes))));
                }
            }
            (Self::Backlight, [mode @ (2 | 3)]) => r.values.push((
                "Bù sáng ngược",
                if *mode == 2 { "Bật" } else { "Tắt" }.into(),
            )),
            (Self::Wb, [mode]) => r.values.push(("WB", format!("0x{mode:02X}"))),
            (Self::Iris | Self::Gain | Self::Shutter, [0, 0, a, b]) if *a < 16 && *b < 16 => {
                let label = match self {
                    Self::Gain => "Gain",
                    Self::Shutter => "Shutter",
                    _ => "Iris",
                };
                r.values.push((label, format!("0x{a:X}{b:X}")))
            }
            (Self::Zoom | Self::Focus, [a, b, c, d]) if data.iter().all(|v| *v < 16) => {
                let name = if matches!(self, Self::Zoom) {
                    "Zoom"
                } else {
                    "Focus"
                };
                r.values.push((name, format!("0x{a:X}{b:X}{c:X}{d:X}")));
            }
            _ => return Err(INVALID),
        }
        Ok(r)
    }
}

async fn inquire(
    socket: &tokio::net::UdpSocket,
    raw: bool,
    inquiry: Inquiry,
) -> Result<Report, String> {
    let query = inquiry.query();
    let data = if raw {
        // No sequence in raw VISCA. Use a fresh connected socket for a single inquiry.
        let mut buf = [0; 32];
        socket
            .send(&query)
            .await
            .map_err(|_| "Không gửi được VISCA.")?;
        let n = tokio::time::timeout(Duration::from_millis(1500), socket.recv(&mut buf))
            .await
            .ok()
            .and_then(Result::ok)
            .ok_or("Ngoại tuyến hoặc không có phản hồi VISCA UDP 1259.")?;
        if let [0x90, 0x60..=0x6f, code, 0xff] = &buf[..n] {
            return Err(format!("Camera từ chối lệnh VISCA (0x{code:02X})."));
        }
        let [0x90, 0x50, digits @ .., 0xff] = &buf[..n] else {
            return Err(INVALID.into());
        };
        digits.to_vec()
    } else {
        crate::camera_visca::exchange(socket, &query).await?
    };
    Ok(inquiry.decode(&data)?)
}

async fn visca_summary(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    raw: bool,
    profile: bool,
    check: impl Fn() -> Result<(), String>,
) -> Result<Report, String> {
    let mut report = Report::default();
    // Keep earlier ports reserved so delayed raw replies cannot satisfy later queries.
    let mut sockets = Vec::new();
    let mut received = false;
    let mut queries = vec![
        ("Mã hãng, model và ROM", Inquiry::Version),
        ("Zoom", Inquiry::Zoom),
        ("Focus", Inquiry::Focus),
        ("Iris", Inquiry::Iris),
        ("WB", Inquiry::Wb),
        ("Bù sáng ngược", Inquiry::Backlight),
    ];
    if profile {
        queries.extend([("Gain", Inquiry::Gain), ("Shutter", Inquiry::Shutter)]);
    }
    for (label, query) in queries {
        check()?;
        let socket = tokio::net::UdpSocket::bind((local, 0))
            .await
            .map_err(|_| "Chọn lại card mạng.")?;
        socket
            .connect(addr)
            .await
            .map_err(|_| "Không kết nối được UDP.")?;
        match inquire(&socket, raw, query).await {
            Ok(r) => {
                received = true;
                report.values.extend(r.values);
            }
            Err(e) => report.values.push((label, e)),
        }
        sockets.push(socket);
    }
    if !received {
        return Err(format!(
            "Không đọc được thông số VISCA. {}",
            report.values[0].1
        ));
    }
    Ok(report)
}

#[tauri::command]
pub async fn camera_probe(
    state: tauri::State<'_, crate::Shared>,
    device: u64,
    version: u64,
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
    visca_port: Option<u16>,
    inquiry: Option<Inquiry>,
    summary: Option<bool>,
) -> std::result::Result<Report, String> {
    let lookup = || {
        state
            .lock()
            .unwrap()
            .lab
            .settings
            .registry
            .camera_target(device, version)
    };
    let (target, kind, expected) = lookup()?;
    crate::identity::check_lan(index, ip, prefix, target)?;
    if let Some(port) = visca_port {
        if !matches!(port, 1259 | 52381) {
            return Err("Cổng VISCA không hợp lệ.".into());
        }
        if summary == Some(true) {
            let identity = crate::identity::camera_identity(index, ip, prefix, target).await;
            if let Ok(info) = &identity {
                if expected.as_ref().is_some_and(|s| s != &info.serial) {
                    return Err("Serial ONVIF không khớp với camera đã lưu. Kiểm tra IP.".into());
                }
            }
            let mut report = visca_summary(
                ip,
                SocketAddrV4::new(target, port),
                port == 1259,
                false,
                || {
                    lookup()?;
                    crate::identity::check_lan(index, ip, prefix, target)
                },
            )
            .await;
            lookup()?;
            match identity {
                Ok(info) => {
                    let mut r = report.unwrap_or_else(|e| Report {
                        values: vec![("VISCA", e)],
                        ..Report::default()
                    });
                    r.model = Some(info.model);
                    r.firmware = Some(info.firmware);
                    r.serial = Some(info.serial);
                    return Ok(r);
                }
                Err(e) => report
                    .as_mut()
                    .map_err(|err| format!("{e} {err}"))?
                    .values
                    .push(("ONVIF", e)),
            }
            return report;
        }
        let socket = tokio::net::UdpSocket::bind((ip, 0))
            .await
            .map_err(|_| "Chọn lại card mạng.")?;
        socket
            .connect((target, port))
            .await
            .map_err(|_| "Không kết nối được UDP.")?;
        let report = inquire(&socket, port == 1259, inquiry.unwrap_or(Inquiry::Zoom)).await?;
        lookup()?;
        return Ok(report);
    }
    let port = match kind.as_str() {
        "canon-eos-r" | "birddog" => 8080,
        _ => 80,
    };
    let report = read(ip, SocketAddrV4::new(target, port), &kind).await?;
    lookup()?;
    if matches!((&expected,&report.serial),(Some(a),Some(b)) if a!=b) {
        return Err("Serial không khớp với camera đã lưu. Kiểm tra IP.".into());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
    };
    use tauri::async_runtime::block_on;
    use tokio::net::UdpSocket;

    #[test]
    fn aida_http_profile_reads_version_and_rate_before_scripts() {
        http_fixture(vec![
            ("/cgi-bin/web.fcgi?func=get%7B%22image%22%3A%7B%22frame_rate%22%3Atrue%7D%2C%22system%22%3A%7B%22app_version%22%3Atrue%2C%22device_name%22%3Atrue%2C%22serial_number%22%3Atrue%7D%7D",200,r#"{"status":true,"image":{"frame_rate":"50"},"system":{"app_version":"V3"}}"#),
            ("/js/iris.js",404,""),
            ("/js/common.js",200,"frameBite25:function(){return {5:'1/25'}}")
        ],|local,addr|{
            let mut r=Report{values:vec![("Shutter","0x05".into())],..Default::default()};
            block_on(aida::read(local,addr,&mut r)).unwrap();
            assert_eq!(r.values[0].1,"0x05 · 1/25 s");
            assert!(r.values.contains(&("Phiên bản AIDA","V3".into())));
        });
    }

    fn request(kind: &str, replies: Vec<(&str, u16, &str)>) -> ReadResult<Report> {
        http_fixture(replies, |local, addr| block_on(read(local, addr, kind)))
    }

    fn http_fixture<T>(
        replies: Vec<(&str, u16, &str)>,
        run: impl FnOnce(Ipv4Addr, SocketAddrV4) -> T,
    ) -> T {
        let local = Ipv4Addr::LOCALHOST;
        let listener = TcpListener::bind((local, 0)).unwrap();
        let addr = SocketAddrV4::new(local, listener.local_addr().unwrap().port());
        std::thread::scope(|scope| {
            scope.spawn(move || {
            for (path, status, body) in replies {
                let (mut stream, _) = listener.accept().unwrap();
                let mut lines = BufReader::new(&stream).lines();
                assert_eq!(
                    lines.next().unwrap().unwrap(),
                    format!("GET {path} HTTP/1.1")
                );
                for line in lines {
                    let line = line.unwrap();
                    if line.is_empty() {
                        break;
                    }
                    assert!(!line.to_ascii_lowercase().starts_with("authorization:"));
                }
                write!(stream,"HTTP/1.1 {status} Test\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
            }
        });
            run(local, addr)
        })
    }

    #[test]
    fn sony_cgi_requires_specific_inquiry_and_checks_readback() {
        let system = (
            "/command/inquiry.cgi?inq=system",
            200,
            "ModelName=SRG&SoftVersion=1",
        );
        let query = "/command/inquiry.cgi?inq=camera";
        for (before, after, ok) in [
            ("ZoomMode=full", None, false),
            ("FocusMode=manual", Some("FocusMode=manual"), false),
            ("FocusMode=manual", Some("FocusMode=auto"), true),
        ] {
            let mut steps = vec![system, (query, 200, before)];
            if let Some(body) = after {
                steps.push(("/command/camera.cgi?FocusMode=auto", 204, ""));
                steps.push((query, 200, body));
            }
            let result = http_fixture(steps, |local, addr| {
                block_on(direct::command(
                    local,
                    addr,
                    "sony-legacy",
                    "af",
                    1,
                    None,
                    || Ok(()),
                ))
            });
            assert_eq!(result.is_ok(), ok);
        }
    }

    #[test]
    fn xc_save_requires_matching_preset_number() {
        for (ack, ok) in [("p:=1", true), ("p:=2", false), ("p:=1\np:=1", false)] {
            let r = http_fixture(
                vec![
                    (
                        "/-wvhttp-01-/info.cgi?item=s&item=c",
                        200,
                        "s.hardware:=CR-N500\ns.firmware:=1",
                    ),
                    ("/-wvhttp-01-/preset/set?p=1&all=enabled", 200, ack),
                ],
                |local, addr| block_on(lens::xc(local, addr, "save", 1, || Ok(()))),
            );
            assert_eq!(r.is_ok(), ok);
        }
    }

    #[test]
    fn lumix_requires_ok_and_aw_verifies_gain_in_hex() {
        for code in ["ok", "err_busy"] {
            let xml = format!("<camrply><result>{code}</result></camrply>");
            let r = http_fixture(
                vec![
                    (
                        "/cam.cgi?mode=getstate",
                        200,
                        "<camrply><result>ok</result><cammode>rec</cammode></camrply>",
                    ),
                    ("/cam.cgi?mode=camcmd&value=video_recstart", 200, &xml),
                ],
                |local, addr| {
                    block_on(direct::command(
                        local,
                        addr,
                        "lumix",
                        "record",
                        1,
                        None,
                        || Ok(()),
                    ))
                },
            );
            assert_eq!(r.is_ok(), code == "ok");
        }
        let r = http_fixture(
            vec![
                ("/cgi-bin/aw_cam?cmd=QID&res=1", 200, "OID:AW-UE160"),
                ("/cgi-bin/aw_cam?cmd=QSV&res=1", 200, "OSV:1"),
                ("/cgi-bin/aw_cam?cmd=QGU&res=1", 200, "OGU:08"),
                ("/cgi-bin/aw_cam?cmd=OGU:0B&res=1", 200, "OGU:0B"),
                ("/cgi-bin/aw_cam?cmd=QGU&res=1", 200, "OGU:0B"),
            ],
            |local, addr| block_on(lens::aw(local, addr, "gain", 3, || Ok(()))),
        );
        assert!(r.unwrap().contains("OGU:0B"));
    }

    #[test]
    fn xc_panel_checks_supported_modes_and_readback() {
        let info = "/-wvhttp-01-/info.cgi?item=s&item=c";
        let before =
            "s.hardware:=CR-N500\ns.firmware:=1\nc.1.focus:=manual\nc.1.focus.list:=auto,manual";
        let after = "s.hardware:=CR-N500\ns.firmware:=1\nc.1.focus:=auto";
        for (ack, readback, ok) in [
            ("c.1.focus:=auto", Some(after), true),
            ("c.1.focus==auto", Some(before), false),
            ("c.1.focus==?", None, false),
        ] {
            let mut replies = vec![
                (info, 200, before),
                (
                    "/-wvhttp-01-/control.cgi?s.priority=0&c.1.focus=auto",
                    200,
                    ack,
                ),
            ];
            if let Some(body) = readback {
                replies.push((info, 200, body));
            }
            let result = http_fixture(replies, |local, addr| {
                block_on(lens::xc(local, addr, "af", 1, || Ok(())))
            });
            assert_eq!(result.is_ok(), ok);
        }
        let result = http_fixture(vec![(info, 200, before)], |local, addr| {
            block_on(lens::xc(local, addr, "af", 1, || Err("CAM".into())))
        });
        assert_eq!(result.unwrap_err(), "CAM");
    }

    #[test]
    fn xc_panel_accepts_only_the_original_camera_and_firmware_after_writing() {
        let info = "/-wvhttp-01-/info.cgi?item=s&item=c";
        let before = "s.hardware:=CR-N500\ns.firmware:=1\nc.1.wb:=manual\nc.1.wb.list:=auto,manual";
        for (model, firmware, success) in [
            ("CR-N500", "1", true),
            ("CR-N500", "2", false),
            ("CR-N300", "1", false),
        ] {
            let after = format!("s.hardware:={model}\ns.firmware:={firmware}\nc.1.wb:=auto");
            let result = http_fixture(
                vec![
                    (info, 200, before),
                    (
                        "/-wvhttp-01-/control.cgi?s.priority=0&c.1.wb=auto",
                        200,
                        "c.1.wb:=auto",
                    ),
                    (info, 200, &after),
                ],
                |local, addr| block_on(lens::xc(local, addr, "wb_auto", 0, || Ok(()))),
            );
            assert_eq!(result.is_ok(), success);
            if success {
                assert!(result.unwrap().contains("WB · auto"));
            }
        }
    }

    #[test]
    fn aw_panel_rechecks_cam_before_saving_and_rejects_non_aw_devices() {
        let id = "/cgi-bin/aw_cam?cmd=QID&res=1";
        let result = http_fixture(
            vec![
                (id, 200, "OID:AW-UE160"),
                ("/cgi-bin/aw_cam?cmd=QSV&res=1", 200, "OSV:1"),
            ],
            |local, addr| block_on(lens::aw(local, addr, "save", 1, || Err("CAM".into()))),
        );
        assert_eq!(result.unwrap_err(), "CAM");
        let result = http_fixture(vec![(id, 200, "OID:AG-CX350")], |local, addr| {
            block_on(lens::aw(local, addr, "recall", 1, || {
                panic!("unexpected write")
            }))
        });
        assert_eq!(result.unwrap_err(), INVALID);
    }

    #[test]
    fn aw_panel_checks_mode_position_and_preset_response() {
        let run = |op: &str, v, extra: Vec<(&str, u16, &str)>| {
            let mut replies = vec![
                ("/cgi-bin/aw_cam?cmd=QID&res=1", 200, "OID:AW-UE160"),
                ("/cgi-bin/aw_cam?cmd=QSV&res=1", 200, "OSV:1"),
            ];
            replies.extend(extra);
            http_fixture(replies, |local, addr| {
                block_on(lens::aw(local, addr, op, v, || Ok(())))
            })
        };
        assert!(run(
            "iris",
            50,
            vec![("/cgi-bin/aw_ptz?cmd=%23D3&res=1", 200, "d31")]
        )
        .is_err());
        assert!(run(
            "zoom",
            50,
            vec![
                ("/cgi-bin/aw_ptz?cmd=%23AXZAAA&res=1", 200, "axzAAA"),
                ("/cgi-bin/aw_ptz?cmd=%23AXZ&res=1", 200, "axzAAA")
            ]
        )
        .is_ok());
        assert!(run(
            "af",
            1,
            vec![
                ("/cgi-bin/aw_ptz?cmd=%23D1&res=1", 200, "d10"),
                ("/cgi-bin/aw_ptz?cmd=%23D11&res=1", 200, "d11"),
                ("/cgi-bin/aw_ptz?cmd=%23D1&res=1", 200, "d10")
            ]
        )
        .is_err());
        assert!(run(
            "save",
            8,
            vec![("/cgi-bin/aw_ptz?cmd=%23M07&res=1", 200, "s07")]
        )
        .is_ok());
        assert!(run(
            "recall",
            1,
            vec![("/cgi-bin/aw_ptz?cmd=%23R00&res=1", 200, "ER2")]
        )
        .is_err());
        assert!(run("save", 9, vec![]).is_err());
    }

    #[test]
    fn xc_and_aw_read_model_firmware_and_state() {
        let xc = request(
            "canon",
            vec![(
                "/-wvhttp-01-/info.cgi?item=s&item=c",
                200,
                "s.hardware:=Canon CR-N500\r\ns.firmware:=1.3.0\r\nc.1.zoom:=7300\r\nc.1.focus:=manual\r\nc.1.focus.value:=125\r\n",
            )],
        )
        .unwrap();
        assert_eq!(xc.model.as_deref(), Some("Canon CR-N500"));
        assert_eq!(
            xc.values,
            [
                ("Zoom", "7300".into()),
                ("Chế độ lấy nét", "manual".into()),
                ("Vị trí lấy nét", "125".into())
            ]
        );
        let aw = request(
            "panasonic-aw-cx",
            vec![
                ("/cgi-bin/aw_cam?cmd=QID&res=1", 200, "OID:AW-UE150\r\n"),
                ("/cgi-bin/aw_cam?cmd=QSV&res=1", 200, "OSV:V1.2"),
                ("/cgi-bin/aw_ptz?cmd=%23GZ&res=1", 200, "gzABC"),
                ("/cgi-bin/aw_ptz?cmd=%23GF&res=1", 501, ""),
                ("/cgi-bin/aw_ptz?cmd=%23GI&res=1", 200, "gi5551"),
            ],
        )
        .unwrap();
        assert_eq!(aw.values[0].1, "0xABC");
        assert!(aw.values[1].1.contains("không hỗ trợ"));
        assert_eq!(aw.values[2].1, "0x555 · Tự động");
        assert_eq!(aw_position("gf---", "gf").unwrap(), "Tắt nguồn");
        for body in ["gi5541", "giFFF2", "giFFF", "gzABC1", "giZZZ1"] {
            assert!(aw_position(body, "gi").is_err());
        }
        assert_eq!(aw.firmware.as_deref(), Some("V1.2"));
        assert_eq!(aw.model.as_deref(), Some("AW-UE150"));
    }

    #[test]
    fn aw_focus_checks_identity_mode_and_readback() {
        let query = "/cgi-bin/aw_ptz?cmd=%23D1&res=1";
        let run = |mode, previous, extra: Vec<_>, stale| {
            let mut replies = vec![
                ("/cgi-bin/aw_cam?cmd=QID&res=1", 200, "OID:AW-UE160"),
                ("/cgi-bin/aw_cam?cmd=QSV&res=1", 200, "OSV:V1"),
                (query, 200, mode),
            ];
            replies.extend(extra);
            http_fixture(replies, |local, addr| {
                block_on(aw_focus(
                    &http_client(local).unwrap(),
                    addr,
                    previous,
                    || if stale { Err("stale".into()) } else { Ok(()) },
                ))
            })
        };
        let manual = || AwFocus {
            model: "AW-UE160".into(),
            firmware: "V1".into(),
            auto: false,
        };
        let enable = ("/cgi-bin/aw_ptz?cmd=%23D11&res=1", 200, "d11");
        let disable = ("/cgi-bin/aw_ptz?cmd=%23D10&res=1", 200, "d10");
        assert_eq!(run("d10", None, vec![], false).unwrap(), manual());
        let auto = run(
            "d10",
            Some(manual()),
            vec![enable, (query, 200, "d11")],
            false,
        )
        .unwrap();
        assert!(auto.auto);
        assert_eq!(
            run("d11", Some(auto), vec![disable, (query, 200, "d10")], false).unwrap(),
            manual()
        );
        for old in [
            AwFocus {
                auto: true,
                ..manual()
            },
            AwFocus {
                firmware: "V2".into(),
                ..manual()
            },
            AwFocus {
                model: "AW-UE100".into(),
                ..manual()
            },
        ] {
            assert!(run("d10", Some(old), vec![], false)
                .unwrap_err()
                .contains("đã thay đổi"));
        }
        assert_eq!(
            run("d10", Some(manual()), vec![], true).unwrap_err(),
            "stale"
        );
        assert!(run("d12", None, vec![], false).is_err());
        for extra in [
            vec![enable, (query, 200, "d10")],
            vec![(enable.0, 403, "")],
            vec![(enable.0, 200, "d10")],
        ] {
            assert!(run("d10", Some(manual()), extra, false)
                .unwrap_err()
                .contains("Chưa xác nhận"));
        }
    }

    #[test]
    fn visca_summary_isolates_raw_ports_and_preserves_partial_results() {
        block_on(async {
            let ip = Ipv4Addr::LOCALHOST;
            let server = UdpSocket::bind((ip, 0)).await.unwrap();
            let addr = SocketAddrV4::new(ip, server.local_addr().unwrap().port());
            let peer = tauri::async_runtime::spawn(async move {
                let mut ports = std::collections::HashSet::new();
                for code in [2, 0x47, 0x48, 0x4b, 0x35, 0x33] {
                    let mut buf = [0; 32];
                    let (n, from) = server.recv_from(&mut buf).await.unwrap();
                    assert!(ports.insert(from.port()));
                    assert_eq!(
                        &buf[..n],
                        &[129, 9, if code == 2 { 0 } else { 4 }, code, 255]
                    );
                    let reply: &[u8] = match code {
                        2 => &[144, 80, 0, 1, 0, 2, 0, 3, 2, 255],
                        0x48 => &[144, 96, 2, 255],
                        0x35 | 0x33 => &[144, 80, 2, 255],
                        _ => &[144, 80, 0, 0, 1, 2, 255],
                    };
                    server.send_to(reply, from).await.unwrap();
                }
            });
            let r = visca_summary(ip, addr, true, false, || Ok(()))
                .await
                .unwrap();
            peer.await.unwrap();
            assert_eq!(r.values.len(), 8);
            assert_eq!(r.values[2], ("ROM", "0x0003".into()));
            assert!(r.values[4].1.contains("từ chối"));
            assert_eq!(r.values[7], ("Bù sáng ngược", "Bật".into()));
            assert!(Inquiry::Backlight.decode(&[4]).is_err());
            assert_eq!(
                visca_summary(ip, addr, false, false, || Err("stale".into()))
                    .await
                    .unwrap_err(),
                "stale"
            );
        })
    }

    #[test]
    fn obsbot_tail2_keeps_identity_when_stream_or_record_fails() {
        let r = request(
            "obsbot",
            vec![
                (
                    "/camera/sdk/device_info",
                    200,
                    r#"{"device_name":"Tail 2","mac":"11:22:33:44:55:66"}"#,
                ),
                (
                    "/camera/sdk/setting_info",
                    200,
                    r#"{"firmware":{"cur_ver":"7.2.13.1"}}"#,
                ),
                (
                    "/camera/sdk/ndi-rtsp-srt/control",
                    200,
                    r#"{"control":"rtsp"}"#,
                ),
                ("/camera/sdk/record/control", 403, ""),
                ("/camera/sdk/image/af/mode", 200, r#"{"mode":"afc"}"#),
            ],
        )
        .unwrap();
        assert_eq!(r.firmware.as_deref(), Some("7.2.13.1"));
        assert_eq!(r.values[2].1, "rtsp");
        assert!(r.values[3].1.contains("xác thực"));
        assert_eq!(r.values[4].1, "afc");
        assert!(r.serial.is_none());
        assert!(request("obsbot", vec![("/camera/sdk/device_info", 200, "{}")]).is_err());
    }

    #[test]
    fn vendor_responses() {
        let bmd = request(
            "blackmagic",
            vec![
                (
                    "/control/api/v1/system/product",
                    200,
                    r#"{"productName":"Studio","softwareVersion":"9.0"}"#,
                ),
                (
                    "/control/api/v1/video/whiteBalance",
                    200,
                    r#"{"whiteBalance":5600}"#,
                ),
            ],
        )
        .unwrap();
        assert_eq!(bmd.values, [("WB", "5600 K".into())]);
        for (kind,path,body) in [
            ("ptzoptics","/cgi-bin/param.cgi?get_device_conf",r#"{"status":200,"data":{"device_model":"F51.HI","versioninfo":"1","serial_num":"S1"}}"#),
            ("sony","/command/inquiry.cgi?inq=system","ModelName=FR7&SoftVersion=1&Serial=S1"),
            ("sony-legacy","/command/inquiry.cgi?inq=system","ModelName=Camera&SoftVersion=1"),
            ("canon-eos-r","/ccapi/ver100/deviceinformation",r#"{"productname":"EOS R","firmwareversion":"1","serialnumber":"S1"}"#),
            ("z-cam","/info",r#"{"model":"E2","sw":"1"}"#),
            ("birddog","/about",r#"{"HostName":"cam","FirmwareVersion":"1","SerialNumber":"S1"}"#),
            ("lumix","/cam.cgi?mode=getstate","<camrply><result>ok</result><state><cammode>rec</cammode><version>1</version></state></camrply>"),
        ]{
            let r=request(kind,vec![(path,200,body)]).unwrap();
            assert_eq!(r.firmware.as_deref(),Some("1"));
            if body.contains("S1"){assert_eq!(r.serial.as_deref(),Some("S1"))}
        }
    }

    #[test]
    fn unsupported_http_and_partial_readback() {
        for kind in ["apcr", "aida", "telycam", "visca_ip"] {
            assert!(request(kind, vec![]).unwrap_err().contains("Chưa hỗ trợ"));
        }
        let bmd = request(
            "blackmagic",
            vec![
                (
                    "/control/api/v1/system/product",
                    200,
                    r#"{"productName":"Studio","softwareVersion":"9"}"#,
                ),
                ("/control/api/v1/video/whiteBalance", 501, ""),
            ],
        )
        .unwrap();
        assert_eq!(bmd.values, [("WB", "Không đọc được".into())]);
        assert!(request(
            "panasonic-aw-cx",
            vec![
                ("/cgi-bin/aw_cam?cmd=QID&res=1", 200, "OID:AW-UE150"),
                ("/cgi-bin/aw_cam?cmd=QSV&res=1", 200, "ER3:QSV")
            ]
        )
        .is_err());
    }

    #[test]
    fn reject_errors_and_ambiguous_data() {
        for (kind, text) in [
            ("canon", "s.hardware:=A\ns.hardware:=B\ns.firmware:=1"),
            ("panasonic-aw-cx", "OID:Other"),
            ("sony", "ModelName=A&SoftVersion="),
            ("lumix", "<camrply><result>err</result></camrply>"),
            (
                "ptzoptics",
                r#"{"status":401,"data":{"device_model":"A","versioninfo":"1"}}"#,
            ),
            (
                "ptzoptics",
                r#"{"status":200,"data":{"devname":"A","versioninfo":"1"}}"#,
            ),
            ("z-cam", r#"{"code":1,"model":"E2","sw":"1"}"#),
            ("blackmagic", "<html>login</html>"),
        ] {
            assert!(parse(kind, text).is_err());
        }
        assert!(request("z-cam", vec![("/info", 401, "")])
            .unwrap_err()
            .contains("xác thực"));
        assert!(request("z-cam", vec![("/info", 302, "")]).is_err());
        assert!(request(
            "z-cam",
            vec![(
                "/info",
                200,
                &format!(r#"{{"model":"E2","sw":"1"}}{}"#, " ".repeat(65537))
            )]
        )
        .is_err());
    }

    #[test]
    fn visca_inquiries_are_read_only_and_validate_reply_shapes() {
        for (kind, code, bytes, label, value) in [
            (Inquiry::Focus, 0x48, &[1, 2, 10, 15][..], "Focus", "0x12AF"),
            (Inquiry::Wb, 0x35, &[0x20], "WB", "0x20"),
            (Inquiry::Iris, 0x4b, &[0, 0, 1, 2], "Iris", "0x12"),
        ] {
            assert_eq!(kind.query(), [129, 9, 4, code, 255]);
            assert_eq!(kind.decode(bytes).unwrap().values, [(label, value.into())]);
            assert!(kind.decode(&[]).is_err());
        }
        assert_eq!(Inquiry::Version.query(), [129, 9, 0, 2, 255]);
        let r = Inquiry::Version.decode(&[0, 1, 0, 2, 0x10, 3, 2]).unwrap();
        assert_eq!(
            r.values,
            [
                ("Mã hãng", "0x0001".into()),
                ("Mã model", "0x0002".into()),
                ("ROM", "0x1003".into())
            ]
        );
        assert!(r.firmware.is_none());
        assert!(Inquiry::Version.decode(&[1; 6]).is_err());
        assert!(Inquiry::Iris.decode(&[0, 1, 0, 1]).is_err());
        assert!(Inquiry::Focus.decode(&[0, 0, 0, 16]).is_err());
    }

    #[test]
    fn visca_version_uses_device_setting_header_and_reports_raw_errors() {
        block_on(async {
            for raw in [true, false] {
                let client = UdpSocket::bind("127.0.0.1:0").await.unwrap();
                let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
                client.connect(server.local_addr().unwrap()).await.unwrap();
                let peer = tauri::async_runtime::spawn(async move {
                    let mut buf = [0; 32];
                    let (n, from) = server.recv_from(&mut buf).await.unwrap();
                    assert_eq!(&buf[if raw { 0 } else { 8 }..n], &[129, 9, 0, 2, 255]);
                    if raw {
                        server.send_to(&[144, 96, 2, 255], from).await.unwrap();
                    } else {
                        assert_eq!(&buf[..4], &[1, 32, 0, 5]);
                        let mut response = vec![1, 17, 0, 10];
                        response.extend_from_slice(&buf[4..8]);
                        response.extend([144, 80, 0, 1, 0, 2, 0x10, 3, 2, 255]);
                        server.send_to(&response, from).await.unwrap();
                    }
                });
                let result = inquire(&client, raw, Inquiry::Version).await;
                peer.await.unwrap();
                if raw {
                    assert!(result.unwrap_err().contains("0x02"));
                } else {
                    assert_eq!(result.unwrap().values[2].1, "0x1003");
                }
            }
        });
    }

    #[test]
    fn zoom_inquiries_validate_framing_and_digits() {
        block_on(async {
            for (raw, digit) in [(true, 4), (false, 4), (true, 16)] {
                let client = UdpSocket::bind("127.0.0.1:0").await.unwrap();
                let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
                client.connect(server.local_addr().unwrap()).await.unwrap();
                let peer = tauri::async_runtime::spawn(async move {
                    let mut buf = [0; 32];
                    let (n, from) = server.recv_from(&mut buf).await.unwrap();
                    let mut response = vec![];
                    if !raw {
                        assert_eq!(&buf[..4], &[1, 16, 0, 5]);
                        response.extend([1, 17, 0, 7]);
                        response.extend_from_slice(&buf[4..8]);
                    }
                    assert_eq!(&buf[if raw { 0 } else { 8 }..n], &[129, 9, 4, 71, 255]);
                    response.extend([144, 80, 1, 2, 3, digit, 255]);
                    server.send_to(&response, from).await.unwrap();
                });
                let result = inquire(&client, raw, Inquiry::Zoom).await;
                peer.await.unwrap();
                assert_eq!(
                    result.ok().map(|r| r.values),
                    (digit == 4).then(|| vec![("Zoom", "0x1234".into())])
                );
            }
        });
    }
}
