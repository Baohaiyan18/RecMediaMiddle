use super::*;

#[derive(serde::Deserialize)]
#[serde(tag = "driver", rename_all = "snake_case")]
pub enum Probe {
    Apcr,
    P2 { user: String, password: String },
    Sony { login: Option<sony::Login> },
    Visca { port: u16 },
}

const AIDA_MODELS: [&str; 9] = [
    "PTZ-X12-IP",
    "PTZ-X20-IP",
    "PTZ-NDI-X12",
    "PTZ-NDI-X18",
    "PTZ-NDI-X20",
    "PTZ-NDI3-X20",
    "PTZ4K-NDI-X12",
    "PTZ4K-NDI-X30",
    "PTZ4K12G-FNDI-X30",
];

pub(super) fn profile(kind: &str, r: &mut Report) -> ReadResult<()> {
    let (brand, iris_max, shutter_base) = match kind {
        "obsbot" => ("OBSBOT", 12, 1),
        "aida" => ("AIDA", 12, 1),
        "telycam" => ("Telycam", 13, 5),
        _ => return Err(INVALID),
    };
    let model = r.model.as_deref().unwrap_or_default().to_ascii_uppercase();
    let hinted = match kind {
        "aida" => AIDA_MODELS.iter().any(|s| model.contains(s)),
        "telycam" => model.contains("TELYCAM") || model.contains("TLC-"),
        _ => model.contains("OBSBOT") || model.contains("TAIL AIR") || model.contains("TAIL 2"),
    };
    let vendor = r
        .values
        .iter()
        .find(|(k, _)| *k == "Mã hãng")
        .map(|(_, v)| v.as_str());
    let conflict = kind == "telycam" && vendor.is_some_and(|v| v != "0x0003");
    let known = hinted && (kind != "telycam" || vendor == Some("0x0003"));
    let note = if conflict {
        "Mã hãng khác 0x0003, giữ mã gốc"
    } else if known {
        "Khớp dấu hiệu model"
    } else {
        "Chưa xác minh model"
    };
    r.values
        .push(("Cấu hình VISCA", format!("{brand} · {note}")));
    if conflict {
        return Ok(());
    }
    // Reference tables are approximations. Keep the camera's raw code alongside them.
    const IRIS: [&str; 13] = [
        "1.8", "2.0", "2.4", "2.8", "3.4", "4.0", "4.8", "5.6", "6.8", "8.0", "9.6", "11", "14",
    ];
    const SHUTTER: [u32; 17] = [
        30, 60, 90, 100, 125, 180, 250, 350, 500, 725, 1000, 1500, 2000, 3000, 4000, 6000, 10000,
    ];
    for (label, text) in &mut r.values {
        let Some(code) = text
            .strip_prefix("0x")
            .and_then(|s| usize::from_str_radix(s, 16).ok())
        else {
            continue;
        };
        let hint = match *label {
            "Iris" if (1..=iris_max).contains(&code) => format!("f/{}", IRIS[iris_max - code]),
            "Shutter" if (shutter_base..shutter_base + 17).contains(&code) => {
                format!("1/{} s", SHUTTER[code - shutter_base])
            }
            "Gain" if kind == "telycam" && code <= 15 => format!("{} dB", code * 2),
            "Gain" if kind == "obsbot" && code <= 7 => format!("mức {code}"),
            "Focus" if kind == "obsbot" && code <= 49152 => {
                format!("{:.1}%", code as f64 * 100.0 / 49152.0)
            }
            _ => continue,
        };
        text.push_str(&format!(" · ≈ {hint}"));
    }
    Ok(())
}

#[tauri::command]
pub async fn vendor_probe(
    state: tauri::State<'_, crate::Shared>,
    device: u64,
    version: u64,
    index: u32,
    ip: Ipv4Addr,
    prefix: u8,
    probe: Probe,
) -> Result<Report, String> {
    let apcr = matches!(probe, Probe::Apcr);
    let lookup = || {
        let guard = state.lock().unwrap();
        let reg = &guard.lab.settings.registry;
        if apcr {
            reg.apcr_target(device, version)
                .map(|addr| (addr, "apcr".to_owned(), None))
        } else {
            reg.camera_target(device, version)
        }
    };
    let (target, kind, expected) = lookup()?;
    let check = || {
        lookup()?;
        crate::identity::check_lan(index, ip, prefix, target)
    };
    check()?;
    let addr = |port| SocketAddrV4::new(target, port);
    let report = match (kind.as_str(), probe) {
        ("apcr", Probe::Apcr) => apcr::read(ip, addr(80), addr(2390), 11582).await?,
        ("panasonic-aw-cx", Probe::P2 { user, password }) => {
            p2::read(ip, addr(49152), &user, &password).await?
        }
        ("sony", Probe::Sony { login }) => {
            sony::operate(ip, target, expected.as_deref(), login, None, None, check).await?
        }
        (
            "obsbot" | "aida" | "telycam",
            Probe::Visca {
                port: port @ (1259 | 52381),
            },
        ) => {
            let identity = crate::identity::camera_identity(index, ip, prefix, target).await;
            if let (Some(a), Ok(b)) = (&expected, &identity) {
                if *a != b.serial {
                    return Err("Serial ONVIF không khớp.".into());
                }
            }
            let mut r = visca_summary(ip, addr(port), port == 1259, true, check).await?;
            match identity {
                Ok(info) => {
                    r.model = Some(info.model);
                    r.firmware = Some(info.firmware);
                    r.serial = Some(info.serial)
                }
                Err(e) => r.values.push(("ONVIF", e)),
            }
            if kind == "aida" {
                check()?;
                aida::read(ip, addr(80), &mut r).await?;
            }
            profile(&kind, &mut r)?;
            r
        }
        _ => return Err("Giao thức không khớp loại thiết bị hoặc cổng đã chọn.".into()),
    };
    check()?;
    if matches!((&expected,&report.serial),(Some(a),Some(b)) if a!=b) {
        return Err("Serial không khớp với camera đã lưu.".into());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visca_profiles_use_vendor_indices_and_keep_raw_codes() {
        for (kind, model, iris, gain, shutter) in [
            ("obsbot", "Tail 2", "f/1.8", "mức 5", "1/125 s"),
            ("aida", "PTZ4K-NDI-X12", "f/1.8", "0x05", "1/125 s"),
            ("telycam", "TLC-300-IP", "f/2.0", "10 dB", "1/30 s"),
        ] {
            let mut r = Report {
                model: Some(model.into()),
                values: vec![("Mã hãng", "0x0003".into())],
                ..Report::default()
            };
            for (q, code, n) in [
                (Inquiry::Iris, 0x4b, 12),
                (Inquiry::Gain, 0x4c, 5),
                (Inquiry::Shutter, 0x4a, 5),
            ] {
                assert_eq!(q.query(), [129, 9, 4, code, 255]);
                r.values.extend(q.decode(&[0, 0, 0, n]).unwrap().values)
            }
            profile(kind, &mut r).unwrap();
            for (row, suffix) in r.values[1..4].iter().zip([iris, gain, shutter]) {
                assert!(
                    row.1.starts_with("0x") && row.1.ends_with(suffix),
                    "{row:?}"
                );
            }
            assert!(r.values.last().unwrap().1.contains("Khớp"));
        }
    }
    #[test]
    fn telycam_vendor_mismatch_and_unknown_indices_keep_raw_values() {
        let mut r = Report {
            values: vec![
                ("Mã hãng", "0x0001".into()),
                ("Iris", "0x01".into()),
                ("Shutter", "0xFF".into()),
            ],
            ..Report::default()
        };
        profile("telycam", &mut r).unwrap();
        assert_eq!(r.values[1].1, "0x01");
        assert!(r.values.last().unwrap().1.contains("khác"));
        profile("aida", &mut r).unwrap();
        assert_eq!(r.values[2].1, "0xFF");
        assert!(profile("sony", &mut r).is_err());
    }
}
