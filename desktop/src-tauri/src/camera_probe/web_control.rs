use super::control::{SENT, UNCERTAIN, UNSUPPORTED};
use super::*;
use serde_json::{json, Value};

async fn fetch(req: reqwest::RequestBuilder) -> ReadResult<Value> {
    serde_json::from_str(&request_text(req).await?).map_err(|_| INVALID)
}
fn json_body(req: reqwest::RequestBuilder, v: &Value) -> reqwest::RequestBuilder {
    req.header("Content-Type", "application/json")
        .body(v.to_string())
}

pub(super) async fn fcgi(
    c: &Client,
    addr: SocketAddrV4,
    method: &str,
    mut body: Value,
    key: Option<i64>,
    login: bool,
) -> ReadResult<Value> {
    let url = format!("http://{addr}/cgi-bin/web.fcgi");
    let request = if login || key.is_some() {
        if let Some(k) = key {
            body["key"] = k.into()
        }
        json_body(c.post(format!("{url}?func={method}")), &body)
    } else {
        let mut url = reqwest::Url::parse(&url).map_err(|_| INVALID)?;
        url.query_pairs_mut()
            .append_pair("func", &format!("{method}{body}"));
        c.get(url)
    };
    let reply = fetch(request).await?;
    if reply["status"] != true {
        return Err("Camera từ chối lệnh. Kiểm tra tài khoản và quyền điều khiển.");
    }
    Ok(reply)
}

const AI: [(&str, &str); 9] = [
    ("enable", "Tracking"),
    ("mode", "Chế độ"),
    ("peoplePos", "Vị trí"),
    ("peopleRation", "Tỷ lệ"),
    ("switchTime", "Mất mục tiêu (0,1 s)"),
    ("boardDetectEn", "Bảng"),
    ("zoomLock", "Khóa zoom"),
    ("tiltLock", "Khóa tilt"),
    ("PTLimit", "Giới hạn PT"),
];
pub(super) fn number(v: &Value) -> Option<i64> {
    v.as_i64()
        .or_else(|| v.as_bool().map(i64::from))
        .or_else(|| v.as_str()?.parse().ok())
}
pub(super) async fn tracking(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    user: &str,
    password: &str,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let c = http_client(local)?;
    let key = if user.is_empty() && password.is_empty() {
        None
    } else {
        if user.is_empty()
            || password.is_empty()
            || user.contains(':')
            || user.len() > 128
            || password.len() > 256
        {
            return Err(INVALID.into());
        }
        let auth = fcgi(
            &c,
            addr,
            "get",
            json!({"system":{"login":format!("{user}:{password}")}}),
            None,
            true,
        )
        .await?;
        Some(number(&auth["system"]["login"]).ok_or(INVALID)?)
    };
    if matches!(op, "record" | "record_status") {
        let read = || fcgi(&c, addr, "get", json!({"record":true}), key, false);
        let mut data = read().await?;
        let record = &data["record"];
        let manual = number(&record["manual"]).ok_or(INVALID)?;
        if op == "record" {
            if !matches!(v, 0 | 1) {
                return Err(UNSUPPORTED.into());
            }
            if manual != i64::from(v) || number(&record["enable"]) != Some(v.into()) {
                let mut body = json!({"enable":v,"manual":v});
                for field in ["sel", "timeCnt", "mode", "loopRec", "format"] {
                    body[field] = number(&record[field]).ok_or(UNSUPPORTED)?.into();
                }
                check()?;
                fcgi(&c, addr, "set", json!({"record":body}), key, false)
                    .await
                    .map_err(|_| UNCERTAIN)?;
                data = read().await.map_err(|_| UNCERTAIN)?;
                if ["enable", "manual"]
                    .iter()
                    .any(|field| number(&data["record"][*field]) != Some(v.into()))
                {
                    return Err(UNCERTAIN.into());
                }
            }
        }
        let state = number(&data["record"]["state"])
            .map(|n| n.to_string())
            .unwrap_or_else(|| "—".into());
        return Ok(format!(
            "Telycam · manual {} · state {state}. Kiểm tra file trên máy.",
            number(&data["record"]["manual"]).ok_or(INVALID)?
        ));
    }
    let read = || fcgi(&c, addr, "get", json!({"ai":true}), key, false);
    let mut state = read().await?;
    if number(&state["ai"]["enable"]).is_none() {
        return Err(INVALID.into());
    }
    if op != "status" {
        match (op, v) {
            ("enable" | "boardDetectEn" | "zoomLock" | "tiltLock" | "PTLimit", 0 | 1)
            | ("mode" | "peoplePos" | "peopleRation", 0..=2)
            | ("switchTime", 1..=300) => (),
            _ => return Err(UNSUPPORTED.into()),
        }
        if number(&state["ai"][op]).is_none() {
            return Err(UNSUPPORTED.into());
        }
        check()?;
        fcgi(&c, addr, "set", json!({"ai":{(op):v}}), key, false).await?;
        state = read().await.map_err(|_| UNCERTAIN)?;
        if number(&state["ai"][op]) != Some(v.into()) {
            return Err(UNCERTAIN.into());
        }
    }
    Ok(AI
        .iter()
        .filter_map(|(k, label)| Some(format!("{label} {}", number(&state["ai"][*k])?)))
        .collect::<Vec<_>>()
        .join(" · "))
}

pub(super) async fn obsbot(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let c = http_client(local)?;
    let url = |path: &str| format!("http://{addr}/camera/sdk/{path}");
    let info = fetch(c.get(url("device_info"))).await?;
    clean(info["mac"].as_str().ok_or(INVALID)?)?;
    clean(info["device_name"].as_str().ok_or(INVALID)?)?;
    check()?;
    if matches!(op, "save" | "recall") && (1..=3).contains(&v) {
        let body = if op == "save" {
            json!({"operation":"set","id":v-1,"name":(["Q0FNIDE=","Q0FNIDI=","Q0FNIDM="][(v-1) as usize])})
        } else {
            json!({"operation":"call","id":v-1})
        };
        request_text(json_body(c.put(url("ptz/preset")), &body)).await?;
        return Ok(SENT.into());
    }
    let (path, key, expected) = match (op, v) {
        ("record", 0 | 1) => (
            "record/control",
            "recording",
            json!(if v == 1 { "on" } else { "off" }),
        ),
        ("af", 0 | 1) => (
            "image/af/mode",
            "mode",
            json!(if v == 1 { "afc" } else { "mf" }),
        ),
        ("focus", 0..=100) => ("image/af/motorposition", "position", json!(v)),
        ("zoom", 10..=50) => ("ptz/zoom", "ratio", json!(v as f64 / 10.0)),
        ("human_track", 0 | 1) => (
            "ai/workmode",
            "mode",
            json!(if v == 1 {
                "humanTrackingSingleMode"
            } else {
                "none"
            }),
        ),
        ("track_mode", 0..=2) => (
            "image/af/trackmode",
            "mode",
            json!(["global", "face", "foreground"][v as usize]),
        ),
        ("only_me", 0 | 1) => ("ai/human/onlyme", "enable", json!(v == 1)),
        ("stream", 0..=3) => (
            "ndi-rtsp-srt/control",
            "control",
            json!((["off", "ndi", "rtsp", "srt"][v as usize])),
        ),
        _ => return Err(UNSUPPORTED.into()),
    };
    let mut body = json!({(key):expected});
    if op == "zoom" {
        body["speed"] = 5.into()
    }
    request_text(json_body(c.put(url(path)), &body)).await?;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let data = fetch(c.get(url(path))).await.map_err(|_| UNCERTAIN)?;
    if data[key] != expected && !(expected.is_number() && data[key].as_f64() == expected.as_f64()) {
        return Err(UNCERTAIN.into());
    }
    Ok(format!("OBSBOT · {key} = {expected}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    async fn server(
        steps: Vec<(&'static str, Value, Value)>,
    ) -> (SocketAddrV4, tauri::async_runtime::JoinHandle<()>) {
        let local = Ipv4Addr::LOCALHOST;
        let srv = tokio::net::TcpListener::bind((local, 0)).await.unwrap();
        let addr = SocketAddrV4::new(local, srv.local_addr().unwrap().port());
        let task = tauri::async_runtime::spawn(async move {
            for (path, request, reply) in steps {
                let mut socket = BufReader::new(srv.accept().await.unwrap().0);
                let mut line = String::new();
                socket.read_line(&mut line).await.unwrap();
                assert_eq!(line, format!("{path} HTTP/1.1\r\n"));
                let mut len = 0;
                loop {
                    line.clear();
                    assert!(socket.read_line(&mut line).await.unwrap() > 0);
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                        len = n.trim().parse().unwrap()
                    }
                }
                let mut body = vec![0; len];
                socket.read_exact(&mut body).await.unwrap();
                assert_eq!(
                    serde_json::from_slice::<Value>(&body).unwrap_or(Value::Null),
                    request
                );
                let body = reply.to_string();
                socket.get_mut().write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
            }
        });
        (addr, task)
    }
    #[test]
    fn ccapi_birddog_zcam_use_their_own_endpoints() {
        tauri::async_runtime::block_on(async {
            let local = Ipv4Addr::LOCALHOST;
            for (kind, op, v, steps) in [
                (
                    "canon-eos-r",
                    "record",
                    1,
                    vec![
                        (
                            "GET /ccapi/ver100/deviceinformation",
                            Value::Null,
                            json!({"productname":"R5","firmwareversion":"1"}),
                        ),
                        (
                            "POST /ccapi/ver100/shooting/control/recbutton",
                            json!({"action":"start"}),
                            json!({}),
                        ),
                    ],
                ),
                (
                    "birddog",
                    "recall",
                    2,
                    vec![
                        (
                            "GET /about",
                            Value::Null,
                            json!({"HostName":"P200","FirmwareVersion":"1"}),
                        ),
                        ("POST /recall", json!({"Preset":"Preset-2"}), json!({})),
                    ],
                ),
                (
                    "z-cam",
                    "record",
                    0,
                    vec![
                        (
                            "GET /info",
                            Value::Null,
                            json!({"model":"E2","sw":"2","sn":"1"}),
                        ),
                        ("GET /ctrl/session", Value::Null, json!({"code":0})),
                        ("GET /ctrl/rec?action=stop", Value::Null, json!({"code":0})),
                        (
                            "GET /ctrl/session?action=quit",
                            Value::Null,
                            json!({"code":0}),
                        ),
                    ],
                ),
            ] {
                let (addr, peer) = server(steps).await;
                assert_eq!(
                    direct::command(local, addr, kind, op, v, None, || Ok(()))
                        .await
                        .unwrap(),
                    SENT
                );
                peer.await.unwrap();
            }
        });
    }

    #[test]
    fn blackmagic_reads_before_record_and_verifies_reply() {
        tauri::async_runtime::block_on(async {
            let local = Ipv4Addr::LOCALHOST;
            for recorded in [true, false] {
                let path = "GET /control/api/v1/transports/0/record";
                let (addr, peer) = server(vec![
                    (
                        "GET /control/api/v1/system/product",
                        Value::Null,
                        json!({"productName":"PYXIS","softwareVersion":"1"}),
                    ),
                    (
                        "GET /control/api/v1/video/whiteBalance",
                        Value::Null,
                        json!({"whiteBalance":5600}),
                    ),
                    (path, Value::Null, json!({"recording":false})),
                    (
                        "PUT /control/api/v1/transports/0/record",
                        json!({"recording":true}),
                        json!({}),
                    ),
                    (path, Value::Null, json!({"recording":recorded})),
                ])
                .await;
                let r =
                    direct::command(local, addr, "blackmagic", "record", 1, None, || Ok(())).await;
                assert_eq!(r.is_ok(), recorded);
                peer.await.unwrap();
            }
        });
    }

    #[test]
    fn telycam_record_preserves_settings_and_checks_manual_state() {
        tauri::async_runtime::block_on(async {
            let current =
                json!({"sel":1,"timeCnt":30,"mode":2,"loopRec":0,"format":1,"enable":0,"manual":0});
            let mut next = current.clone();
            next["enable"] = 1.into();
            next["manual"] = 1.into();
            let (addr, peer) = server(vec![
                (
                    "POST /cgi-bin/web.fcgi?func=get",
                    json!({"system":{"login":"demo:pass"}}),
                    json!({"status":true,"system":{"login":78}}),
                ),
                (
                    "POST /cgi-bin/web.fcgi?func=get",
                    json!({"key":78,"record":true}),
                    json!({"status":true,"record":current}),
                ),
                (
                    "POST /cgi-bin/web.fcgi?func=set",
                    json!({"key":78,"record":next}),
                    json!({"status":true}),
                ),
                (
                    "POST /cgi-bin/web.fcgi?func=get",
                    json!({"key":78,"record":true}),
                    json!({"status":true,"record":next}),
                ),
            ])
            .await;
            let r = tracking(
                Ipv4Addr::LOCALHOST,
                addr,
                "demo",
                "pass",
                "record",
                1,
                || Ok(()),
            )
            .await
            .unwrap();
            assert!(r.contains("manual 1"));
            peer.await.unwrap();
        });
    }

    #[test]
    fn zcam_releases_session_even_when_read_only_and_encodes_choices() {
        tauri::async_runtime::block_on(async {
            for read_only in [0, 1] {
                let get = "GET /ctrl/get?k=iris";
                let mut steps = vec![
                    ("GET /info", Value::Null, json!({"model":"E2","sw":"2"})),
                    ("GET /ctrl/session", Value::Null, json!({"code":0})),
                    (
                        get,
                        Value::Null,
                        json!({"code":0,"key":"iris","ro":read_only,"type":1,"opts":["f/2","f/2.8"],"value":"f/2"}),
                    ),
                ];
                if read_only == 0 {
                    steps.push(("GET /ctrl/set?iris=f%2F2.8", Value::Null, json!({"code":0})));
                    steps.push((
                        get,
                        Value::Null,
                        json!({"code":0,"key":"iris","value":"f/2.8"}),
                    ));
                }
                steps.push((
                    "GET /ctrl/session?action=quit",
                    Value::Null,
                    json!({"code":0}),
                ));
                let (addr, peer) = server(steps).await;
                let result =
                    direct::command(Ipv4Addr::LOCALHOST, addr, "z-cam", "iris", 1, None, || {
                        Ok(())
                    })
                    .await;
                assert_eq!(result.is_ok(), read_only == 0);
                peer.await.unwrap();
            }
        });
    }

    #[test]
    fn ccapi_steps_only_through_reported_abilities() {
        tauri::async_runtime::block_on(async {
            let info = (
                "GET /ccapi/ver100/deviceinformation",
                Value::Null,
                json!({"productname":"R5","firmwareversion":"1"}),
            );
            let get = "GET /ccapi/ver100/shooting/settings/iso";
            let setting = (
                get,
                Value::Null,
                json!({"value":"400","ability":["400","640"]}),
            );
            let (addr, peer) = server(vec![
                info.clone(),
                setting.clone(),
                (
                    "PUT /ccapi/ver100/shooting/settings/iso",
                    json!({"value":"640"}),
                    json!({}),
                ),
                (get, Value::Null, json!({"value":"640"})),
            ])
            .await;
            let result = direct::command(
                Ipv4Addr::LOCALHOST,
                addr,
                "canon-eos-r",
                "iso",
                1,
                None,
                || Ok(()),
            )
            .await
            .unwrap();
            assert!(result.contains("640"));
            peer.await.unwrap();
            let (addr, peer) = server(vec![info, setting]).await;
            assert!(direct::command(
                Ipv4Addr::LOCALHOST,
                addr,
                "canon-eos-r",
                "iso",
                -1,
                None,
                || Ok(())
            )
            .await
            .is_err());
            peer.await.unwrap();
        });
    }

    #[test]
    fn telycam_login_minimal_write_then_verify() {
        tauri::async_runtime::block_on(async {
            let get = "POST /cgi-bin/web.fcgi?func=get";
            let read = json!({"key":78,"ai":true});
            for enabled in [0, 1] {
                let (addr, peer) = server(vec![
                    (
                        get,
                        json!({"system":{"login":"demo:pass"}}),
                        json!({"status":true,"system":{"login":78}}),
                    ),
                    (
                        get,
                        read.clone(),
                        json!({"status":true,"ai":{"enable":0,"mode":2}}),
                    ),
                    (
                        "POST /cgi-bin/web.fcgi?func=set",
                        json!({"key":78,"ai":{"enable":1}}),
                        json!({"status":true}),
                    ),
                    (
                        get,
                        read.clone(),
                        json!({"status":true,"ai":{"enable":enabled,"mode":2}}),
                    ),
                ])
                .await;
                let r = tracking(
                    Ipv4Addr::LOCALHOST,
                    addr,
                    "demo",
                    "pass",
                    "enable",
                    1,
                    || Ok(()),
                )
                .await;
                peer.await.unwrap();
                assert_eq!(r.is_ok(), enabled == 1);
            }
        })
    }
    #[test]
    fn obsbot_zoom_put_and_readback() {
        tauri::async_runtime::block_on(async {
            let (addr, peer) = server(vec![
                (
                    "GET /camera/sdk/device_info",
                    Value::Null,
                    json!({"mac":"00:11:22:33:44:55","device_name":"Tail 2"}),
                ),
                (
                    "PUT /camera/sdk/ptz/zoom",
                    json!({"ratio":2.5,"speed":5}),
                    json!({}),
                ),
                (
                    "GET /camera/sdk/ptz/zoom",
                    Value::Null,
                    json!({"ratio":2.5}),
                ),
            ])
            .await;
            let r = obsbot(Ipv4Addr::LOCALHOST, addr, "zoom", 25, || Ok(())).await;
            peer.await.unwrap();
            assert!(r.unwrap().contains("2.5"));
        })
    }
}
