use super::*;
use regex::Regex;
use serde_json::json;
use std::collections::BTreeMap;

// Parse only numeric labels from the camera's scripts. Never execute device JavaScript.
fn table(script: &str, name: &str, min: u8, max: u8) -> BTreeMap<u8, String> {
    let pattern = if name.starts_with("frameBite") {
        format!(r"\b{name}\s*:\s*function\s*\([^)]*\)\s*\{{")
    } else {
        format!(r"\b(?:const|let|var)\s+{name}\s*=\s*\{{")
    };
    let mut values = BTreeMap::new();
    let Some(start) = Regex::new(&pattern).unwrap().find(script) else {
        return values;
    };
    let mut depth = 1;
    let body = &script[start.end()..];
    let Some(end) = body.find(|c| {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => (),
        }
        depth == 0
    }) else {
        return values;
    };
    let entries = Regex::new(r#"([0-9]+)\s*:\s*["']([^"']{1,24})["']"#).unwrap();
    let numeric = |s: &str| s.trim().parse::<f64>().ok().filter(|v| v.is_finite());
    for entry in entries.captures_iter(&body[..end]) {
        let Ok(code) = entry[1].parse::<u8>() else {
            continue;
        };
        if !(min..=max).contains(&code) {
            continue;
        }
        let text = entry[2].trim().to_ascii_lowercase();
        let label = match name {
            "irisMap" => numeric(text.trim_start_matches("f/").trim_start_matches('f'))
                .filter(|n| *n > 0.)
                .map(|n| format!("f/{n}")),
            "gainMap" => numeric(text.trim_end_matches("db")).map(|n| format!("{n} dB")),
            _ => text.split_once('/').and_then(|(a, b)| {
                let (a, b) = (numeric(a)?, numeric(b)?);
                (a > 0. && b > 0.).then(|| format!("{a}/{b} s"))
            }),
        };
        if let Some(label) = label {
            values.insert(code, label);
        }
    }
    values
}

#[derive(Default)]
pub(super) struct Tables(BTreeMap<&'static str, Vec<u8>>);
impl Tables {
    pub(super) fn check(&self, op: &str, value: i32) -> ReadResult<()> {
        let code = u8::try_from(value).map_err(|_| INVALID)?;
        let valid = match self.0.get(op) {
            Some(codes) => codes.contains(&code),
            None => match op {
                "iris" => (1..=12).contains(&code),
                "shutter" => (1..=17).contains(&code),
                "gain" => code <= 15,
                _ => false,
            },
        };
        if valid {
            Ok(())
        } else {
            Err("Mã không thuộc bảng AIDA hiện tại. Đọc lại trạng thái camera.")
        }
    }
}

fn apply(r: &mut Report, iris: &str, common: &str, fps: Option<i64>) -> Tables {
    let mut tables = Tables::default();
    let shutter = match fps {
        Some(25 | 50) => "frameBite25",
        Some(24 | 30 | 60 | 120) => "frameBite30",
        _ => "",
    };
    let mut found = false;
    for (field, title, script, name, min, max) in [
        ("Iris", "Bảng iris", iris, "irisMap", 0, 13),
        ("Gain", "Bảng gain", common, "gainMap", 0, 15),
        ("Shutter", "Bảng shutter", common, shutter, 5, 21),
    ] {
        if name.is_empty() {
            continue;
        }
        let map = table(script, name, min, max);
        if map.is_empty() {
            continue;
        }
        found = true;
        let op = match field {
            "Iris" => "iris",
            "Gain" => "gain",
            _ => "shutter",
        };
        tables.0.insert(op, map.keys().copied().collect());
        for (key, raw) in &mut r.values {
            if *key != field {
                continue;
            }
            if let Some(code) = raw
                .strip_prefix("0x")
                .and_then(|s| u8::from_str_radix(s, 16).ok())
            {
                raw.push_str(" · ");
                raw.push_str(
                    map.get(&code)
                        .map(String::as_str)
                        .unwrap_or("ngoài bảng máy"),
                );
            }
        }
        r.values.push((
            title,
            map.iter()
                .map(|(k, v)| format!("0x{k:02X} = {v}"))
                .collect::<Vec<_>>()
                .join(" · "),
        ));
    }
    r.values.push((
        "AIDA HTTP",
        if found {
            "Dấu ≈ chỉ giá trị từ bảng mặc định"
        } else {
            "Không đọc được bảng máy, dùng bảng mặc định"
        }
        .into(),
    ));
    tables
}

pub(super) async fn read(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    r: &mut Report,
) -> ReadResult<Tables> {
    let c = http_client(local)?;
    let mut fps = None;
    let query = json!({
        "image":{"frame_rate":true},
        "system":{"app_version":true,"device_name":true,"serial_number":true}
    });
    if let Ok(data) = web_control::fcgi(&c, addr, "get", query, None, false).await {
        fps = web_control::number(&data["image"]["frame_rate"]);
        if let Some(n) = fps {
            r.values.push(("Frame rate", n.to_string()));
        }
        for (field, label) in [
            ("app_version", "Phiên bản AIDA"),
            ("device_name", "Tên AIDA"),
            ("serial_number", "Serial AIDA"),
        ] {
            if let Some(text) = data["system"][field].as_str().and_then(|s| clean(s).ok()) {
                r.values.push((label, text));
            }
        }
    }
    let iris = get(&c, addr, "/js/iris.js").await.unwrap_or_default();
    let common = get(&c, addr, "/js/common.js").await.unwrap_or_default();
    Ok(apply(r, &iris, &common, fps))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dynamic_tables_match_rate_and_preserve_unknown_codes() {
        let common="let gainMap={5:'-3dB',16:'9dB'}; var map={frameBite25:function(){return {5:'1/25',4:'1/2'}},frameBite30:function(x){return {5:'1/30'}}}";
        for (rate, expected) in [(50, "0x05 · 1/25 s"), (24, "0x05 · 1/30 s"), (29, "0x05")] {
            let mut r = Report {
                values: vec![
                    ("Iris", "0x0D".into()),
                    ("Gain", "0x05".into()),
                    ("Shutter", "0x05".into()),
                    ("Gain", "0x01".into()),
                ],
                ..Default::default()
            };
            let tables = apply(
                &mut r,
                "const irisMap = {13:'F/1.8', 2:'NaN', 14:'F4'}",
                common,
                Some(rate),
            );
            assert!(tables.check("iris", 13).is_ok());
            assert!(tables.check("iris", 2).is_err());
            assert!(Tables::default().check("iris", 13).is_err());
            assert_eq!(r.values[0].1, "0x0D · f/1.8");
            assert_eq!(r.values[1].1, "0x05 · -3 dB");
            assert_eq!(r.values[2].1, expected);
            assert_eq!(r.values[3].1, "0x01 · ngoài bảng máy");
            assert_eq!(r.values[4].1, "0x0D = f/1.8");
            assert_eq!(r.values[5].1, "0x05 = -3 dB");
        }
        assert!(table("var irisMap={1:'F2'", "irisMap", 0, 13).is_empty());
    }
}
