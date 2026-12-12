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

#[tauri::command]
pub fn rtsp_output(state: State<Shared>, output: State<Output>, on: bool) -> Result<(), String> {
    if !state.lock().unwrap().pro {
        return Err("Pro đang tắt".into());
    }
    let mut slot = output.lock().unwrap();
    *slot = None;
    if !on {
        return Ok(());
    }
    let mut cmd =
        Command::new(std::env::var_os("MIDDLE_FFMPEG").unwrap_or_else(|| "ffmpeg".into()));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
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
            "rtsp://127.0.0.1:8554/live",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("Không mở được FFmpeg. Kiểm tra MIDDLE_FFMPEG hoặc PATH ({e})"))?;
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
    let ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("Cần frame JPEG".into());
    };
    let mut slot = output.lock().unwrap();
    let publisher = slot.as_mut().ok_or("Đã dừng RTSP")?;
    match publisher.frames.try_send(bytes.clone()) {
        Ok(()) => publisher.last_sent = Instant::now(),
        Err(mpsc::TrySendError::Full(_))
            if publisher.last_sent.elapsed() < Duration::from_secs(2) =>
        {
            ()
        }
        Err(_) => {
            *slot = None;
            return Err("RTSP bị nghẽn hoặc mất kết nối. Kiểm tra MediaMTX và FFmpeg".into());
        }
    }
    Ok(())
}
