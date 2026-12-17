// APC-R firmware reference, following ApcrFirmwareReference in Middle Control 4.2.0: a built-in
// latest version, a JSON index fetched by the UI (the original fetches it in the App layer and
// hands the text to Core), a cache with the fetch time, and a newer-version check against the
// version the device reports. Flashing stays with Middle Updater over USB (F06).
use std::path::PathBuf;
use tauri::Manager;

// Last reference cached by Middle Control 4.2.0 on the analysis machine (12/12/2026).
pub const BUILT_IN: &str = "2.0.5";
const CACHE: &str = "apcr-firmware.json";

fn parts(v: &str) -> Option<Vec<u32>> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let p = v
        .split('.')
        .map(|s| s.parse::<u32>().ok())
        .collect::<Option<Vec<_>>>()?;
    (2..=3).contains(&p.len()).then_some(p)
}

// A precise version has three numeric parts, such as 2.0.5.
pub fn is_precise(v: &str) -> bool {
    parts(v).is_some_and(|p| p.len() == 3)
}

// Some(true) when latest is newer than the device, None when the device version is too coarse
// to decide (2.0 against 2.0.5).
pub fn newer_available(device: &str, latest: &str) -> Option<bool> {
    let (d, l) = (parts(device)?, parts(latest)?);
    if !is_precise(latest) {
        return None;
    }
    let n = d.len();
    match l[..n].cmp(&d[..]) {
        std::cmp::Ordering::Greater => Some(true),
        std::cmp::Ordering::Less => Some(false),
        std::cmp::Ordering::Equal if n == 3 => Some(false),
        std::cmp::Ordering::Equal => None,
    }
}

// Accepts a list of versions or release objects (root array or under releases, firmwares or
// versions) and an optional "latest" string. Returns the highest precise version.
pub fn resolve_latest(body: &str) -> Option<String> {
    let root: serde_json::Value = serde_json::from_str(body).ok()?;
    let mut found = Vec::new();
    let list = if root.is_array() {
        Some(&root)
    } else {
        ["releases", "firmwares", "versions"]
            .iter()
            .find_map(|k| root.get(k).filter(|v| v.is_array()))
    };
    for item in list.and_then(|v| v.as_array()).into_iter().flatten() {
        let text = item.as_str().or_else(|| {
            ["version", "tag_name", "name"]
                .iter()
                .find_map(|k| item.get(k)?.as_str())
        });
        if let Some(t) = text.filter(|t| is_precise(t)) {
            found.push(t.trim().trim_start_matches(['v', 'V']).to_owned());
        }
    }
    if let Some(t) = root.get("latest").and_then(|v| v.as_str()) {
        if is_precise(t) {
            found.push(t.trim().trim_start_matches(['v', 'V']).to_owned());
        }
    }
    found.into_iter().max_by_key(|v| parts(v))
}

fn cache_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    Some(
        match std::env::var_os("MIDDLE_CONTROL_SIM_DIR") {
            Some(p) => PathBuf::from(p),
            None => app.path().app_config_dir().ok()?,
        }
        .join(CACHE),
    )
}

#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Reference {
    latest: String,
    source: &'static str,
    fetched_utc: Option<u64>,
    device: Option<String>,
    newer: Option<bool>,
}

fn reference(
    cached: Option<(String, u64)>,
    body: Option<&str>,
    now: u64,
    device: Option<String>,
) -> Result<(Reference, Option<(String, u64)>), String> {
    let (latest, source, fetched, store) = match body {
        Some(b) => {
            let v = resolve_latest(b).ok_or("Chỉ mục firmware không có phiên bản hợp lệ.")?;
            (v.clone(), "index", Some(now), Some((v, now)))
        }
        None => match cached {
            Some((v, t)) if is_precise(&v) => (v, "cache", Some(t), None),
            _ => (BUILT_IN.to_owned(), "built_in", None, None),
        },
    };
    let newer = device.as_deref().and_then(|d| newer_available(d, &latest));
    Ok((
        Reference {
            latest,
            source,
            fetched_utc: fetched,
            device,
            newer,
        },
        store,
    ))
}

// body is the index text the UI fetched; omit it to use the cache or the built-in version.
#[tauri::command]
pub fn apcr_firmware_reference(
    app: tauri::AppHandle,
    body: Option<String>,
    device: Option<String>,
) -> Result<Reference, String> {
    if body.as_ref().is_some_and(|b| b.len() > 1024 * 1024) {
        return Err("Chỉ mục firmware quá lớn.".into());
    }
    let path = cache_path(&app);
    let cached = path
        .as_ref()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| Some((v["latest"].as_str()?.to_owned(), v["fetched_utc"].as_u64()?)));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let device = device.filter(|d| parts(d).is_some());
    let (r, store) = reference(cached, body.as_deref(), now, device)?;
    if let (Some((latest, at)), Some(p)) = (store, path) {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(
            p,
            serde_json::json!({"latest":latest,"fetched_utc":at}).to_string(),
        );
    }
    Ok(r)
}

pub(crate) fn updater() -> Option<PathBuf> {
    let mut roots = Vec::new();
    if let Some(p) = std::env::var_os("LOCALAPPDATA") {
        roots.push(PathBuf::from(p).join("Programs"));
    }
    for k in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(p) = std::env::var_os(k) {
            roots.push(PathBuf::from(p));
        }
    }
    for root in roots {
        for dir in [
            "Middle Updater",
            "MiddleUpdater",
            "Middle Things/Middle Updater",
        ] {
            let Ok(entries) = std::fs::read_dir(root.join(dir)) else {
                continue;
            };
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                if name.ends_with(".exe") && name.contains("updater") && !name.starts_with("unins")
                {
                    return Some(e.path());
                }
            }
        }
    }
    None
}

// Stops every APC-R V2 session, then starts Middle Updater. The technician follows F06.
#[tauri::command]
pub fn open_middle_updater() -> Result<String, String> {
    let exe =
        updater().ok_or("Chưa tìm thấy Middle Updater. Cài từ trang hỗ trợ của Middle Things.")?;
    super::apcr_v2::shutdown();
    std::process::Command::new(&exe).spawn().map_err(|e| {
        log::error!("Không mở được Middle Updater {}: {e}", exe.display());
        "Không mở được Middle Updater."
    })?;
    Ok(format!(
        "Đã mở {}. Đã dừng telemetry và điều khiển APC-R V2. Làm theo quy trình F06.",
        exe.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_and_newer_check() {
        assert!(is_precise("2.0.5") && is_precise("v2.1.0"));
        assert!(!is_precise("2.0") && !is_precise("2.0.x") && !is_precise("2"));
        assert_eq!(newer_available("2.0.4", "2.0.5"), Some(true));
        assert_eq!(newer_available("2.0.5", "2.0.5"), Some(false));
        assert_eq!(newer_available("2.1.0", "2.0.5"), Some(false));
        assert_eq!(newer_available("1.9", "2.0.5"), Some(true));
        assert_eq!(newer_available("2.0", "2.0.5"), None);
        assert_eq!(newer_available("2.0.10", "2.0.9"), Some(false));
        assert_eq!(newer_available("abc", "2.0.5"), None);
    }
    #[test]
    fn index_formats_pick_highest_precise_version() {
        assert_eq!(
            resolve_latest(r#"{"releases":[{"tag_name":"v2.0.5"},{"tag_name":"2.0.10"},{"tag_name":"2.1-beta"}]}"#).as_deref(),
            Some("2.0.10")
        );
        assert_eq!(
            resolve_latest(r#"["1.9.0","2.0.1"]"#).as_deref(),
            Some("2.0.1")
        );
        assert_eq!(
            resolve_latest(r#"{"latest":"2.2.0","versions":["2.0.0"]}"#).as_deref(),
            Some("2.2.0")
        );
        assert_eq!(resolve_latest(r#"{"latest":"2.2"}"#), None);
        assert_eq!(resolve_latest("not json"), None);
    }
    #[test]
    fn reference_prefers_index_then_cache_then_built_in() {
        let (r, store) = reference(None, None, 10, Some("2.0.4".into())).unwrap();
        assert_eq!(
            (r.latest.as_str(), r.source, r.newer),
            (BUILT_IN, "built_in", Some(true))
        );
        assert!(store.is_none());
        let (r, _) = reference(Some(("2.0.6".into(), 5)), None, 10, None).unwrap();
        assert_eq!(
            (r.latest.as_str(), r.source, r.fetched_utc),
            ("2.0.6", "cache", Some(5))
        );
        let (r, store) = reference(
            Some(("2.0.6".into(), 5)),
            Some(r#"["2.0.7"]"#),
            10,
            Some("2.0.7".into()),
        )
        .unwrap();
        assert_eq!((r.source, r.newer), ("index", Some(false)));
        assert_eq!(store, Some(("2.0.7".into(), 10)));
        assert!(reference(None, Some("{}"), 10, None).is_err());
    }
}
