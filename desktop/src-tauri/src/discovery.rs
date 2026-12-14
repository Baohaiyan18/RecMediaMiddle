use std::{
    collections::BTreeSet,
    io,
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    time::{Duration, Instant},
};

const SOAP: &str = "http://www.w3.org/2003/05/soap-envelope";
const ADDRESS: &str = "http://schemas.xmlsoap.org/ws/2004/08/addressing";
const DISCOVERY: &str = "http://schemas.xmlsoap.org/ws/2005/04/discovery";
const VIDEO: &str = "http://www.onvif.org/ver10/network/wsdl";

#[tauri::command]
pub async fn discover_cameras(
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
) -> Result<Vec<Ipv4Addr>, String> {
    let available = crate::interfaces::camera_interfaces()?;
    if !available
        .iter()
        .any(|i| i.index == index && i.ip == ip && i.prefix == prefix)
    {
        return Err("Card mạng đã thay đổi. Hãy làm mới danh sách.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        scan(
            ip,
            SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 3702),
            Duration::from_secs(3),
        )
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

fn scan(ip: Ipv4Addr, target: SocketAddrV4, timeout: Duration) -> io::Result<Vec<Ipv4Addr>> {
    let socket = UdpSocket::bind((ip, 0))?;
    socket2::SockRef::from(&socket).set_multicast_if_v4(&ip)?;
    socket.set_multicast_ttl_v4(1)?;
    let id = format!("uuid:{}", uuid::Uuid::new_v4());
    let probe = format!(
        r#"<s:Envelope xmlns:s="{SOAP}" xmlns:a="{ADDRESS}" xmlns:d="{DISCOVERY}" xmlns:dn="{VIDEO}">
<s:Header><a:MessageID>{id}</a:MessageID><a:To>urn:schemas-xmlsoap-org:ws:2005:04:discovery</a:To>
<a:Action>{DISCOVERY}/Probe</a:Action></s:Header>
<s:Body><d:Probe><d:Types>dn:NetworkVideoTransmitter</d:Types></d:Probe></s:Body></s:Envelope>"#
    );
    socket.send_to(probe.as_bytes(), target)?;
    let deadline = Instant::now() + timeout;
    let mut found = BTreeSet::new();
    let mut buffer = vec![0; 65535];
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        match socket.recv_from(&mut buffer) {
            Ok((len, from)) => {
                // Use the sender only. Never follow URLs advertised by a device.
                if let std::net::IpAddr::V4(peer) = from.ip() {
                    if peer != ip && matches_probe(&buffer[..len], &id) {
                        found.insert(peer);
                    }
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) =>
            {
                break
            }
            Err(e) => return Err(e),
        }
    }
    Ok(found.into_iter().collect())
}

fn matches_probe(bytes: &[u8], id: &str) -> bool {
    let Ok(xml) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Ok(doc) = roxmltree::Document::parse(xml) else {
        return false;
    };
    let root = doc.root_element();
    if !root.has_tag_name((SOAP, "Envelope"))
        || !root
            .children()
            .filter(|n| n.has_tag_name((SOAP, "Header")))
            .flat_map(|n| n.children())
            .any(|n| n.has_tag_name((ADDRESS, "RelatesTo")) && n.text().map(str::trim) == Some(id))
    {
        return false;
    }
    root.children()
        .filter(|n| n.has_tag_name((SOAP, "Body")))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name((DISCOVERY, "ProbeMatches")))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name((DISCOVERY, "ProbeMatch")))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name((DISCOVERY, "Types")))
        .any(|n| {
            n.text().unwrap_or_default().split_whitespace().any(|name| {
                let (prefix, local) = name
                    .split_once(':')
                    .map_or((None, name), |(p, l)| (Some(p), l));
                local == "NetworkVideoTransmitter" && n.lookup_namespace_uri(prefix) == Some(VIDEO)
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(id: &str) -> String {
        format!(
            r#"<s:Envelope xmlns:s="{SOAP}" xmlns:w="{ADDRESS}" xmlns:d="{DISCOVERY}" xmlns:cam="{VIDEO}">
<s:Header><w:RelatesTo>{id}</w:RelatesTo></s:Header>
<s:Body><d:ProbeMatches><d:ProbeMatch><d:Types>cam:Device cam:NetworkVideoTransmitter</d:Types></d:ProbeMatch></d:ProbeMatches></s:Body></s:Envelope>"#
        )
    }

    #[test]
    fn only_current_video_matches_are_accepted() {
        let xml = reply("uuid:1");
        assert!(matches_probe(xml.as_bytes(), "uuid:1"));
        assert!(!matches_probe(xml.as_bytes(), "uuid:2"));
        assert!(!matches_probe(
            xml.replace(VIDEO, "other").as_bytes(),
            "uuid:1"
        ));
        assert!(!matches_probe(
            xml.replace("NetworkVideoTransmitter", "Receiver")
                .as_bytes(),
            "uuid:1"
        ));
        assert!(!matches_probe(b"<invalid", "uuid:1"));
    }

    #[test]
    fn loopback_probe_collects_one_address_for_repeated_replies() {
        let peer = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let std::net::SocketAddr::V4(target) = peer.local_addr().unwrap() else {
            unreachable!()
        };
        let worker = std::thread::spawn(move || {
            let mut buf = [0; 2048];
            let (len, addr) = peer.recv_from(&mut buf).unwrap();
            let doc =
                roxmltree::Document::parse(std::str::from_utf8(&buf[..len]).unwrap()).unwrap();
            let id = doc
                .descendants()
                .find(|n| n.has_tag_name((ADDRESS, "MessageID")))
                .unwrap()
                .text()
                .unwrap();
            for _ in 0..2 {
                peer.send_to(reply(id).as_bytes(), addr).unwrap();
            }
        });
        let result = scan(
            Ipv4Addr::new(127, 0, 0, 2),
            target,
            Duration::from_millis(500),
        )
        .unwrap();
        worker.join().unwrap();
        assert_eq!(result, [Ipv4Addr::LOCALHOST]);
    }
}
