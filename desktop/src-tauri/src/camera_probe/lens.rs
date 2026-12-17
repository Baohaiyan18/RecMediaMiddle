use super::control::{UNCERTAIN, UNSUPPORTED};
use super::*;

const INFO: &str = "/-wvhttp-01-/info.cgi?item=s&item=c";

fn summary(report: Report) -> String {
    let mut values = vec![
        report.model.unwrap_or_default(),
        report.firmware.unwrap_or_default(),
    ];
    for (label, value) in report.values {
        values.push(format!("{label} · {value}"));
    }
    values.join(" | ")
}

fn xc_field(text: &str, key: &str) -> ReadResult<String> {
    field(text.lines().filter_map(|line| line.split_once(":=")), key)?.ok_or(UNSUPPORTED)
}

fn xc_setting(text: &str, op: &str, v: i32) -> ReadResult<(&'static str, String)> {
    let (key, value) = match (op, v) {
        ("af", 0 | 1) => ("c.1.focus", if v == 1 { "auto" } else { "manual" }),
        ("wb_auto", 0) => ("c.1.wb", "auto"),
        ("focus" | "zoom", 0..=100) => {
            let key = if op == "focus" {
                if xc_field(text, "c.1.focus")? != "manual" {
                    return Err("Tắt AF trước khi đặt vị trí lấy nét.");
                }
                "c.1.focus.value"
            } else {
                "c.1.zoom"
            };
            let number = |suffix: &str| {
                xc_field(text, &format!("{key}{suffix}"))?
                    .parse::<u32>()
                    .map_err(|_| INVALID)
            };
            let (lo, hi) = (number(".min")?, number(".max")?);
            if lo >= hi || !(lo..=hi).contains(&number("")?) {
                return Err(INVALID);
            }
            let target = u64::from(lo) + (u64::from(hi - lo) * v as u64 + 50) / 100;
            return Ok((key, target.to_string()));
        }
        _ => return Err(UNSUPPORTED),
    };
    if !xc_field(text, &format!("{key}.list"))?
        .split(',')
        .any(|s| s.trim() == value)
    {
        return Err(UNSUPPORTED);
    }
    Ok((key, value.into()))
}

pub(super) async fn xc(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let client = http_client(local)?;
    let info = get(&client, addr, INFO).await?;
    let before = parse("canon", &info)?;
    if op == "status" {
        return Ok(summary(before));
    }
    let (key, value) = xc_setting(&info, op, v)?;
    if xc_field(&info, key)? == value {
        return Ok(summary(before));
    }
    check()?;
    let path = format!("/-wvhttp-01-/control.cgi?s.priority=0&{key}={value}");
    let ack = get(&client, addr, &path).await.map_err(|_| UNCERTAIN)?;
    let replies = ack
        .lines()
        .filter_map(|line| line.split_once(":=").or_else(|| line.split_once("==")));
    if field(replies, key).map_err(|_| UNCERTAIN)?.as_ref() != Some(&value) {
        return Err(UNCERTAIN.into());
    }
    let info = get(&client, addr, INFO).await.map_err(|_| UNCERTAIN)?;
    let after = parse("canon", &info).map_err(|_| UNCERTAIN)?;
    if before.model != after.model
        || before.firmware != after.firmware
        || xc_field(&info, key).map_err(|_| UNCERTAIN)? != value
    {
        return Err(UNCERTAIN.into());
    }
    Ok(summary(after))
}

async fn ptz(client: &Client, addr: SocketAddrV4, cmd: &str) -> ReadResult<String> {
    let path = format!("/cgi-bin/aw_ptz?cmd=%23{cmd}&res=1");
    clean(&get(client, addr, &path).await?)
}

pub(super) async fn aw(
    local: Ipv4Addr,
    addr: SocketAddrV4,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    if op == "status" {
        return Ok(summary(read(local, addr, "panasonic-aw-cx").await?));
    }
    let client = http_client(local)?;
    let body = get(&client, addr, "/cgi-bin/aw_cam?cmd=QID&res=1").await?;
    let model = parse("panasonic-aw-cx", &body)?.model.ok_or(INVALID)?;
    let firmware = aw_firmware(&client, addr).await?;
    let mode = |reply: String, prefix: &str| match reply.strip_prefix(prefix) {
        Some("0") => Ok(0),
        Some("1") => Ok(1),
        _ => Err(INVALID),
    };
    let (cmd, ack, query) = match (op, v) {
        ("af" | "auto_iris", 0 | 1) => {
            let (cmd, prefix) = if op == "af" {
                ("D1", "d1")
            } else {
                ("D3", "d3")
            };
            if mode(ptz(&client, addr, cmd).await?, prefix)? == v {
                return Ok(format!("{model} · {firmware} · {prefix}{v}"));
            }
            (format!("{cmd}{v}"), format!("{prefix}{v}"), Some(cmd))
        }
        ("focus" | "iris" | "zoom", 0..=100) => {
            let axis = match op {
                "focus" => {
                    if focus_mode(&client, addr).await? {
                        return Err("Tắt AF trước khi đặt vị trí lấy nét.".into());
                    }
                    "AXF"
                }
                "iris" => {
                    if mode(ptz(&client, addr, "D3").await?, "d3")? != 0 {
                        return Err("Tắt auto iris trước khi chỉnh khẩu.".into());
                    }
                    "AXI"
                }
                _ => "AXZ",
            };
            let pos = 0x555 + ((0xfff - 0x555) * v + 50) / 100;
            (
                format!("{axis}{pos:03X}"),
                format!("{}{pos:03X}", axis.to_ascii_lowercase()),
                Some(axis),
            )
        }
        ("recall" | "save", 1..=8) => {
            let code = if op == "save" { "M" } else { "R" };
            (
                format!("{code}{:02}", v - 1),
                format!("s{:02}", v - 1),
                None,
            )
        }
        _ => return Err(UNSUPPORTED.into()),
    };
    check()?;
    if ptz(&client, addr, &cmd).await.map_err(|_| UNCERTAIN)? != ack {
        return Err(UNCERTAIN.into());
    }
    if let Some(query) = query {
        if ptz(&client, addr, query).await.map_err(|_| UNCERTAIN)? != ack {
            return Err(UNCERTAIN.into());
        }
        Ok(format!("{model} · {firmware} · Đọc lại {ack}"))
    } else {
        Ok(format!(
            "{model} · {firmware} · Phản hồi {ack}. Kiểm tra preset trên máy."
        ))
    }
}

#[test]
fn xc_uses_reported_range_and_rejects_missing_or_ambiguous_limits() {
    let zoom = "c.1.zoom:=7300\nc.1.zoom.min:=570\nc.1.zoom.max:=7300";
    assert_eq!(xc_setting(zoom, "zoom", 50).unwrap().1, "3935");
    assert!(xc_setting(zoom, "zoom", 101).is_err());
    assert!(xc_setting(zoom, "focus", 10).is_err());
    assert!(xc_setting(&format!("{zoom}\nc.1.zoom.min:=20"), "zoom", 0).is_err());
    assert!(xc_setting("c.1.focus.list:=manual", "af", 1).is_err());
    assert!(xc_setting("c.1.wb.list:=manual,auto", "wb_auto", 0).is_ok());
}
