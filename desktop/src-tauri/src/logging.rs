//! Ghi log ra file để chẩn đoán lỗi trên máy khách.
//!
//! - Log xoay vòng tại `%LOCALAPPDATA%\studio.recmedia.middlecontrol\logs\middle-control.log`
//!   (5 MB × 5 file). Mức mặc định `info` ở bản release, `debug` ở bản dev; đổi bằng
//!   biến môi trường `MIDDLE_LOG` (`error|warn|info|debug|trace|off`).
//! - Panic ghi thêm `crash-<thời điểm>.txt` cùng thư mục, kèm vị trí và backtrace.
//! - Mọi dòng log đi qua [`redact`] để che mật khẩu, token, header Authorization và
//!   thông tin đăng nhập trong URL.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use log::LevelFilter;
use regex::Regex;
use tauri::{Manager, Runtime};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

pub const VERSION: &str = env!("MIDDLE_VERSION");
pub const BUILD: &str = env!("MIDDLE_BUILD");
const IDENTIFIER: &str = "studio.recmedia.middlecontrol";
const MAX_FILE_SIZE: u128 = 5 * 1024 * 1024;
const KEEP_FILES: usize = 5;
const KEEP_CRASHES: usize = 10;

fn level() -> LevelFilter {
    let default = if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    parse_level(std::env::var("MIDDLE_LOG").ok().as_deref()).unwrap_or(default)
}

fn parse_level(value: Option<&str>) -> Option<LevelFilter> {
    value?.trim().parse().ok()
}

pub fn plugin<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    let mut targets = vec![Target::new(TargetKind::LogDir {
        file_name: Some("middle-control".into()),
    })];
    if cfg!(debug_assertions) {
        targets.push(Target::new(TargetKind::Stdout));
    }
    let clock = TimezoneStrategy::UseLocal;
    let stamp = time::macros::format_description!(
        "[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]"
    );
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .targets(targets)
        .level(level())
        .level_for("tao", LevelFilter::Warn)
        .level_for("wry", LevelFilter::Warn)
        .level_for("reqwest", LevelFilter::Warn)
        .level_for("hyper", LevelFilter::Warn)
        .level_for("hyper_util", LevelFilter::Warn)
        .max_file_size(MAX_FILE_SIZE)
        .rotation_strategy(RotationStrategy::KeepSome(KEEP_FILES))
        .timezone_strategy(clock.clone())
        .format(move |out, message, record| {
            let thread = std::thread::current();
            out.finish(format_args!(
                "[{}][{}][{}][{}] {}",
                clock.get_now().format(&stamp).unwrap_or_default(),
                record.level(),
                record.target(),
                thread.name().unwrap_or("-"),
                redact(&message.to_string())
            ))
        })
        .build()
}

/// Ghi log từ giao diện (window.onerror, ErrorBoundary, invoke thất bại).
/// Target `webview:<cửa sổ>` để biết lỗi xảy ra ở main, monitor hay output.
#[tauri::command]
pub fn frontend_log<R: Runtime>(window: tauri::WebviewWindow<R>, level: String, message: String) {
    const MAX_CHARS: usize = 8000;
    let level = match level.as_str() {
        "error" => log::Level::Error,
        "warn" => log::Level::Warn,
        "debug" => log::Level::Debug,
        _ => log::Level::Info,
    };
    let message = match message.char_indices().nth(MAX_CHARS) {
        Some((cut, _)) => format!("{}… (cắt bớt)", &message[..cut]),
        None => message,
    };
    let target = format!("webview:{}", window.label());
    log::log!(target: target.as_str(), level, "{message}");
}

/// Thư mục log khi chưa có `AppHandle` (tiến trình `--sony-probe`). Trùng với
/// `app_log_dir()` của Tauri trên Windows.
pub fn fallback_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join(IDENTIFIER).join("logs"))
}

pub fn app_dir<R: Runtime>(app: &tauri::AppHandle<R>) -> Option<PathBuf> {
    app.path().app_log_dir().ok().or_else(fallback_dir)
}

static SECRETS: LazyLock<[(Regex, &'static str); 3]> = LazyLock::new(|| {
    [
        // password=..., "password":"...", token: ..., api_key=...
        (
            Regex::new(
                r#"(?i)(\b(?:password|passwd|pwd|pass|secret|token|api_?key)"?\s*[:=]\s*)("[^"]*"|[^\s&,;}"]+)"#,
            )
            .unwrap(),
            "$1***",
        ),
        // Authorization: Basic xxx / Digest username=..., ...
        (
            Regex::new(r"(?i)(\bauthorization\s*[:=]\s*)(.*)").unwrap(),
            "$1***",
        ),
        // rtsp://user:pass@host
        (
            Regex::new(r"(?i)\b([a-z][a-z0-9+.-]*://)[^/\s:@]+:[^/\s@]+@").unwrap(),
            "$1***@",
        ),
    ]
});

/// Che thông tin nhạy cảm trước khi ghi log hoặc file crash.
pub fn redact(text: &str) -> String {
    let mut out = std::borrow::Cow::Borrowed(text);
    for (pattern, with) in SECRETS.iter() {
        if let std::borrow::Cow::Owned(s) = pattern.replace_all(&out, *with) {
            out = std::borrow::Cow::Owned(s);
        }
    }
    out.into_owned()
}

pub(crate) fn now_stamp(pattern: &[time::format_description::BorrowedFormatItem<'_>]) -> String {
    TimezoneStrategy::UseLocal
        .get_now()
        .format(pattern)
        .unwrap_or_else(|_| "unknown".into())
}

/// Ghi panic vào log và `crash-*.txt`, sau đó chạy hook mặc định.
pub fn install_panic_hook(dir: Option<PathBuf>) {
    if let Some(dir) = &dir {
        prune_crashes(dir, KEEP_CRASHES);
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let thread = thread.name().unwrap_or("<không tên>");
        let message = redact(info.payload_as_str().unwrap_or("<không có nội dung>"));
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "<không rõ>".into());
        log::error!("PANIC trên thread {thread} tại {location}: {message}");
        log::logger().flush();
        if let Some(dir) = &dir {
            let when = now_stamp(time::macros::format_description!(
                "[year]-[month]-[day] [hour]:[minute]:[second]"
            ));
            let file = now_stamp(time::macros::format_description!(
                "crash-[year][month][day]-[hour][minute][second]-[subsecond digits:3].txt"
            ));
            let report = format!(
                "Middle Control {VERSION} (build {BUILD})\n\
                 Thời điểm: {when}\n\
                 Tiến trình: {:?}\n\
                 Thread: {thread}\n\
                 Vị trí: {location}\n\
                 Lỗi: {message}\n\n\
                 Backtrace:\n{}\n\n{}",
                std::env::args().collect::<Vec<_>>(),
                std::backtrace::Backtrace::force_capture(),
                crate::crash::addresses()
            );
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(dir.join(file), report);
        }
        previous(info);
    }));
}

fn prune_crashes(dir: &Path, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut crashes: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("crash-") && n.ends_with(".txt"))
        })
        .collect();
    // Tên file chứa thời điểm nên sắp theo tên là sắp theo thời gian.
    crashes.sort();
    let excess = crashes.len().saturating_sub(keep);
    for old in &crashes[..excess] {
        let _ = std::fs::remove_file(old);
    }
}

/// Thông tin hệ thống: phiên bản, hệ điều hành, WebView2, đường dẫn, card mạng.
/// Dùng cho dòng đầu mỗi phiên log và `system.txt` trong gói chẩn đoán.
pub fn system_report<R: Runtime>(
    app: &tauri::AppHandle<R>,
    config: &Path,
) -> Vec<(log::Level, String)> {
    use log::Level::{Info, Warn};
    let mut lines = vec![
        (Info, format!("Middle Control {VERSION} (build {BUILD})")),
        (Info, format!("Hệ điều hành: {}", os_version())),
        (
            Info,
            format!(
                "WebView2: {}",
                tauri::webview_version().unwrap_or_else(|e| format!("không đọc được ({e})"))
            ),
        ),
        (
            Info,
            format!("Exe: {:?}", std::env::current_exe().unwrap_or_default()),
        ),
        (Info, format!("Cấu hình: {}", config.display())),
    ];
    if let Some(dir) = app_dir(app) {
        lines.push((Info, format!("Log: {}", dir.display())));
    }
    match crate::interfaces::camera_interfaces() {
        Ok(list) if list.is_empty() => {
            lines.push((Warn, "Không có card mạng IPv4 dùng được".into()))
        }
        Ok(list) => lines.extend(list.into_iter().map(|nic| {
            (
                Info,
                format!(
                    "Card mạng #{} {} {}/{}",
                    nic.index, nic.name, nic.ip, nic.prefix
                ),
            )
        })),
        Err(e) => lines.push((Warn, format!("Không liệt kê được card mạng: {e}"))),
    }
    lines
}

/// Dòng đầu mỗi phiên log.
pub fn startup<R: Runtime>(app: &tauri::AppHandle<R>, config: &Path) {
    log::info!("===== Middle Control khởi động =====");
    for (level, line) in system_report(app, config) {
        log::log!(level, "{line}");
    }
}

#[cfg(windows)]
fn os_version() -> String {
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    };
    const KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }
    let read = |name: &str| -> Option<String> {
        let mut buf = [0u16; 256];
        let mut size = std::mem::size_of_val(&buf) as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                wide(KEY).as_ptr(),
                wide(name).as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (status == 0).then(|| {
            let len = (size as usize / 2).saturating_sub(1);
            String::from_utf16_lossy(&buf[..len])
        })
    };
    let ubr = {
        let mut value = 0u32;
        let mut size = 4u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                wide(KEY).as_ptr(),
                wide("UBR").as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&mut value as *mut u32).cast(),
                &mut size,
            )
        };
        (status == 0).then_some(value)
    };
    let build = read("CurrentBuild").unwrap_or_default();
    let mut product = read("ProductName").unwrap_or_else(|| "Windows".into());
    // Windows 11 vẫn ghi "Windows 10" trong ProductName.
    if build.parse::<u32>().is_ok_and(|b| b >= 22000) {
        product = product.replacen("Windows 10", "Windows 11", 1);
    }
    let display = read("DisplayVersion").unwrap_or_default();
    let ubr = ubr.map(|u| format!(".{u}")).unwrap_or_default();
    format!("{product} {display} (build {build}{ubr})")
}

#[cfg(not(windows))]
fn os_version() -> String {
    std::env::consts::OS.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_passwords_tokens_and_auth() {
        let cases = [
            (
                r#"{"user":"admin","password":"hunter2"}"#,
                r#"{"user":"admin","password":***}"#,
            ),
            (
                "login?user=admin&password=hunter2&x=1",
                "login?user=admin&password=***&x=1",
            ),
            ("pwd: abc123, next", "pwd: ***, next"),
            ("token=eyJhbGciOi", "token=***"),
            ("api_key=K-42;", "api_key=***;"),
            (
                "Authorization: Basic YWRtaW46aHVudGVyMg==",
                "Authorization: ***",
            ),
            (
                r#"Authorization: Digest username="admin", response="ab""#,
                "Authorization: ***",
            ),
            (
                "rtsp://admin:hunter2@192.168.0.10:554/stream",
                "rtsp://***@192.168.0.10:554/stream",
            ),
            ("http://u:p@cam/cgi", "http://***@cam/cgi"),
        ];
        for (input, expected) in cases {
            assert_eq!(redact(input), expected, "input: {input}");
        }
    }

    #[test]
    fn keeps_ordinary_text() {
        for text in [
            "CAM1 thiết bị 3 route=sdk op=step_pan value=5 → OK",
            r#"{"saved_password":true}"#,
            "rtsp://192.168.0.10:554/stream",
            "passed the test, bypass mode",
        ] {
            assert_eq!(redact(text), text);
        }
    }

    #[test]
    fn parses_level_from_env_value() {
        assert_eq!(parse_level(Some("debug")), Some(LevelFilter::Debug));
        assert_eq!(parse_level(Some(" WARN ")), Some(LevelFilter::Warn));
        assert_eq!(parse_level(Some("off")), Some(LevelFilter::Off));
        assert_eq!(parse_level(Some("loud")), None);
        assert_eq!(parse_level(None), None);
    }

    #[test]
    fn prunes_oldest_crash_files() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..5 {
            std::fs::write(
                dir.path().join(format!("crash-2026121{i}-000000-000.txt")),
                "x",
            )
            .unwrap();
        }
        std::fs::write(dir.path().join("middle-control.log"), "keep").unwrap();
        prune_crashes(dir.path(), 2);
        let mut left: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "crash-20261213-000000-000.txt",
                "crash-20261214-000000-000.txt",
                "middle-control.log"
            ]
        );
    }
}
