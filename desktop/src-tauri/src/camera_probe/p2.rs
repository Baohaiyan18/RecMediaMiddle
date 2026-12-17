use super::*;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpSocket, TcpStream},
};

const DENIED: &str =
    "Panasonic P2 từ chối đăng nhập hoặc truy vấn. Kiểm tra tài khoản và quyền điều khiển.";
const IO: &str = "Không đọc được Panasonic P2 trên TCP 49152.";

fn one<'a>(parent: roxmltree::Node<'a, 'a>, tag: &str) -> ReadResult<roxmltree::Node<'a, 'a>> {
    let mut nodes = parent.children().filter(|n| n.has_tag_name(tag));
    let node = nodes.next().ok_or(INVALID)?;
    if nodes.next().is_some() {
        return Err(INVALID);
    }
    Ok(node)
}
fn value(node: roxmltree::Node, tag: &str) -> ReadResult<String> {
    let n = one(node, tag)?;
    if n.children().count() != 1 {
        return Err(INVALID);
    }
    clean(n.text().ok_or(INVALID)?)
}
fn response<'a>(doc: &'a roxmltree::Document<'a>) -> ReadResult<roxmltree::Node<'a, 'a>> {
    let root = doc.root_element();
    if !root.has_tag_name("P2Control") {
        return Err(INVALID);
    }
    if root.children().any(|n| n.has_tag_name("Error")) {
        return Err(DENIED);
    }
    one(root, "Response")
}
async fn exchange(s: &mut TcpStream, body: &str) -> ReadResult<String> {
    s.write_all(body.as_bytes()).await.map_err(|_| IO)?;
    let mut bytes = Vec::new();
    let mut buf = [0; 1024];
    loop {
        let n = s.read(&mut buf).await.map_err(|_| IO)?;
        if n == 0 || bytes.len() + n > 16384 {
            return Err(INVALID);
        }
        bytes.extend_from_slice(&buf[..n]);
        if bytes.windows(12).any(|w| w == b"</P2Control>") {
            return String::from_utf8(bytes).map_err(|_| INVALID);
        }
    }
}

pub(super) async fn read(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    user: &str,
    password: &str,
) -> ReadResult<Report> {
    let body = authenticated(
        local,
        addr,
        user,
        password,
        r#"<Query Type="env"/>"#,
        || Ok(()),
    )
    .await?;
    let doc = roxmltree::Document::parse(&body).map_err(|_| INVALID)?;
    let r = response(&doc)?;
    let device = one(r, "Device")?;
    let model = value(device, "ModelName")?;
    if !value(device, "Manufacturer")?.eq_ignore_ascii_case("Panasonic")
        || !["AG-CX", "AJ-CX", "AJ-UPX"]
            .iter()
            .any(|p| model.starts_with(p))
    {
        return Err(INVALID);
    }
    Ok(Report {
        model: Some(model),
        serial: Some(value(device, "SerialNo.")?),
        values: vec![("Phiên bản giao thức P2", value(r, "Version")?)],
        ..Report::default()
    })
}

async fn authenticated(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    user: &str,
    password: &str,
    command: &str,
    check: impl Fn() -> ReadResult<()>,
) -> ReadResult<String> {
    let user = clean(user)?;
    if user.contains(':') || password.is_empty() || password.len() > 256 {
        return Err(DENIED);
    }
    tokio::time::timeout(Duration::from_secs(6), async {
        let socket = TcpSocket::new_v4().map_err(|_| IO)?;
        socket.bind((local, 0).into()).map_err(|_| IO)?;
        let mut s = socket.connect(addr.into()).await.map_err(|_| IO)?;
        let escaped = user
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let challenge = exchange(
            &mut s,
            &format!("<P2Control><Login>{escaped}</Login></P2Control>"),
        )
        .await?;
        let doc = roxmltree::Document::parse(&challenge).map_err(|_| INVALID)?;
        let r = response(&doc)?;
        let realm = value(r, "Realm")?;
        let nonce = value(r, "Nonce")?;
        // P2 Device Control §6.2 uses the lower-case hex digest as input to the second MD5.
        let first = md5::compute(format!("{user}:{realm}:{password}"));
        let proof = md5::compute(format!("{first:x}:{nonce}"));
        check()?;
        exchange(
            &mut s,
            &format!("<P2Control><Auth>{proof:x}</Auth>{command}</P2Control>"),
        )
        .await
    })
    .await
    .map_err(|_| IO)?
}

pub(super) async fn control(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    user: &str,
    password: &str,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> ReadResult<String> {
    use super::control::{UNCERTAIN, UNSUPPORTED};
    let valid = || check().map_err(|_| "CAM đã thay đổi.");
    if !matches!(v, 0 | 1) {
        return Err(UNSUPPORTED);
    }
    if op == "record" {
        let cmd = if v == 1 {
            r#"<DeckCtl Type="rec"/>"#
        } else {
            r#"<DeckCtl Type="stop"/>"#
        };
        let text = authenticated(local, addr, user, password, cmd, valid).await?;
        let doc = roxmltree::Document::parse(&text).map_err(|_| INVALID)?;
        response(&doc)?;
        return Ok("P2 chấp nhận lệnh. Kiểm tra trạng thái ghi trên máy.".into());
    }
    let key = match op {
        "af" => "AFcSw",
        "auto_iris" => "AIrsSw",
        "auto_gain" => "AgcSw",
        "shutter_on" => "ShtSw",
        _ => return Err(UNSUPPORTED),
    };
    let mode = if v == 1 { "On" } else { "Off" };
    for command in [format!(":={mode}"), ":?".to_string()] {
        let xml = format!("<CamCtl>${key}{command}</CamCtl>");
        let body = authenticated(local, addr, user, password, &xml, valid).await?;
        let doc = roxmltree::Document::parse(&body).map_err(|_| INVALID)?;
        let root = doc.root_element();
        if !root.has_tag_name("P2Control") || root.children().any(|n| n.has_tag_name("Error")) {
            return Err(DENIED);
        }
        let expected = format!("${key}:s{mode}");
        let mut found = false;
        for n in root.children().filter(|n| n.has_tag_name("CamCtl")) {
            let reply = n.text().unwrap_or_default().trim();
            if reply.ends_with(":!") || reply.ends_with(":#") {
                return Err(DENIED);
            }
            if reply == expected {
                found = true
            }
        }
        if command == ":?" && !found {
            return Err(UNCERTAIN);
        }
    }
    Ok(format!("Đã đọc lại P2 · {key} {mode}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::async_runtime::block_on;
    #[test]
    fn p2_login_challenge_and_env_query_on_one_connection() {
        block_on(async {
            let local = Ipv4Addr::LOCALHOST;
            let listener = tokio::net::TcpListener::bind((local, 0)).await.unwrap();
            let addr = SocketAddrV4::new(local, listener.local_addr().unwrap().port());
            let peer = tauri::async_runtime::spawn(async move {
                let (mut s, _) = listener.accept().await.unwrap();
                let login = b"<P2Control><Login>studio</Login></P2Control>";
                let mut buf = vec![0; login.len()];
                s.read_exact(&mut buf).await.unwrap();
                assert_eq!(buf, login);
                s.write_all(b"<P2Control><Response><Realm>cam</Realm>")
                    .await
                    .unwrap();
                s.write_all(b"<Nonce>nonce</Nonce></Response></P2Control>")
                    .await
                    .unwrap();
                let query=br#"<P2Control><Auth>e47bc9495435847517df1b68c3f60338</Auth><Query Type="env"/></P2Control>"#;
                buf.resize(query.len(), 0);
                s.read_exact(&mut buf).await.unwrap();
                assert_eq!(buf, query);
                s.write_all(b"<P2Control><Response><Version>3.0</Version><Device><Manufacturer>Panasonic</Manufacturer><SerialNo.>SN123</SerialNo.><ModelName>AG-CX350</ModelName></Device></Response></P2Control>").await.unwrap();
            });
            let result = read(local, addr, "studio", "demo").await;
            peer.await.unwrap();
            let r = result.unwrap();
            assert_eq!(r.model.as_deref(), Some("AG-CX350"));
            assert_eq!(r.serial.as_deref(), Some("SN123"));
            assert!(r.firmware.is_none());
            assert_eq!(r.values[0].1, "3.0");
        })
    }
    #[test]
    fn p2_autofocus_set_and_query() {
        block_on(async {
            let local = Ipv4Addr::LOCALHOST;
            let listener = tokio::net::TcpListener::bind((local, 0)).await.unwrap();
            let addr = SocketAddrV4::new(local, listener.local_addr().unwrap().port());
            let peer = tauri::async_runtime::spawn(async move {
                for cmd in [":=On", ":?"] {
                    let mut s = listener.accept().await.unwrap().0;
                    let login = b"<P2Control><Login>studio</Login></P2Control>";
                    let mut buf = vec![0; login.len()];
                    s.read_exact(&mut buf).await.unwrap();
                    assert_eq!(buf, login);
                    s.write_all(b"<P2Control><Response><Realm>cam</Realm><Nonce>nonce</Nonce></Response></P2Control>").await.unwrap();
                    let query=format!("<P2Control><Auth>e47bc9495435847517df1b68c3f60338</Auth><CamCtl>$AFcSw{cmd}</CamCtl></P2Control>");
                    buf.resize(query.len(), 0);
                    s.read_exact(&mut buf).await.unwrap();
                    assert_eq!(buf, query.as_bytes());
                    s.write_all(b"<P2Control><CamCtl>$AFcSw:sOn</CamCtl></P2Control>")
                        .await
                        .unwrap();
                }
            });
            let r = control(local, addr, "studio", "demo", "af", 1, || Ok(())).await;
            peer.await.unwrap();
            assert!(r.unwrap().contains("AFcSw On"));
        })
    }
    #[test]
    fn refuses_denial_duplicate_challenge_and_missing_response() {
        for xml in [
            "<P2Control><Error>Wrong User</Error></P2Control>",
            "<P2Control><Response/><Response/></P2Control>",
            "<P2Control/>",
        ] {
            let doc = roxmltree::Document::parse(xml).unwrap();
            assert!(response(&doc).is_err())
        }
        let doc = roxmltree::Document::parse(
            "<P2Control><Response><Realm>A</Realm><Realm>B</Realm></Response></P2Control>",
        )
        .unwrap();
        assert!(value(response(&doc).unwrap(), "Realm").is_err());
    }
}
