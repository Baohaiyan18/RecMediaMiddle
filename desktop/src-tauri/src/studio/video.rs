use super::Studio;
use std::{
    io::{BufRead, BufReader},
    net::Ipv4Addr,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub fn input(source: &str) -> Result<Vec<String>, String> {
    let url = tauri::Url::parse(source).map_err(|_| "URL không hợp lệ")?;
    if source.len() > 2048
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || source.chars().any(char::is_whitespace)
    {
        return Err("Dùng URL không kèm tài khoản hoặc khoảng trắng".into());
    }
    let protocol = url.scheme();
    match protocol {
        "http" | "https" => return Ok(vec![]),
        "rtsp" => {
            return Ok(vec![
                "-rtsp_transport".into(),
                "tcp".into(),
                "-i".into(),
                url.to_string(),
            ])
        }
        "srt" | "udp" | "rtp" => (),
        _ => return Err("Dùng HTTP(S), RTSP, SRT, RTP hoặc UDP".into()),
    }
    let host = url
        .host_str()
        .unwrap()
        .parse::<Ipv4Addr>()
        .map_err(|_| "Cần IPv4 của trạm")?;
    let port = url.port().unwrap_or_default();
    if port == 0
        || (protocol == "rtp" && port == 65535)
        || url.query().is_some()
        || !url.path().is_empty()
    {
        return Err("Chỉ nhập IPv4 và cổng nhận hợp lệ".into());
    }
    let format = if protocol == "rtp" { "rtp" } else { "mpegts" };
    let options = if protocol == "srt" {
        "mode=listener".into()
    } else {
        format!("localaddr={host}")
    };
    Ok(vec![
        "-f".into(),
        format.into(),
        "-i".into(),
        format!("{protocol}://{host}:{port}?{options}"),
    ])
}

#[derive(Default)]
struct Frame {
    sequence: u32,
    bytes: Vec<u8>,
    error: Option<String>,
    received: Option<Instant>,
}

#[derive(Clone)]
pub struct Receiver {
    latest: Arc<Mutex<Frame>>,
    pub last_view: Instant,
}

// Keep one frame per camera, even when different profiles or windows are watching.
impl Receiver {
    fn start(args: Vec<String>) -> Self {
        let latest = Arc::new(Mutex::new(Frame::default()));
        let target = Arc::downgrade(&latest);
        std::thread::spawn(move || {
            while target.strong_count() > 0 {
                let mut cmd = Command::new(
                    std::env::var_os("MIDDLE_FFMPEG").unwrap_or_else(|| "ffmpeg".into()),
                );
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x08000000);
                }
                let result = cmd
                    .args(["-nostdin","-loglevel","error","-analyzeduration","300000","-probesize","65536"])
                    .args(&args)
                    .args(["-an","-vf",
                        "scale=640:360:force_original_aspect_ratio=decrease,pad=640:360:(ow-iw)/2:(oh-ih)/2",
                        "-c:v","mjpeg","-q:v","4","-f","mpjpeg","pipe:1"])
                    .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
                let mut child = match result {
                    Ok(child) => child,
                    Err(e) => {
                        log::error!("Không mở được FFmpeg để giải mã video: {e}");
                        if let Some(frame) = target.upgrade() {
                            frame.lock().unwrap().error = Some(format!(
                                "Không mở được FFmpeg. Kiểm tra MIDDLE_FFMPEG hoặc PATH ({e})"
                            ));
                        }
                        return;
                    }
                };
                #[cfg(windows)]
                let _job = match decoder_job(&child) {
                    Ok(job) => job,
                    Err(error) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        if let Some(frame) = target.upgrade() {
                            frame.lock().unwrap().error =
                                Some(format!("Không quản lý được FFmpeg ({error})"));
                        }
                        return;
                    }
                };
                let mut stream = BufReader::new(child.stdout.take().unwrap());
                let (tx, rx) = std::sync::mpsc::sync_channel(1);
                std::thread::spawn(move || {
                    while let Some(bytes) = read_frame(&mut stream) {
                        if tx.send(bytes).is_err() {
                            break;
                        }
                    }
                });
                let mut last = Instant::now();
                while target.strong_count() > 0 && last.elapsed() < Duration::from_secs(4) {
                    match rx.recv_timeout(Duration::from_millis(100)) {
                        Ok(bytes) => {
                            let Some(frame) = target.upgrade() else { break };
                            let mut frame = frame.lock().unwrap();
                            frame.sequence = frame.sequence.wrapping_add(1);
                            frame.bytes = bytes;
                            last = Instant::now();
                            frame.received = Some(last);
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(_) => break,
                    }
                }
                let _ = child.kill();
                let _ = child.wait();
                std::thread::sleep(Duration::from_millis(500));
            }
        });
        Self {
            latest,
            last_view: Instant::now(),
        }
    }
}

// A listener can block without writing to stdout. End it even on abrupt app exit.
#[cfg(windows)]
pub(super) fn decoder_job(
    child: &std::process::Child,
) -> std::io::Result<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::*;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // The unnamed job is owned solely by this handle. The child and limits outlive both calls.
    unsafe {
        let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if handle.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = OwnedHandle::from_raw_handle(handle);
        if SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }
}

fn read_frame(stream: &mut impl BufRead) -> Option<Vec<u8>> {
    let mut length = None;
    for line in stream.by_ref().lines() {
        let line = line.ok()?;
        if let Some(value) = line.strip_prefix("Content-length: ") {
            length = Some(value.parse::<usize>().ok()?);
        }
        if line.is_empty() && length.is_some() {
            break;
        }
    }
    let mut bytes = vec![0; length.filter(|n| (1..=8 * 1024 * 1024).contains(n))? + 4];
    stream.read_exact(&mut bytes[4..]).ok()?;
    Some(bytes)
}

#[tauri::command]
pub async fn video_frame(
    state: tauri::State<'_, Mutex<Studio>>,
    id: u8,
    session: u64,
    source: String,
    after: u32,
) -> Result<tauri::ipc::Response, String> {
    let mut studio = state.lock().unwrap();
    let camera = studio.camera(id, session)?;
    if !camera.video || camera.feed.as_ref().map(|f| &f.0) != Some(&source) {
        return Err("Nguồn đã thay đổi".into());
    }
    if camera.receiver.is_none() {
        let args = input(&source)?;
        if args.is_empty() {
            return Err("Nguồn HTTP".into());
        }
        camera.receiver = Some(Receiver::start(args));
    }
    let receiver = camera.receiver.as_mut().unwrap();
    receiver.last_view = Instant::now();
    let mut frame = receiver.latest.lock().unwrap();
    if let Some(error) = &frame.error {
        return Err(error.clone());
    }
    if frame.sequence == after
        || frame
            .received
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(2))
    {
        return Ok(tauri::ipc::Response::new(Vec::<u8>::new()));
    }
    let sequence = frame.sequence.to_le_bytes();
    frame.bytes[..4].copy_from_slice(&sequence);
    Ok(tauri::ipc::Response::new(frame.bytes.clone()))
}

#[test]
fn restrict_sources() {
    for url in [
        "file:///test",
        "rtsp://user:pass@localhost/live",
        "srt://127.0.0.1:6001?mode=caller",
        "udp://localhost:5000",
        "rtp://127.0.0.1",
        "rtp://127.0.0.1:65535",
        "udp://127.0.0.1:0",
        "http://a:b@localhost",
    ] {
        assert!(input(url).is_err(), "{url}");
    }
}
