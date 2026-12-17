//! Mục Hỗ trợ: mở thư mục log và xuất gói chẩn đoán `.zip` để khách gửi về.
//!
//! Gói gồm `system.txt` (phiên bản, Windows, WebView2, card mạng, biến môi trường,
//! node/ffmpeg), toàn bộ file log, các file crash và cấu hình đã che thông tin nhạy cảm.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use tauri::{AppHandle, Manager, State};

use crate::logging::{self, redact};

const PREFIX: &str = "MiddleControl-chan-doan-";
const ENV_VARS: [&str; 5] = [
    "MIDDLE_LOG",
    "MIDDLE_EXPORT_DIR",
    "MIDDLE_FFMPEG",
    "MIDDLE_CONTROL_PRO",
    "MIDDLE_CONTROL_SIM_DIR",
];

#[derive(serde::Serialize)]
pub struct Info {
    version: &'static str,
    build: &'static str,
    log_dir: String,
}

fn log_dir(app: &AppHandle) -> Result<PathBuf, String> {
    logging::app_dir(app).ok_or_else(|| "Không xác định được thư mục log.".into())
}

#[tauri::command]
pub fn support_info(app: AppHandle) -> Result<Info, String> {
    Ok(Info {
        version: logging::VERSION,
        build: logging::BUILD,
        log_dir: log_dir(&app)?.display().to_string(),
    })
}

fn explorer(arg: &std::ffi::OsStr, select: bool) -> Result<(), String> {
    let mut cmd = Command::new("explorer");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if select {
            // explorer chỉ hiểu dạng /select,"đường dẫn" (đường dẫn có thể chứa dấu cách).
            let mut raw = std::ffi::OsString::from("/select,\"");
            raw.push(arg);
            raw.push("\"");
            cmd.raw_arg(raw);
        } else {
            cmd.arg(arg);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = select;
        cmd.arg(arg);
    }
    cmd.spawn().map(|_| ()).map_err(|e| {
        log::error!("Không mở được Explorer: {e}");
        format!("Không mở được Explorer ({e}).")
    })
}

#[tauri::command]
pub fn open_log_folder(app: AppHandle) -> Result<(), String> {
    let dir = log_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    explorer(dir.as_os_str(), false)
}

fn is_export(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(".zip"))
}

/// Chỉ mở vị trí của gói chẩn đoán do ứng dụng tạo, không mở đường dẫn tùy ý.
#[tauri::command]
pub fn reveal_export(path: String) -> Result<(), String> {
    let path = PathBuf::from(path);
    if !is_export(&path) || !path.is_file() {
        return Err("Không tìm thấy gói chẩn đoán.".into());
    }
    explorer(path.as_os_str(), true)
}

fn tool_version(label: &str, exe: std::ffi::OsString, arg: &str) -> String {
    let mut cmd = Command::new(&exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    match cmd.arg(arg).output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let first = text.lines().next().unwrap_or("").trim();
            format!("{label} ({}): {first}", exe.to_string_lossy())
        }
        Err(e) => format!("{label} ({}): KHÔNG CHẠY ĐƯỢC ({e})", exe.to_string_lossy()),
    }
}

fn system_text(app: &AppHandle, config: &Path) -> String {
    let mut lines: Vec<String> = logging::system_report(app, config)
        .into_iter()
        .map(|(_, line)| line)
        .collect();
    lines.push(format!(
        "Xuất lúc: {}",
        logging::now_stamp(time::macros::format_description!(
            "[year]-[month]-[day] [hour]:[minute]:[second] [offset_hour sign:mandatory]:[offset_minute]"
        ))
    ));
    for name in ENV_VARS {
        let value = std::env::var(name).unwrap_or_else(|_| "(không đặt)".into());
        lines.push(format!("{name}={value}"));
    }
    lines.push(tool_version("node", "node".into(), "--version"));
    lines.push(tool_version(
        "ffmpeg",
        std::env::var_os("MIDDLE_FFMPEG").unwrap_or_else(|| "ffmpeg".into()),
        "-version",
    ));
    lines.join("\r\n") + "\r\n"
}

/// Ghi gói zip vào `out`. Trả về danh sách mục trong gói.
fn write_bundle(
    out: &Path,
    logs: &Path,
    config: Option<&Path>,
    system: &str,
) -> std::io::Result<Vec<String>> {
    use zip::write::SimpleFileOptions;
    let parent = out.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    // Ghi ra file tạm rồi đổi tên, để không để lại gói dở dang khi lỗi.
    let temp = tempfile::NamedTempFile::new_in(parent)?;
    let mut zip = zip::ZipWriter::new(temp.reopen()?);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut names = Vec::new();
    let mut notes = Vec::new();
    let mut add = |zip: &mut zip::ZipWriter<std::fs::File>,
                   name: String,
                   bytes: &[u8]|
     -> std::io::Result<()> {
        zip.start_file(name.as_str(), options)?;
        zip.write_all(bytes)?;
        names.push(name);
        Ok(())
    };
    add(&mut zip, "system.txt".into(), redact(system).as_bytes())?;

    let mut files: Vec<PathBuf> = match std::fs::read_dir(logs) {
        Ok(entries) => entries.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(e) => {
            notes.push(format!(
                "Không đọc được thư mục log {}: {e}",
                logs.display()
            ));
            Vec::new()
        }
    };
    files.sort();
    for path in files {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let folder = if name.ends_with(".log") {
            "logs"
        } else if name.starts_with("crash-") && name.ends_with(".txt") {
            "crash"
        } else {
            continue;
        };
        match std::fs::read(&path) {
            // Log và crash đã được che khi ghi.
            Ok(bytes) => add(&mut zip, format!("{folder}/{name}"), &bytes)?,
            Err(e) => notes.push(format!("Không đọc được {name}: {e}")),
        }
    }

    if let Some(config) = config {
        match std::fs::read(config) {
            Ok(bytes) => {
                let name = config
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("config.json");
                let text = redact(&String::from_utf8_lossy(&bytes));
                add(&mut zip, format!("config/{name}"), text.as_bytes())?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                notes.push("Chưa có file cấu hình (dùng mặc định).".into())
            }
            Err(e) => notes.push(format!("Không đọc được cấu hình: {e}")),
        }
    }
    if !notes.is_empty() {
        add(
            &mut zip,
            "ghi-chu.txt".into(),
            notes.join("\r\n").as_bytes(),
        )?;
    }
    zip.finish()?.sync_all()?;
    temp.persist(out).map_err(|e| e.error)?;
    Ok(names)
}

#[tauri::command]
pub async fn export_diagnostics(
    app: AppHandle,
    config: State<'_, crate::ConfigFile>,
) -> Result<String, String> {
    let logs = log_dir(&app)?;
    // MIDDLE_EXPORT_DIR dùng cho test tự động; mặc định lưu vào Downloads.
    let folder = match std::env::var_os("MIDDLE_EXPORT_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => app
            .path()
            .download_dir()
            .or_else(|_| app.path().desktop_dir())
            .map_err(|e| format!("Không xác định được thư mục lưu ({e})."))?,
    };
    let stamp = logging::now_stamp(time::macros::format_description!(
        "[year][month][day]-[hour][minute][second]"
    ));
    let out = folder.join(format!("{PREFIX}{stamp}.zip"));
    let config = config.0.clone();
    log::info!("Xuất gói chẩn đoán: {}", out.display());
    log::logger().flush();
    let target = out.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let system = system_text(&app, &config);
        write_bundle(&target, &logs, Some(&config), &system)
    })
    .await
    .map_err(|e| e.to_string())?;
    match result {
        Ok(names) => {
            log::info!("Đã xuất gói chẩn đoán ({} mục)", names.len());
            Ok(out.display().to_string())
        }
        Err(e) => {
            log::error!("Không tạo được gói chẩn đoán {}: {e}", out.display());
            Err(format!("Không tạo được gói chẩn đoán ({e})."))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn read(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> String {
        let mut text = String::new();
        zip.by_name(name)
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        text
    }

    #[test]
    fn bundle_collects_logs_crashes_and_redacted_config() {
        let root = tempfile::tempdir().unwrap();
        let logs = root.path().join("logs");
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::write(logs.join("middle-control.log"), "dòng mới").unwrap();
        std::fs::write(logs.join("middle-control_2026-12-16.log"), "dòng cũ").unwrap();
        std::fs::write(logs.join("crash-20261217-000000-000.txt"), "panic").unwrap();
        std::fs::write(logs.join("khac.tmp"), "bỏ qua").unwrap();
        let config = root.path().join("simulation-v1.json");
        std::fs::write(&config, r#"{"ip":"10.0.0.5","password":"hunter2"}"#).unwrap();
        let out = root.path().join("out").join(format!("{PREFIX}test.zip"));

        let names =
            write_bundle(&out, &logs, Some(&config), "Middle Control\r\ntoken=abc").unwrap();
        assert_eq!(
            names,
            [
                "system.txt",
                "crash/crash-20261217-000000-000.txt",
                "logs/middle-control.log",
                "logs/middle-control_2026-12-16.log",
                "config/simulation-v1.json",
            ]
        );
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        assert_eq!(zip.len(), names.len());
        assert_eq!(read(&mut zip, "system.txt"), "Middle Control\r\ntoken=***");
        assert_eq!(read(&mut zip, "logs/middle-control.log"), "dòng mới");
        assert_eq!(
            read(&mut zip, "config/simulation-v1.json"),
            r#"{"ip":"10.0.0.5","password":***}"#
        );
        // Không để lại file tạm cạnh gói.
        assert_eq!(std::fs::read_dir(out.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn bundle_notes_missing_config_and_log_folder() {
        let root = tempfile::tempdir().unwrap();
        let out = root.path().join(format!("{PREFIX}x.zip"));
        let names = write_bundle(
            &out,
            &root.path().join("khong-co"),
            Some(&root.path().join("khong-co.json")),
            "x",
        )
        .unwrap();
        assert_eq!(names, ["system.txt", "ghi-chu.txt"]);
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        let notes = read(&mut zip, "ghi-chu.txt");
        assert!(notes.contains("Không đọc được thư mục log"), "{notes}");
        assert!(notes.contains("Chưa có file cấu hình"), "{notes}");
    }

    #[test]
    fn reveal_accepts_only_exported_bundles() {
        assert!(is_export(Path::new(
            r"C:\Users\a b\Downloads\MiddleControl-chan-doan-20261217-101010.zip"
        )));
        assert!(!is_export(Path::new(r"C:\Windows\System32\cmd.exe")));
        assert!(!is_export(Path::new(r"C:\x\MiddleControl-chan-doan-1.exe")));
        assert!(!is_export(Path::new(r"C:\x\other.zip")));
        assert!(reveal_export(r"C:\khong-co\MiddleControl-chan-doan-1.zip".into()).is_err());
    }
}
