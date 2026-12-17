use crate::Shared;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use tauri::{ipc, State};

pub struct Publisher {
    child: Child,
    frames: mpsc::SyncSender<Vec<u8>>,
    last_sent: Instant,
    #[cfg(windows)]
    _job: std::os::windows::io::OwnedHandle,
}

impl Drop for Publisher {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub type Output = Mutex<Option<Publisher>>;

pub struct Sdi(pub Output);

fn ffmpeg() -> Command {
    let mut cmd =
        Command::new(std::env::var_os("MIDDLE_FFMPEG").unwrap_or_else(|| "ffmpeg".into()));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

fn relay(address: &str) -> Result<String, String> {
    let addr = address
        .parse::<std::net::SocketAddrV4>()
        .map_err(|_| "Cần IPv4:cổng của MediaMTX")?;
    let ip = addr.ip();
    if addr.port() == 0 || !(ip.is_private() || ip.is_loopback() || ip.is_link_local()) {
        return Err("Chỉ hỗ trợ relay nội bộ và cổng 1–65535".into());
    }
    Ok(format!("rtsp://{addr}/live"))
}

#[tauri::command]
pub fn rtsp_output(
    state: State<Shared>,
    output: State<Output>,
    on: bool,
    address: Option<String>,
) -> Result<(), String> {
    if !state.lock().unwrap().pro {
        return Err("Pro đang tắt".into());
    }
    if !on {
        *output.lock().unwrap() = None;
        return Ok(());
    }
    let uri = relay(address.as_deref().unwrap_or("127.0.0.1:8554"))?;
    start(
        &output,
        &[
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-tune",
            "zerolatency",
            "-pix_fmt",
            "yuv420p",
            "-g",
            "25",
            "-f",
            "rtsp",
            "-rtsp_transport",
            "tcp",
            &uri,
        ],
    )
}

fn check_device(name: &str) -> Result<(), String> {
    if name.trim().is_empty()
        || name.starts_with('-')
        || name.len() > 160
        || name.contains([':', '/', '\\'])
        || name.chars().any(char::is_control)
    {
        return Err("Tên thiết bị SDI không hợp lệ".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn sdi_probe(state: State<'_, Shared>, device: String) -> Result<String, String> {
    if !state.lock().unwrap().pro {
        return Err("Pro đang tắt".into());
    }
    let mut cmd = ffmpeg();
    cmd.args(["-nostdin", "-hide_banner"]);
    if device.is_empty() {
        cmd.args(["-sinks", "decklink"]);
    } else {
        check_device(&device)?;
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            "color=size=640x360:rate=25:duration=0.04",
            "-pix_fmt",
            "uyvy422",
            "-f",
            "decklink",
            "-list_formats",
            "1",
            &device,
        ]);
    }
    let result = cmd.output().map_err(|e| {
        log::error!("Không mở được FFmpeg cho SDI probe: {e}");
        format!("Không mở được FFmpeg ({e})")
    })?;
    let report = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    if report.trim().is_empty() {
        return Err("Không tìm thấy đầu ra DeckLink".into());
    }
    Ok(report)
}

#[tauri::command]
pub fn sdi_output(
    state: State<Shared>,
    output: State<Sdi>,
    on: bool,
    device: String,
    mode: String,
) -> Result<(), String> {
    if !state.lock().unwrap().pro {
        return Err("Pro đang tắt".into());
    }
    if !on {
        *output.0.lock().unwrap() = None;
        return Ok(());
    }
    check_device(&device)?;
    let (size, fps) = match mode.as_str() {
        "1080p25" => ("1920x1080", "25"),
        "1080p50" => ("1920x1080", "50"),
        "720p50" => ("1280x720", "50"),
        _ => return Err("Mode SDI không hỗ trợ".into()),
    };
    start(
        &output.0,
        &[
            "-pix_fmt", "uyvy422", "-s", size, "-r", fps, "-f", "decklink", &device,
        ],
    )
}

fn start(output: &Output, args: &[&str]) -> Result<(), String> {
    let mut slot = output.lock().unwrap();
    *slot = None;
    let mut cmd = ffmpeg();
    let mut child = cmd
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-f",
            "mjpeg",
            "-framerate",
            "25",
            "-probesize",
            "32",
            "-analyzeduration",
            "0",
            "-i",
            "pipe:0",
            "-an",
        ])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| {
            log::error!("Không mở được FFmpeg cho đầu ra: {e}");
            format!("Không mở được FFmpeg. Kiểm tra MIDDLE_FFMPEG hoặc PATH ({e})")
        })?;
    #[cfg(windows)]
    let job = super::video::decoder_job(&child).map_err(|e| {
        let _ = child.kill();
        let _ = child.wait();
        e.to_string()
    })?;
    let mut pipe = child.stdin.take().unwrap();
    let (frames, rx) = mpsc::sync_channel::<Vec<u8>>(1);
    // Never block studio commands on a slow relay. EOF also stops publishing on WebView reload.
    std::thread::spawn(move || {
        while let Ok(frame) = rx.recv_timeout(Duration::from_secs(4)) {
            if pipe.write_all(&frame).is_err() {
                break;
            }
        }
    });
    *slot = Some(Publisher {
        child,
        frames,
        last_sent: Instant::now(),
        #[cfg(windows)]
        _job: job,
    });
    Ok(())
}

#[tauri::command]
pub fn rtsp_frame(output: State<Output>, request: ipc::Request<'_>) -> Result<(), String> {
    send(&output, request, "RTSP")
}

#[tauri::command]
pub fn sdi_frame(output: State<Sdi>, request: ipc::Request<'_>) -> Result<(), String> {
    send(&output.0, request, "SDI")
}

fn send(output: &Output, request: ipc::Request<'_>, route: &str) -> Result<(), String> {
    let ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("Cần frame JPEG".into());
    };
    let mut slot = output.lock().unwrap();
    let publisher = slot.as_mut().ok_or_else(|| format!("Đã dừng {route}"))?;
    match publisher.frames.try_send(bytes.clone()) {
        Ok(()) => publisher.last_sent = Instant::now(),
        Err(mpsc::TrySendError::Full(_))
            if publisher.last_sent.elapsed() < Duration::from_secs(2) =>
        {
            ()
        }
        Err(_) => {
            *slot = None;
            if route == "SDI" {
                return Err(
                    "SDI mất kết nối hoặc không hỗ trợ mode. Kiểm tra FFmpeg DeckLink và driver"
                        .into(),
                );
            }
            return Err("RTSP bị nghẽn hoặc mất kết nối. Kiểm tra MediaMTX và FFmpeg".into());
        }
    }
    Ok(())
}

#[test]
fn output_addresses() {
    assert_eq!(
        relay("192.168.1.2:8554").unwrap(),
        "rtsp://192.168.1.2:8554/live"
    );
    for bad in [
        "0.0.0.0:8554",
        "127.0.0.1:0",
        "192.168.1.2:8554/file",
        "user@host:80",
        "8.8.8.8:80",
    ] {
        assert!(relay(bad).is_err())
    }
    assert!(check_device("UltraStudio Monitor 3G").is_ok());
    assert!(check_device("-version").is_err());
}
