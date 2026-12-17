// Continuous two-way ATEM link (Middle Control 4.2.0 AtemSync with zoom/focus feedback).
// ATEM → app: camera-control changes for one input are emitted as "atem-link" events after
// removing echoes of values this app just wrote. App → ATEM: values a camera accepted are
// written back so panels show the camera state.
use super::*;
use std::{
    collections::HashMap,
    process::Stdio,
    sync::{Arc, Mutex},
    time::Instant,
};
use tauri::{Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const DOWN: &str = "Không mở được liên kết ATEM. Kiểm tra Node.js, mạng và số input.";
const ECHO_MS: u128 = 1500;

// Values written to the switcher come back as CCdP updates. Drop those within a short window.
#[derive(Default)]
pub(super) struct Echo(Vec<(String, i32, Instant)>);
impl Echo {
    pub fn sent(&mut self, field: &str, value: i32, now: Instant) {
        self.0
            .retain(|(f, _, t)| f != field && now.duration_since(*t).as_millis() < ECHO_MS);
        self.0.push((field.to_owned(), value, now));
    }
    pub fn is_echo(&mut self, field: &str, value: i32, now: Instant) -> bool {
        self.0
            .retain(|(_, _, t)| now.duration_since(*t).as_millis() < ECHO_MS);
        let tolerance = if field == "wb" { 50 } else { 1 };
        if let Some(i) = self
            .0
            .iter()
            .position(|(f, v, _)| f == field && (v - value).abs() <= tolerance)
        {
            self.0.remove(i);
            return true;
        }
        false
    }
}

pub(super) fn valid(op: &str, value: i32, tint: i32) -> bool {
    match op {
        "wb" => (2500..=10000).contains(&value) && (-50..=50).contains(&tint),
        "focus" | "iris" | "zoom" => (0..=100).contains(&value) && tint == 0,
        _ => false,
    }
}

struct Link {
    cam: u8,
    device: u64,
    version: u64,
    stdin: Arc<tokio::sync::Mutex<tokio::process::ChildStdin>>,
    echo: Arc<Mutex<Echo>>,
    next: u64,
    reader: tauri::async_runtime::JoinHandle<()>,
}
static LINKS: Mutex<Option<HashMap<uuid::Uuid, Link>>> = Mutex::new(None);
fn with_links<T>(f: impl FnOnce(&mut HashMap<uuid::Uuid, Link>) -> T) -> T {
    f(LINKS.lock().unwrap().get_or_insert_with(HashMap::new))
}

#[derive(serde::Deserialize)]
pub struct LinkRequest {
    token: String,
    cam: u8,
    device: u64,
    version: u64,
    index: u32,
    local: Ipv4Addr,
    prefix: u8,
    ip: Ipv4Addr,
    input: u8,
}

fn bound(app: &tauri::AppHandle, cam: u8, device: u64, version: u64) -> Result<(), String> {
    let state = app.state::<crate::Shared>();
    let guard = state.lock().unwrap();
    let reg = &guard.lab.settings.registry;
    if reg.bindings.get(&cam) != Some(&device) {
        return Err("Liên kết CAM đã đổi.".into());
    }
    reg.camera_target(device, version).map(|_| ())
}

#[tauri::command]
pub async fn atem_link_start(
    app: tauri::AppHandle,
    request: LinkRequest,
) -> Result<serde_json::Value, String> {
    let token = uuid::Uuid::parse_str(&request.token).map_err(|_| INVALID)?;
    if !(1..=40).contains(&request.input) {
        return Err(control::UNSUPPORTED.into());
    }
    let LinkRequest {
        cam,
        device,
        version,
        ..
    } = request;
    bound(&app, cam, device, version)?;
    crate::identity::check_lan(request.index, request.local, request.prefix, request.ip)?;
    let probe = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|_| DOWN)?;
    probe.connect((request.ip, 9910)).map_err(|_| DOWN)?;
    if probe.local_addr().map_err(|_| DOWN)?.ip() != request.local {
        return Err("Windows đang định tuyến ATEM qua card khác.".into());
    }
    atem_link_stop(request.token.clone()).await;
    let dir = app.path().resource_dir().map_err(|_| DOWN)?.join("atem");
    let mut cmd = tokio::process::Command::new(crate::runtime::node());
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let mut child = cmd
        .arg(dir.join("atem-link.cjs"))
        .arg(request.ip.to_string())
        .arg(request.input.to_string())
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| {
            log::error!(
                "Không chạy được node cho ATEM Link ({}): {e}",
                dir.display()
            );
            DOWN
        })?;
    let stdin = child.stdin.take().ok_or(DOWN)?;
    let mut lines = BufReader::new(child.stdout.take().ok_or(DOWN)?).lines();
    let first = tokio::time::timeout(Duration::from_secs(9), lines.next_line())
        .await
        .map_err(|_| DOWN)?
        .map_err(|_| DOWN)?
        .ok_or(DOWN)?;
    let ready: serde_json::Value = serde_json::from_str(&first).map_err(|_| DOWN)?;
    if ready["type"] != "ready" || ready["input"] != request.input {
        return Err(DOWN.into());
    }
    bound(&app, cam, device, version)?;
    let echo = Arc::new(Mutex::new(Echo::default()));
    let filter = echo.clone();
    let events = app.clone();
    let reader = tauri::async_runtime::spawn(async move {
        let _child = child;
        let id = token.to_string();
        while let Ok(Some(line)) = lines.next_line().await {
            let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&line) else {
                break;
            };
            if bound(&events, cam, device, version).is_err() {
                break;
            }
            if v["type"] == "change" {
                let field = v["field"].as_str().unwrap_or_default().to_owned();
                let value = v["value"].as_i64().unwrap_or(-1) as i32;
                if !valid(&field, value, v["tint"].as_i64().unwrap_or(0) as i32) {
                    continue;
                }
                if filter
                    .lock()
                    .unwrap()
                    .is_echo(&field, value, Instant::now())
                {
                    continue;
                }
            }
            v["token"] = id.clone().into();
            let _ = events.emit("atem-link", v);
        }
        with_links(|links| links.remove(&token));
        let _ = events.emit("atem-link", serde_json::json!({"token":id,"type":"lost"}));
    });
    with_links(|links| {
        links.insert(
            token,
            Link {
                cam,
                device,
                version,
                stdin: Arc::new(tokio::sync::Mutex::new(stdin)),
                echo,
                next: 0,
                reader,
            },
        )
    });
    Ok(ready)
}

// Writes one value to the switcher. The ATEM acknowledges receipt; the camera result is not
// known from this reply.
#[tauri::command]
pub async fn atem_link_send(
    app: tauri::AppHandle,
    token: String,
    op: String,
    value: i32,
    tint: i32,
) -> Result<String, String> {
    let token = uuid::Uuid::parse_str(&token).map_err(|_| INVALID)?;
    if !valid(&op, value, tint) {
        return Err(control::UNSUPPORTED.into());
    }
    let (stdin, id, binding) = with_links(|links| {
        let link = links.get_mut(&token).ok_or("Liên kết ATEM đã đóng.")?;
        link.next += 1;
        link.echo.lock().unwrap().sent(&op, value, Instant::now());
        Ok::<_, String>((
            link.stdin.clone(),
            link.next,
            (link.cam, link.device, link.version),
        ))
    })?;
    bound(&app, binding.0, binding.1, binding.2)?;
    let line = serde_json::json!({"id":id,"op":op,"value":value,"tint":tint});
    stdin
        .lock()
        .await
        .write_all(format!("{line}\n").as_bytes())
        .await
        .map_err(|_| control::UNCERTAIN)?;
    Ok(format!("Đã gửi {op} {value} tới ATEM."))
}

#[tauri::command]
pub async fn atem_link_stop(token: String) {
    let Ok(token) = uuid::Uuid::parse_str(&token) else {
        return;
    };
    if let Some(link) = with_links(|links| links.remove(&token)) {
        link.reader.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn echo_is_dropped_once_within_the_window() {
        let t = Instant::now();
        let mut e = Echo::default();
        e.sent("iris", 40, t);
        e.sent("wb", 5600, t);
        assert!(!e.is_echo("iris", 45, t));
        assert!(e.is_echo("iris", 41, t));
        assert!(!e.is_echo("iris", 41, t));
        assert!(e.is_echo("wb", 5550, t));
        e.sent("zoom", 10, t);
        assert!(!e.is_echo("zoom", 10, t + Duration::from_millis(1600)));
        e.sent("focus", 20, t);
        e.sent("focus", 30, t);
        assert!(!e.is_echo("focus", 20, t));
        assert!(e.is_echo("focus", 30, t));
    }
    #[test]
    fn link_ranges() {
        assert!(valid("wb", 5600, -10));
        assert!(!valid("wb", 2400, 0));
        assert!(!valid("iris", 50, 3));
        assert!(valid("zoom", 100, 0));
        assert!(!valid("gain", 0, 0));
    }
}
