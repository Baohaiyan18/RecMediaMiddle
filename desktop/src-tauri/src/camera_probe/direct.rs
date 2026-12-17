use super::control::{SENT, UNCERTAIN, UNSUPPORTED};
use super::*;
use serde_json::{json, Value};

fn json_reply(body: &str) -> ReadResult<Value> {
    serde_json::from_str(body).map_err(|_| INVALID)
}

async fn write(request: reqwest::RequestBuilder, body: Value) -> ReadResult<String> {
    let request = request
        .header("Content-Type", "application/json")
        .body(body.to_string());
    request_text(request).await.map_err(|_| UNCERTAIN)
}

// Step through the order advertised by this body, including vendor-specific labels.
async fn choice(
    c: &Client,
    addr: SocketAddrV4,
    canon: bool,
    key: &str,
    step: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let path = if canon {
        format!("/ccapi/ver100/shooting/settings/{key}")
    } else {
        format!("/ctrl/get?k={key}")
    };
    let data = json_reply(&get(c, addr, &path).await?)?;
    if !canon && (data["key"] != key || data["code"] != 0 || data["ro"] != 0 || data["type"] != 1) {
        return Err(UNSUPPORTED.into());
    }
    let options = data[if canon { "ability" } else { "opts" }]
        .as_array()
        .ok_or(UNSUPPORTED)?;
    let mut matches = options
        .iter()
        .enumerate()
        .filter(|(_, x)| **x == data["value"]);
    let (i, _) = matches.next().ok_or(UNSUPPORTED)?;
    if matches.next().is_some() {
        return Err(INVALID.into());
    }
    let index = i.checked_add_signed(step as isize).ok_or(UNSUPPORTED)?;
    let next = clean(
        options
            .get(index)
            .and_then(|n| n.as_str())
            .ok_or(UNSUPPORTED)?,
    )?;
    check()?;
    if canon {
        write(c.put(format!("http://{addr}{path}")), json!({"value":next})).await?;
    } else {
        let mut url =
            reqwest::Url::parse(&format!("http://{addr}/ctrl/set")).map_err(|_| INVALID)?;
        url.query_pairs_mut().append_pair(key, &next);
        let reply = request_text(c.get(url)).await.map_err(|_| UNCERTAIN)?;
        if json_reply(&reply).map_err(|_| UNCERTAIN)?["code"] != 0 {
            return Err(UNCERTAIN.into());
        }
    }
    let after =
        json_reply(&get(c, addr, &path).await.map_err(|_| UNCERTAIN)?).map_err(|_| UNCERTAIN)?;
    if after["value"] != next || (!canon && (after["key"] != key || after["code"] != 0)) {
        return Err(UNCERTAIN.into());
    }
    Ok(format!("{key} · {next}"))
}

async fn blackmagic(
    c: &Client,
    addr: SocketAddrV4,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let (path, key, value) = match (op, v) {
        ("record", 0 | 1) => ("transports/0/record", "recording", json!(v == 1)),
        ("wb", 2500..=10000) => ("video/whiteBalance", "whiteBalance", json!(v)),
        ("tint", -50..=50) => ("video/whiteBalanceTint", "whiteBalanceTint", json!(v)),
        ("focus" | "iris" | "zoom", 0..=100) => {
            let path = match op {
                "focus" => "lens/focus",
                "iris" => "lens/iris",
                _ => "lens/zoom",
            };
            (path, "normalised", json!(v as f64 / 100.0))
        }
        ("af" | "wb_auto", 0) => {
            let (path, body) = if op == "af" {
                (
                    "lens/focus/doAutoFocus",
                    json!({"position":{"x":0.5,"y":0.5}}),
                )
            } else {
                ("video/whiteBalance/doAuto", json!({}))
            };
            check()?;
            write(c.put(format!("http://{addr}/control/api/v1/{path}")), body).await?;
            return Ok(SENT.into());
        }
        _ => return Err(UNSUPPORTED.into()),
    };
    let path = format!("/control/api/v1/{path}");
    let before = json_reply(&get(c, addr, &path).await?)?;
    if before[key].is_number() != value.is_number()
        || before[key].is_boolean() != value.is_boolean()
    {
        return Err(UNSUPPORTED.into());
    }
    if before[key] != value {
        check()?;
        write(c.put(format!("http://{addr}{path}")), json!({(key):value})).await?;
        tokio::time::sleep(Duration::from_millis(250)).await;
        let after = json_reply(&get(c, addr, &path).await.map_err(|_| UNCERTAIN)?)
            .map_err(|_| UNCERTAIN)?;
        if after[key] != value && !(value.is_number() && after[key].as_f64() == value.as_f64()) {
            return Err(UNCERTAIN.into());
        }
    }
    Ok(format!("Blackmagic · {path} · {key} = {value}"))
}

pub(super) async fn command(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    kind: &str,
    op: &str,
    v: i32,
    expected: Option<&str>,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let info = read(local, addr, kind).await?;
    if matches!((expected,info.serial.as_deref()),(Some(a),Some(b)) if a!=b) {
        return Err("Serial camera không khớp.".into());
    }
    if op == "status" {
        return Ok(lens::summary(info));
    }
    let c = http_client(local)?;
    let url = |path: &str| format!("http://{addr}{path}");
    check()?;
    match (kind, op, v) {
        ("sony" | "sony-legacy", _, 0 | 1) => {
            // Sony SRG CGI is optional. A system descriptor alone cannot authorize a setting.
            let (group, key, modes) = match op {
                "af" => ("camera", "FocusMode", ["manual", "auto"]),
                "auto_wb" => ("imaging", "WhiteBalanceMode", ["manual", "auto"]),
                "auto_exp" => ("imaging", "ExposureMode", ["manual", "auto"]),
                _ => return Err(UNSUPPORTED.into()),
            };
            let query = format!("/command/inquiry.cgi?inq={group}");
            let parse_value = |body: &str| {
                field(
                    body.trim()
                        .split('&')
                        .filter_map(|pair| pair.split_once('=')),
                    key,
                )?
                .ok_or(UNSUPPORTED)
            };
            let before = parse_value(&get(&c, addr, &query).await?)?;
            let value = modes[v as usize];
            if before != value {
                check()?;
                get(&c, addr, &format!("/command/{group}.cgi?{key}={value}"))
                    .await
                    .map_err(|_| UNCERTAIN)?;
                let after = get(&c, addr, &query).await.map_err(|_| UNCERTAIN)?;
                if parse_value(&after).map_err(|_| UNCERTAIN)? != value {
                    return Err(UNCERTAIN.into());
                }
            }
            return Ok(format!("Sony CGI · {key} = {value}"));
        }
        ("blackmagic", _, _) => return blackmagic(&c, addr, op, v, check).await,
        ("canon-eos-r", "iso" | "av" | "tv" | "wb", -1 | 1) => {
            return choice(&c, addr, true, op, v, check).await
        }
        ("canon-eos-r", "record", 0 | 1) => {
            let body = write(
                c.post(url("/ccapi/ver100/shooting/control/recbutton")),
                json!({"action":if v==1{"start"}else{"stop"}}),
            )
            .await?;
            if !body.trim().is_empty() {
                let reply = json_reply(&body).map_err(|_| UNCERTAIN)?;
                if !reply.is_object()
                    || reply.get("message").is_some()
                    || reply.get("error").is_some()
                {
                    return Err(UNCERTAIN.into());
                }
            }
        }
        ("lumix", "record", 0 | 1) => {
            let path = if v == 1 {
                "/cam.cgi?mode=camcmd&value=video_recstart"
            } else {
                "/cam.cgi?mode=camcmd&value=video_recstop"
            };
            let body = get(&c, addr, path).await.map_err(|_| UNCERTAIN)?;
            let doc = roxmltree::Document::parse(&body).map_err(|_| UNCERTAIN)?;
            let root = doc.root_element();
            if !root.has_tag_name("camrply")
                || root
                    .children()
                    .find(|n| n.has_tag_name("result"))
                    .and_then(|n| n.text())
                    != Some("ok")
            {
                return Err(UNCERTAIN.into());
            }
        }
        ("birddog", "save" | "recall", 1..=8) => {
            write(
                c.post(url(&format!("/{op}"))),
                json!({"Preset":format!("Preset-{v}")}),
            )
            .await?;
        }
        ("z-cam", _, _) => {
            let path = match (op, v) {
                ("iso" | "iris" | "wb", -1 | 1) => "",
                ("record", 1) => "/ctrl/rec?action=start",
                ("record", 0) => "/ctrl/rec?action=stop",
                ("af", 0) => "/ctrl/af",
                ("focus_step", -1) => "/ctrl/set?mf_drive=-1",
                ("focus_step", 1) => "/ctrl/set?mf_drive=1",
                _ => return Err(UNSUPPORTED.into()),
            };
            if json_reply(&get(&c, addr, "/ctrl/session").await?)?["code"] != 0 {
                return Err("Z CAM từ chối phiên điều khiển.".into());
            }
            let result = async {
                check()?;
                if path.is_empty() {
                    return choice(&c, addr, false, op, v, check).await;
                }
                let body = get(&c, addr, path).await.map_err(|_| UNCERTAIN)?;
                if json_reply(&body).map_err(|_| UNCERTAIN)?["code"] != 0 {
                    return Err(String::from(UNCERTAIN));
                }
                Ok(SENT.to_string())
            }
            .await;
            let _ = get(&c, addr, "/ctrl/session?action=quit").await;
            return result;
        }
        _ => return Err(UNSUPPORTED.into()),
    }
    Ok(SENT.into())
}
