//! Middle Control External SDK: targeted commands only, never changes the operator's CAM.
use super::control::{UNCERTAIN, UNSUPPORTED};
use super::*;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
};

const DOWN: &str = "Không đọc được Middle Control trên máy này. Kiểm tra cổng TCP và số CAM.";
fn command(gimbal: bool, op: &str, v: i32) -> ReadResult<String> {
    let cmd = match (op, v) {
        ("status", _) => "STATUS".into(),
        ("save", 1..=8) => format!("SPRESET{v}"),
        ("recall", 1..=8) => format!("PRESET{v}"),
        ("stop_preset", _) => "STOPPRESET".into(),
        ("pan" | "tilt" | "roll" | "zoom", -1024..=1024) if gimbal || op != "roll" => {
            let axis = match op {
                "pan" => "P",
                "tilt" => "T",
                "roll" => "R",
                _ => "Z",
            };
            format!("{axis}{v}")
        }
        ("pan_pos", -1800..=1800) if gimbal => format!("aP{v}"),
        ("tilt_pos", -900..=900) if gimbal => format!("aT{v}"),
        ("roll_pos", -450..=450) if gimbal => format!("aR{v}"),
        ("zoom_pos", 0..=4096) => format!("aZ{v}"),
        ("center", _) => "RECENTER".into(),
        ("track", _) => "ACTIVETRACK".into(),
        ("stop", _) => "P0".into(),
        _ if gimbal => return Err(UNSUPPORTED),
        ("record", 1) => "REC_START".into(),
        ("record", 0) => "REC_STOP".into(),
        ("wb", 2500..=10000) => format!("aWB{v}"),
        ("focus", 0..=100) => format!("aF{:.2}", v as f64 / 100.0),
        ("iris", 10..=220) => format!("aI{:.1}", v as f64 / 10.0),
        ("gain", -12..=36) => format!("aISO{v}"),
        ("tint", -100..=100) => format!("aTINT{v}"),
        ("shutter", 1..=10000) => format!("aSHUT{v}"),
        ("nd", 0 | 4 | 16 | 64 | 256 | 1024) => format!("ND{v}"),
        ("red", 0..=255) => format!("aRGAIN{v}"),
        ("blue", 0..=255) => format!("aBGAIN{v}"),
        ("af", _) => "AUTOFOCUS".into(),
        ("auto_iris", _) => "AUTOIRIS".into(),
        ("auto_wb", _) => "AUTOWB".into(),
        ("auto_gain", _) => "AUTOGAIN".into(),
        ("auto_shutter", _) => "AUTOSHUTTER".into(),
        ("bars", _) => "COLORBARS".into(),
        ("peaking", _) => "FOCUSPEAKING".into(),
        ("zebra", _) => "ZEBRA".into(),
        ("menu", _) => "BTN_MENU".into(),
        ("ok", _) => "BTN_OK".into(),
        ("left" | "right" | "up" | "down", _) => format!("BTN_{}", op.to_ascii_uppercase()),
        _ => return Err(UNSUPPORTED),
    };
    Ok(cmd)
}

fn frame(line: &str, cam: u8, gimbal: bool) -> ReadResult<Option<String>> {
    let Some(body) = line
        .trim()
        .strip_prefix(&format!("{{CAM{cam};"))
        .and_then(|s| s.strip_suffix('}'))
    else {
        return Ok(None);
    };
    let prefix = if gimbal {
        "APCR_CON_LIST["
    } else {
        "CAM_CON_LIST["
    };
    let mut lists = body
        .split(';')
        .filter_map(|s| s.strip_prefix(prefix)?.strip_suffix(']'));
    let Some(list) = lists.next() else {
        return Ok(None);
    };
    if lists.next().is_some() || !list.split(',').any(|s| s.trim().parse::<u8>() == Ok(cam)) {
        return Err("CAM đích chưa có thiết bị kết nối trong Middle Control.");
    }
    let mut fields = Vec::new();
    for (key, label) in [
        ("aPAN", "Pan"),
        ("aTILT", "Tilt"),
        ("aROLL", "Roll"),
        ("aZOOM", "Zoom"),
        ("aWB", "WB"),
        ("aF", "Focus"),
        ("aI", "Iris"),
        ("aISO", "Gain"),
        ("aND", "ND"),
        ("aRGAIN", "Red"),
        ("aBGAIN", "Blue"),
        ("aSHUT", "Shutter"),
        ("aTINT", "Tint"),
        ("REC", "REC"),
        ("AF", "AF"),
        ("PRES_ACTIVE", "Preset"),
        ("aBAT", "Pin"),
    ] {
        let mut matches = body
            .split(';')
            .filter_map(|t| t.strip_prefix(key))
            .filter(|s| {
                !s.is_empty()
                    && s.len() <= 16
                    && s.bytes().all(|b| b.is_ascii_digit() || b"-./".contains(&b))
            });
        let Some(raw) = matches.next() else { continue };
        if matches.next().is_some() {
            return Err(INVALID);
        }
        if raw == "-" || raw == "--" {
            continue;
        }
        if matches!(key, "aPAN" | "aTILT" | "aROLL") {
            let n = raw.parse::<i16>().map_err(|_| INVALID)?;
            fields.push(format!("{label} {:.1}°", n as f64 / 10.0))
        } else {
            fields.push(format!("{label} {raw}"))
        }
    }
    if gimbal && !fields.iter().any(|s| s.starts_with("Pan ")) {
        return Err("APC-R chưa trả góc gimbal. Kiểm tra CAN và telemetry.");
    }
    if fields.is_empty() {
        return Err(INVALID);
    }
    Ok(Some(fields.join(" · ")))
}

async fn status(socket: &mut BufReader<TcpStream>, cam: u8, gimbal: bool) -> ReadResult<String> {
    tokio::time::timeout(Duration::from_secs(2), async {
        socket
            .get_mut()
            .write_all(format!("STATUS@C{cam}\n").as_bytes())
            .await
            .map_err(|_| DOWN)?;
        let mut line = Vec::new();
        loop {
            line.clear();
            let n = (&mut *socket)
                .take(8193)
                .read_until(b'\n', &mut line)
                .await
                .map_err(|_| DOWN)?;
            if n == 0 || n > 8192 {
                return Err(DOWN);
            }
            if let Some(data) = frame(
                std::str::from_utf8(&line).map_err(|_| INVALID)?,
                cam,
                gimbal,
            )? {
                return Ok(data);
            }
        }
    })
    .await
    .map_err(|_| DOWN)?
}

pub(super) async fn execute(
    port: u16,
    cam: u8,
    gimbal: bool,
    op: &str,
    v: i32,
    check: impl Fn() -> Result<(), String>,
) -> Result<String, String> {
    let cmd = command(gimbal, op, v)?;
    let connect = || async {
        let s = tokio::time::timeout(
            Duration::from_secs(2),
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)),
        )
        .await
        .map_err(|_| DOWN)?
        .map_err(|_| DOWN)?;
        Ok::<_, String>(BufReader::new(s))
    };
    let mut socket = connect().await?;
    if op == "stop" {
        check()?;
        socket
            .get_mut()
            .write_all(
                format!("P0@C{cam}\nT0@C{cam}\nR0@C{cam}\nZ0@C{cam}\nSTOPPRESET@C{cam}\n")
                    .as_bytes(),
            )
            .await
            .map_err(|_| UNCERTAIN)?;
        return Ok("Đã gửi Stop tới Middle Control.".into());
    }
    let before = status(&mut socket, cam, gimbal).await?;
    if op == "status" {
        return Ok(before);
    }
    check()?;
    socket
        .get_mut()
        .write_all(format!("{cmd}@C{cam}\n").as_bytes())
        .await
        .map_err(|_| UNCERTAIN)?;
    if matches!(op, "pan" | "tilt" | "roll" | "zoom") {
        // A bounded jog, with stop on the original connection even if the UI has gone away.
        tokio::time::sleep(Duration::from_millis(150)).await;
        socket
            .get_mut()
            .write_all(format!("{}0@C{cam}\n", &cmd[..1]).as_bytes())
            .await
            .map_err(|_| UNCERTAIN)?;
    }
    tokio::time::sleep(Duration::from_millis(180)).await;
    drop(socket);
    let after = status(&mut connect().await.map_err(|_| UNCERTAIN)?, cam, gimbal)
        .await
        .map_err(|_| UNCERTAIN)?;
    Ok(format!("Đã gửi {cmd} · Phản hồi {after}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_requires_target_connection_and_unambiguous_angles() {
        let line =
            "{CAM2;REC1;aPAN123;aTILT-23;aROLL0;aZOOM400;APCR_CON_LIST[2,3];CAM_CON_LIST[3];SEL0}";
        assert_eq!(
            frame(line, 2, true).unwrap().unwrap(),
            "Pan 12.3° · Tilt -2.3° · Roll 0.0° · Zoom 400 · REC 1"
        );
        assert!(frame(line, 2, false).is_err());
        assert_eq!(frame(line, 3, true), Ok(None));
        for bad in ["aPAN1;aPAN2", "aPAN-", "aPAN60000"] {
            assert!(frame(&line.replace("aPAN123", bad), 2, true).is_err());
        }
        assert!(command(true, "record", 1).is_err());
        assert!(command(false, "pan_pos", 1).is_err());
        assert!(command(true, "pan", 1025).is_err());
        assert_eq!(command(true, "tilt_pos", -50).unwrap(), "aT-50");
        assert_eq!(command(false, "focus", 7).unwrap(), "aF0.07");
    }

    #[test]
    fn jog_stops_on_original_cam_and_reads_new_status() {
        tauri::async_runtime::block_on(async {
            let server = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
                .await
                .unwrap();
            let port = server.local_addr().unwrap().port();
            let peer = tauri::async_runtime::spawn(async move {
                for n in [0, 123] {
                    let mut s = BufReader::new(server.accept().await.unwrap().0);
                    let mut line = String::new();
                    s.read_line(&mut line).await.unwrap();
                    assert_eq!(line, "STATUS@C3\n");
                    s.get_mut().write_all(format!("{{CAM1;aPAN5;APCR_CON_LIST[1]}}\n{{CAM3;aPAN{n};APCR_CON_LIST[3]}}\n").as_bytes()).await.unwrap();
                    if n == 0 {
                        for cmd in ["P-110@C3\n", "P0@C3\n"] {
                            line.clear();
                            s.read_line(&mut line).await.unwrap();
                            assert_eq!(line, cmd);
                        }
                    }
                }
            });
            let r = execute(port, 3, true, "pan", -110, || Ok(()))
                .await
                .unwrap();
            assert!(r.contains("12.3°"));
            peer.await.unwrap();
        })
    }
}
