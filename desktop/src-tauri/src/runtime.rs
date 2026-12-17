//! Tìm các thành phần chạy ngoài tiến trình và tự kiểm tra khi khởi động.
//!
//! Thứ tự tìm: biến môi trường (`MIDDLE_NODE`, `MIDDLE_FFMPEG`) → bản đóng gói trong
//! `resources/runtime/` của bộ cài → tên lệnh trên PATH. Sony SDK và Middle Updater
//! không được đóng gói (thuộc bản quyền khác), chỉ kiểm tra có cài trên máy hay không.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

static RESOURCES: OnceLock<PathBuf> = OnceLock::new();
/// Tên thành phần có trong `runtime/manifest.json` do `scripts/prepare-runtime.mjs` ghi.
static BUNDLED: OnceLock<Vec<String>> = OnceLock::new();

pub const NODE: &str = "runtime/node/node.exe";
pub const FFMPEG: &str = "runtime/ffmpeg/ffmpeg.exe";

pub fn init(resource_dir: Option<PathBuf>) {
    if let Some(dir) = resource_dir.map(plain) {
        let _ = BUNDLED.set(manifest(&under(&dir, "runtime/manifest.json")));
        let _ = RESOURCES.set(dir);
    }
}

/// Bỏ tiền tố `\\?\` (đường dẫn verbatim) để log và giao diện dễ đọc. Giữ nguyên `\\?\UNC\`.
fn plain(dir: PathBuf) -> PathBuf {
    match dir.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => dir,
    }
}

fn manifest(path: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| {
            v["components"]
                .as_object()
                .map(|c| c.keys().cloned().collect())
        })
        .unwrap_or_default()
}

/// Nối đường dẫn tương đối dạng `a/b/c` theo từng thành phần để dùng dấu `\` của Windows.
fn under(dir: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .fold(dir.to_path_buf(), |path, part| path.join(part))
}

fn resolve(env: &str, bundled: &str, fallback: &str, resources: Option<&Path>) -> OsString {
    if let Some(path) = std::env::var_os(env).filter(|p| !p.is_empty()) {
        return path;
    }
    match resources.map(|d| under(d, bundled)).filter(|p| p.is_file()) {
        Some(path) => path.into(),
        None => fallback.into(),
    }
}

/// Node.js chạy helper ATEM (`atem.cjs`, `atem-link.cjs`).
pub fn node() -> OsString {
    resolve(
        "MIDDLE_NODE",
        NODE,
        "node",
        RESOURCES.get().map(PathBuf::as_path),
    )
}

/// FFmpeg cho RTSP, SDI và giải mã video.
pub fn ffmpeg() -> OsString {
    resolve(
        "MIDDLE_FFMPEG",
        FFMPEG,
        "ffmpeg",
        RESOURCES.get().map(PathBuf::as_path),
    )
}

#[derive(serde::Serialize, Clone)]
pub struct Component {
    name: &'static str,
    purpose: &'static str,
    ok: bool,
    /// Bắt buộc với bản cài: thiếu là lỗi đóng gói, không phải lỗi máy khách.
    required: bool,
    path: String,
    detail: String,
}

fn probe(
    name: &'static str,
    purpose: &'static str,
    required: bool,
    exe: OsString,
    arg: &str,
) -> Component {
    let mut cmd = Command::new(&exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let path = exe.to_string_lossy().into_owned();
    match cmd.arg(arg).output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            Component {
                name,
                purpose,
                ok: true,
                required,
                path,
                detail: text.lines().next().unwrap_or("").trim().to_owned(),
            }
        }
        Ok(out) => Component {
            name,
            purpose,
            ok: false,
            required,
            path,
            detail: format!("thoát với mã {:?}", out.status.code()),
        },
        Err(e) => Component {
            name,
            purpose,
            ok: false,
            required,
            path,
            detail: format!("không chạy được ({e})"),
        },
    }
}

fn installed(name: &'static str, purpose: &'static str, dir: Option<PathBuf>) -> Component {
    Component {
        name,
        purpose,
        ok: dir.is_some(),
        required: false,
        detail: if dir.is_some() {
            String::new()
        } else {
            "chưa cài trên máy".into()
        },
        path: dir.map(|d| d.display().to_string()).unwrap_or_default(),
    }
}

fn bundled(name: &str) -> bool {
    BUNDLED
        .get()
        .is_some_and(|names| names.iter().any(|n| n == name))
}

pub fn check() -> Vec<Component> {
    vec![
        probe(
            "Node.js",
            "ATEM, ATEM Link",
            bundled("node"),
            node(),
            "--version",
        ),
        probe(
            "FFmpeg",
            "RTSP, SDI, Live View",
            bundled("ffmpeg"),
            ffmpeg(),
            "-version",
        ),
        installed(
            "Sony SDK",
            "Camera Sony (từ Middle Control 4.2.0 đã cài)",
            crate::camera_probe::sony::sdk_dir(),
        ),
        installed(
            "Middle Updater",
            "Cập nhật firmware APC-R",
            crate::camera_probe::apcr_firmware::updater(),
        ),
    ]
}

/// Một dòng mô tả cho log và `system.txt`.
pub fn describe(c: &Component) -> String {
    let state = if c.ok { "OK" } else { "THIẾU" };
    let path = if c.path.is_empty() {
        String::new()
    } else {
        format!(" · {}", c.path)
    };
    let detail = if c.detail.is_empty() {
        String::new()
    } else {
        format!(" · {}", c.detail)
    };
    format!("{} [{state}] ({}){path}{detail}", c.name, c.purpose)
}

/// Ghi kết quả tự kiểm tra vào log, chạy nền để không làm chậm khởi động.
pub fn log_check() {
    std::thread::Builder::new()
        .name("runtime-check".into())
        .spawn(|| {
            for c in check() {
                if c.ok {
                    log::info!("Thành phần: {}", describe(&c));
                } else {
                    log::warn!("Thành phần: {}", describe(&c));
                }
            }
        })
        .ok();
}

#[tauri::command]
pub async fn runtime_check() -> Result<Vec<Component>, String> {
    tauri::async_runtime::spawn_blocking(check)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_env_then_bundled_then_path() {
        let dir = tempfile::tempdir().unwrap();
        let env = "MIDDLE_TEST_RUNTIME_RESOLVE";
        std::env::remove_var(env);
        assert_eq!(resolve(env, NODE, "node", Some(dir.path())), "node");
        assert_eq!(resolve(env, NODE, "node", None), "node");
        let exe = under(dir.path(), NODE);
        assert!(!exe.to_string_lossy().contains('/'), "{}", exe.display());
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, "").unwrap();
        assert_eq!(
            resolve(env, NODE, "node", Some(dir.path())),
            exe.as_os_str()
        );
        std::env::set_var(env, r"D:\tools\node.exe");
        assert_eq!(
            resolve(env, NODE, "node", Some(dir.path())),
            r"D:\tools\node.exe"
        );
        std::env::set_var(env, "");
        assert_eq!(
            resolve(env, NODE, "node", Some(dir.path())),
            exe.as_os_str()
        );
        std::env::remove_var(env);
    }

    #[test]
    fn strips_verbatim_prefix_for_display() {
        assert_eq!(
            plain(r"\\?\D:\App\res".into()),
            PathBuf::from(r"D:\App\res")
        );
        assert_eq!(plain(r"D:\App".into()), PathBuf::from(r"D:\App"));
        let unc = PathBuf::from(r"\\?\UNC\server\share");
        assert_eq!(plain(unc.clone()), unc);
    }

    #[test]
    fn reads_bundled_names_from_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manifest.json");
        assert!(manifest(&path).is_empty());
        std::fs::write(
            &path,
            r#"{"components":{"node":{"version":"v26"},"ffmpeg":{}}}"#,
        )
        .unwrap();
        assert_eq!(manifest(&path), ["ffmpeg", "node"]);
        std::fs::write(&path, "hỏng").unwrap();
        assert!(manifest(&path).is_empty());
    }

    #[test]
    fn reports_missing_programs_without_failing() {
        let c = probe(
            "X",
            "thử",
            true,
            "khong-co-chuong-trinh-nay".into(),
            "--version",
        );
        assert!(!c.ok && c.required);
        assert!(c.detail.starts_with("không chạy được"), "{}", c.detail);
        assert!(describe(&c).starts_with("X [THIẾU] (thử) · khong-co-chuong-trinh-nay"));
    }
}
