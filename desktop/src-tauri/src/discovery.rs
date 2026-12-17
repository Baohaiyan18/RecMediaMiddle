use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    time::{Duration, Instant},
};

const SOAP: &str = "http://www.w3.org/2003/05/soap-envelope";
const ADDRESS: &str = "http://schemas.xmlsoap.org/ws/2004/08/addressing";
const DISCOVERY: &str = "http://schemas.xmlsoap.org/ws/2005/04/discovery";
const VIDEO: &str = "http://www.onvif.org/ver10/network/wsdl";
const DEVICE: &str = "http://www.onvif.org/ver10/device/wsdl";

#[derive(Debug, serde::Serialize)]
pub struct FoundCamera {
    ip: Ipv4Addr,
    onvif_uuid: Option<String>,
    conflicting_uuids: Vec<String>,
}

#[tauri::command]
pub async fn discover_cameras(
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
) -> Result<Vec<FoundCamera>, String> {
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

fn scan(ip: Ipv4Addr, target: SocketAddrV4, timeout: Duration) -> io::Result<Vec<FoundCamera>> {
    let socket = UdpSocket::bind((ip, 0))?;
    socket2::SockRef::from(&socket).set_multicast_if_v4(&ip)?;
    socket.set_multicast_ttl_v4(1)?;
    // Some devices answer only a tds:Device probe, so send both types.
    let ids = [(VIDEO, "NetworkVideoTransmitter"), (DEVICE, "Device")].map(|(ns, kind)| {
        let id = format!("uuid:{}", uuid::Uuid::new_v4());
        let probe = format!(
            r#"<s:Envelope xmlns:s="{SOAP}" xmlns:a="{ADDRESS}" xmlns:d="{DISCOVERY}" xmlns:t="{ns}">
<s:Header><a:MessageID>{id}</a:MessageID><a:To>urn:schemas-xmlsoap-org:ws:2005:04:discovery</a:To>
<a:Action>{DISCOVERY}/Probe</a:Action></s:Header>
<s:Body><d:Probe><d:Types>t:{kind}</d:Types></d:Probe></s:Body></s:Envelope>"#
        );
        (id, probe)
    });
    for (_, probe) in &ids {
        socket.send_to(probe.as_bytes(), target)?;
    }
    let ids = ids.map(|(id, _)| id);
    let deadline = Instant::now() + timeout;
    let mut found = BTreeMap::<_, BTreeSet<_>>::new();
    let mut buffer = vec![0; 65535];
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        match socket.recv_from(&mut buffer) {
            Ok((len, from)) => {
                // Use the sender only. Never follow URLs advertised by a device.
                if let std::net::IpAddr::V4(peer) = from.ip() {
                    if peer == ip {
                        continue;
                    }
                    for endpoint in probe_matches(&buffer[..len], &ids) {
                        found.entry(peer).or_default().insert(endpoint);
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
    Ok(summarize(found))
}

fn summarize(found: BTreeMap<Ipv4Addr, BTreeSet<Option<String>>>) -> Vec<FoundCamera> {
    // Keep all UUIDs until we have checked for conflicts across IPs.
    let mut counts = BTreeMap::new();
    for uuid in found.values().flat_map(|ids| ids.iter().flatten()) {
        *counts.entry(uuid).or_insert(0) += 1;
    }
    found
        .iter()
        .map(|(&ip, ids)| {
            let conflict = ids.len() > 1 || ids.iter().flatten().any(|id| counts[id] > 1);
            let onvif_uuid = if conflict {
                None
            } else {
                ids.first().cloned().flatten()
            };
            FoundCamera {
                ip,
                onvif_uuid,
                conflicting_uuids: if conflict {
                    ids.iter().flatten().cloned().collect()
                } else {
                    vec![]
                },
            }
        })
        .collect()
}

fn probe_matches(bytes: &[u8], ids: &[String]) -> Vec<Option<String>> {
    let Ok(xml) = std::str::from_utf8(bytes) else {
        return vec![];
    };
    let Ok(doc) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let root = doc.root_element();
    if !root.has_tag_name((SOAP, "Envelope"))
        || !root
            .children()
            .filter(|n| n.has_tag_name((SOAP, "Header")))
            .flat_map(|n| n.children())
            .any(|n| {
                n.has_tag_name((ADDRESS, "RelatesTo"))
                    && n.text()
                        .is_some_and(|t| ids.iter().any(|id| id == t.trim()))
            })
    {
        return vec![];
    }
    root.children()
        .filter(|n| n.has_tag_name((SOAP, "Body")))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name((DISCOVERY, "ProbeMatches")))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name((DISCOVERY, "ProbeMatch")))
        .filter(|m| {
            m.children()
                .filter(|n| n.has_tag_name((DISCOVERY, "Types")))
                .any(|n| {
                    n.text().unwrap_or_default().split_whitespace().any(|name| {
                        let (prefix, local) = name
                            .split_once(':')
                            .map_or((None, name), |(p, l)| (Some(p), l));
                        let ns = n.lookup_namespace_uri(prefix);
                        (local == "NetworkVideoTransmitter" && ns == Some(VIDEO))
                            || (local == "Device" && ns == Some(DEVICE))
                    })
                })
        })
        .map(|m| {
            let mut addresses = m
                .children()
                .filter(|n| n.has_tag_name((ADDRESS, "EndpointReference")))
                .flat_map(|n| n.children())
                .filter(|n| n.has_tag_name((ADDRESS, "Address")));
            let address = addresses.next()?.text()?.trim();
            if addresses.next().is_some() {
                return None;
            }
            let uuid =
                uuid::Uuid::parse_str(address.strip_prefix("uuid:").unwrap_or(address)).ok()?;
            (!uuid.is_nil()).then(|| uuid.to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches_probe(bytes: &[u8], id: &str) -> bool {
        !probe_matches(bytes, &[id.to_owned()]).is_empty()
    }

    #[test]
    fn endpoint_is_optional_and_scoped_to_the_video_match() {
        let uuid = "aabbccdd-1234-4123-8111-123456789abc";
        let xml = reply("uuid:1").replace("<d:Types>", &format!("<w:EndpointReference><w:Address>urn:uuid:{uuid}</w:Address></w:EndpointReference><d:Types>"));
        assert_eq!(
            probe_matches(xml.as_bytes(), &["uuid:1".to_owned()]),
            [Some(uuid.into())]
        );
        assert_eq!(
            probe_matches(
                xml.replace(uuid, "invalid").as_bytes(),
                &["uuid:1".to_owned()]
            ),
            [None]
        );
        let other = xml.replace("<d:Types>", "</d:ProbeMatch><d:ProbeMatch><d:Types>");
        assert_eq!(
            probe_matches(other.as_bytes(), &["uuid:1".to_owned()]),
            [None]
        );
    }

    #[test]
    fn ambiguous_addresses_also_block_other_ips_sharing_their_uuids() {
        let ip = |n| Ipv4Addr::new(192, 0, 2, n);
        let a = Some(uuid::Uuid::new_v4().to_string());
        let b = Some(uuid::Uuid::new_v4().to_string());
        let results = summarize(BTreeMap::from([
            (ip(1), BTreeSet::from([a.clone(), b.clone()])),
            (ip(2), BTreeSet::from([a])),
            (ip(3), BTreeSet::from([b, None])),
            (ip(4), BTreeSet::from([None])),
        ]));
        assert!(results[..3]
            .iter()
            .all(|r| !r.conflicting_uuids.is_empty() && r.onvif_uuid.is_none()));
        assert_eq!(results[0].conflicting_uuids.len(), 2);
        assert!(results[3].conflicting_uuids.is_empty());
    }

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
    fn device_only_replies_are_accepted_for_either_probe() {
        let xml = reply("uuid:2").replace("cam:Device cam:NetworkVideoTransmitter", "tds:Device");
        let xml = xml.replace("<s:Body>", &format!(r#"<s:Body xmlns:tds="{DEVICE}">"#));
        let ids = ["uuid:1".to_owned(), "uuid:2".to_owned()];
        assert_eq!(probe_matches(xml.as_bytes(), &ids).len(), 1);
        assert!(probe_matches(xml.as_bytes(), &ids[..1]).is_empty());
        assert!(!matches_probe(
            xml.replace(DEVICE, VIDEO).as_bytes(),
            "uuid:2"
        ));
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
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].ip, Ipv4Addr::LOCALHOST);
        assert_eq!(result[0].onvif_uuid, None);
    }
}
