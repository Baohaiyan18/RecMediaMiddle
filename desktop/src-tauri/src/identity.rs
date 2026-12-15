use std::{
    net::{Ipv4Addr, SocketAddrV4},
    time::Duration,
};

const SOAP: &str = "http://www.w3.org/2003/05/soap-envelope";
const DEVICE: &str = "http://www.onvif.org/ver10/device/wsdl";
const INVALID: &str = "Phản hồi ONVIF thiếu thông tin hoặc không hợp lệ.";
const FAILED: &str = "Không đọc được ONVIF qua HTTP cổng 80. Kiểm tra kết nối và quyền truy cập.";

#[derive(serde::Serialize, Debug)]
pub struct Identity {
    pub model: String,
    pub firmware: String,
    pub serial: String,
}

fn same_lan(local: Ipv4Addr, prefix: u8, target: Ipv4Addr) -> bool {
    if prefix > 32
        || target == local
        || target.is_loopback()
        || target.octets()[0] == 0
        || target.octets()[0] >= 224
        || target.is_link_local()
    {
        return false;
    }
    let mask = u32::MAX.checked_shl(32 - prefix as u32).unwrap_or(0);
    let host = u32::from(target) & !mask;
    u32::from(local) & mask == u32::from(target) & mask
        && (prefix >= 31 || (host != 0 && host != !mask))
}

#[tauri::command]
pub async fn camera_identity(
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
    target: Ipv4Addr,
) -> Result<Identity, String> {
    check_lan(index, ip, prefix, target)?;
    read_identity(ip, SocketAddrV4::new(target, 80))
        .await
        .map_err(String::from)
}

pub fn check_lan(index: u32, ip: Ipv4Addr, prefix: u8, target: Ipv4Addr) -> Result<(), String> {
    let cards = crate::interfaces::camera_interfaces()?;
    if !cards
        .iter()
        .any(|i| i.index == index && i.ip == ip && i.prefix == prefix)
        || cards.iter().any(|i| i.ip == target)
        || !same_lan(ip, prefix, target)
    {
        return Err("Chọn lại card cùng mạng con với camera (không hỗ trợ link-local).".into());
    }
    Ok(())
}

async fn read_identity(local: Ipv4Addr, target: SocketAddrV4) -> Result<Identity, &'static str> {
    let client = reqwest::Client::builder()
        .local_address(std::net::IpAddr::V4(local))
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|_| FAILED)?;
    let mut response=client.post(format!("http://{target}/onvif/device_service"))
        .header("Content-Type",format!(r#"application/soap+xml; charset=utf-8; action="{DEVICE}/GetDeviceInformation""#))
        .body(format!(r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><GetDeviceInformation xmlns="{DEVICE}"/></s:Body></s:Envelope>"#))
        .send().await.map_err(|_|FAILED)?;
    match response.status().as_u16() {
        200 => (),
        401 | 403 => return Err("Camera yêu cầu xác thực hoặc từ chối truy cập."),
        _ => return Err(FAILED),
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| FAILED)? {
        if body.len() + chunk.len() > 65536 {
            return Err(INVALID);
        }
        body.extend_from_slice(&chunk);
    }
    parse_identity(&body).ok_or(INVALID)
}

fn parse_identity(body: &[u8]) -> Option<Identity> {
    let doc = roxmltree::Document::parse(std::str::from_utf8(body).ok()?).ok()?;
    let envelope = doc.root_element();
    if !envelope.has_tag_name((SOAP, "Envelope")) {
        return None;
    }
    let mut bodies = envelope
        .children()
        .filter(|n| n.has_tag_name((SOAP, "Body")));
    let mut entries = bodies.next()?.children().filter(|n| n.is_element());
    let info = entries.next()?;
    if bodies.next().is_some()
        || entries.next().is_some()
        || !info.has_tag_name((DEVICE, "GetDeviceInformationResponse"))
    {
        return None;
    }
    let field = |name, limit| {
        let mut nodes = info.children().filter(|n| n.has_tag_name((DEVICE, name)));
        let mut children = nodes.next()?.children();
        let text = children.next()?;
        if !text.is_text() {
            return None;
        }
        let value = text.text()?.trim();
        if nodes.next().is_some()
            || children.next().is_some()
            || value.is_empty()
            || value.chars().count() > limit
            || value.chars().any(char::is_control)
        {
            return None;
        }
        Some(value.to_owned())
    };
    Some(Identity {
        model: field("Model", 128)?,
        firmware: field("FirmwareVersion", 128)?,
        serial: field("SerialNumber", 64)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
    };

    fn response(serial: &str) -> String {
        format!(
            r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><GetDeviceInformationResponse xmlns="{DEVICE}"><Model>TestCam</Model><FirmwareVersion>1.1</FirmwareVersion>{serial}</GetDeviceInformationResponse></s:Body></s:Envelope>"#
        )
    }

    #[test]
    fn only_local_unicast_peers() {
        let local = Ipv4Addr::new(192, 0, 2, 1);
        let allowed = |ip: &str| same_lan(local, 24, ip.parse().unwrap());
        assert!(allowed("192.0.2.84"));
        for ip in [
            "192.0.2.0",
            "192.0.2.255",
            "192.0.2.1",
            "192.0.3.1",
            "127.0.0.1",
        ] {
            assert!(!allowed(ip))
        }
    }

    #[test]
    fn reject_missing_ambiguous_or_invalid_serial() {
        for serial in [
            "",
            "<SerialNumber> </SerialNumber>",
            "<SerialNumber>A</SerialNumber><SerialNumber>B</SerialNumber>",
            "<SerialNumber xmlns='wrong'>A</SerialNumber>",
            "<SerialNumber><!--A--></SerialNumber>",
            "<SerialNumber>A&#10;B</SerialNumber>",
        ] {
            assert!(parse_identity(response(serial).as_bytes()).is_none());
        }
    }

    fn request(status: &str, body: &str) -> Result<Identity, &'static str> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let target = SocketAddrV4::new(Ipv4Addr::LOCALHOST, listener.local_addr().unwrap().port());
        let reply = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut input = BufReader::new(&stream);
            let mut line = String::new();
            input.read_line(&mut line).unwrap();
            assert!(line.starts_with("POST /onvif/device_service "));
            let mut size = 0;
            loop {
                line.clear();
                assert!(input.read_line(&mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length: ") {
                    size = n.trim().parse().unwrap()
                }
            }
            let mut bytes = vec![0; size];
            input.read_exact(&mut bytes).unwrap();
            assert!(String::from_utf8(bytes)
                .unwrap()
                .contains("GetDeviceInformation"));
            stream.write_all(reply.as_bytes()).unwrap();
        });
        let result = tauri::async_runtime::block_on(read_identity(Ipv4Addr::LOCALHOST, target));
        server.join().unwrap();
        result
    }

    #[test]
    fn read_soap_over_http() {
        let info = request("200 OK", &response("<SerialNumber> SN-084 </SerialNumber>")).unwrap();
        assert_eq!(info.serial, "SN-084");
        assert_eq!(info.model, "TestCam");
        assert_eq!(info.firmware, "1.1");
    }

    #[test]
    fn reject_denied_redirect_and_oversized_response() {
        assert!(request("401 Unauthorized", "")
            .unwrap_err()
            .contains("xác thực"));
        assert_eq!(
            request("302 Found\r\nLocation: /other", "").unwrap_err(),
            FAILED
        );
        assert_eq!(request("200 OK", &"x".repeat(65537)).unwrap_err(), INVALID);
    }
}
