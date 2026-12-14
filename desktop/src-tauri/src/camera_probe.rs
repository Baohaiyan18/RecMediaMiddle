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
                ("c.1.me.fno", "Khẩu độ (×100)"),
                ("c.1.wb.mode", "WB"),
                ("c.1.pan", "Pan"),
                ("c.1.tilt", "Tilt"),
                ("c.1.zoom", "Zoom"),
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
                "z-cam" if json.get("code").is_none_or(|c| c == 0) => ("model", "sw", ""),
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
    let mut response = client
        .get(format!("http://{addr}{path}"))
        .send()
        .await
        .map_err(|_| OFFLINE)?;
    match response.status().as_u16() {
        200 => (),
        401 | 403 => {
            return Err("Cần xác thực hoặc camera từ chối truy cập. Chưa gửi thông tin đăng nhập.")
        }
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

async fn read(local: Ipv4Addr, addr: SocketAddrV4, kind: &str) -> ReadResult<Report> {
    let path = match kind {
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
    let client = Client::builder()
        .local_address(std::net::IpAddr::V4(local))
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|_| OFFLINE)?;
    let mut report = parse(kind, &get(&client, addr, path).await?)?;
    if kind == "panasonic-aw-cx" {
        let fw = get(&client, addr, "/cgi-bin/aw_cam?cmd=QSV&res=1").await?;
        report.firmware = Some(clean(fw.trim().strip_prefix("OSV:").ok_or(INVALID)?)?);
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

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Inquiry {
    Zoom,
    Focus,
    Iris,
    Wb,
    Version,
}

impl Inquiry {
    fn query(self) -> [u8; 5] {
        let code = match self {
            Self::Zoom => 0x47,
            Self::Focus => 0x48,
            Self::Iris => 0x4b,
            Self::Wb => 0x35,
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
            (Self::Wb, [mode]) => r.values.push(("WB", format!("0x{mode:02X}"))),
            (Self::Iris, [0, 0, a, b]) if *a < 16 && *b < 16 => {
                r.values.push(("Iris", format!("0x{a:X}{b:X}")))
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

    fn request(kind: &str, replies: Vec<(&str, u16, &str)>) -> ReadResult<Report> {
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
            block_on(read(local, addr, kind))
        })
    }

    #[test]
    fn xc_and_aw_read_model_firmware_and_state() {
        let xc = request(
            "canon",
            vec![(
                "/-wvhttp-01-/info.cgi?item=s&item=c",
                200,
                "s.hardware:=Canon CR-N500\r\ns.firmware:=1.3.0\r\nc.1.zoom:=7300\r\n",
            )],
        )
        .unwrap();
        assert_eq!(xc.model.as_deref(), Some("Canon CR-N500"));
        assert_eq!(xc.values, [("Zoom", "7300".into())]);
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
        for kind in ["apcr", "obsbot", "aida", "telycam", "visca_ip"] {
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
