#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod companion;
mod studio;

use std::path::PathBuf;
use std::{sync::Mutex, time::Duration};
use studio::lab::{Action, Settings};
use studio::Studio;
use tauri::{AppHandle, Emitter, Manager, State};

type Shared = Mutex<Studio>;

struct ConfigFile(PathBuf);

fn apply(app: &AppHandle, id: u8, session: u64, action: Action) -> Result<Studio, String> {
    let state = app.state::<Shared>();
    let mut studio = state.lock().unwrap();
    let persist = matches!(
        action,
        Action::Map { .. } | Action::Save { .. } | Action::SwapBindings
    );
    let mut next = studio.clone();
    let request = next.act(id, session, action)?;
    if persist {
        let path = &app.state::<ConfigFile>().0;
        let mut file =
            tempfile::NamedTempFile::new_in(path.parent().unwrap()).map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut file, &next.lab.settings).map_err(|e| e.to_string())?;
        file.as_file().sync_all().map_err(|e| e.to_string())?;
        file.persist(path).map_err(|e| e.to_string())?;
    }
    *studio = next;
    if let Some(request) = request {
        schedule(app.clone(), request, 1000);
    }
    app.emit("studio", &*studio).map_err(|e| e.to_string())?;
    Ok(studio.clone())
}

#[tauri::command]
fn lab_action(app: AppHandle, id: u8, session: u64, action: Action) -> Result<(), String> {
    apply(&app, id, session, action).map(|_| ())
}

#[tauri::command]
async fn open_monitor(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("monitor") {
        return window.set_focus().map_err(|e| e.to_string());
    }
    tauri::WebviewWindowBuilder::new(&app, "monitor", tauri::WebviewUrl::App("index.html".into()))
        .title("Middle Control · Monitor")
        .inner_size(760.0, 680.0)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn snapshot(state: State<Shared>) -> Studio {
    state.lock().unwrap().clone()
}

#[tauri::command]
fn set_connection(
    app: AppHandle,
    state: State<Shared>,
    id: u8,
    session: u64,
    online: bool,
) -> Result<(), String> {
    let mut studio = state.lock().unwrap();
    studio.connect(id, session, online)?;
    app.emit("studio", &*studio).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_wb(
    app: AppHandle,
    state: State<Shared>,
    id: u8,
    session: u64,
    wb: u16,
    delay_ms: u64,
) -> Result<(), String> {
    if delay_ms > 5000 {
        return Err("Độ trễ tối đa 5000 ms".into());
    }
    let mut studio = state.lock().unwrap();
    let request = studio.begin(id, session, wb)?;
    let sent = app.emit("studio", &*studio);
    schedule(app, request, delay_ms);
    sent.map_err(|e| e.to_string())
}

fn schedule(app: AppHandle, request: studio::Request, delay_ms: u64) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        let state = app.state::<Shared>();
        let mut studio = state.lock().unwrap();
        studio.finish(request);
        if let Err(err) = app.emit("studio", &*studio) {
            eprintln!("{err}");
        }
    });
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = match std::env::var_os("MIDDLE_CONTROL_SIM_DIR") {
                Some(path) => PathBuf::from(path),
                None => app.path().app_config_dir()?,
            };
            std::fs::create_dir_all(&dir)?;
            let path = dir.join("simulation-v1.json");
            let mut studio = Studio::default();
            match std::fs::File::open(&path) {
                Ok(file) => {
                    let settings = serde_json::from_reader::<_, Settings>(file)?;
                    if settings.mappings.iter().any(|m| {
                        !(1..=studio::CAMERA_COUNT).contains(&m.cam)
                            || m.operator > 2
                            || m.deadband > 99
                            || m.center.unsigned_abs() > 50
                            || m.button_slot > 8
                    }) {
                        return Err("Mapping mô phỏng không hợp lệ".into());
                    }
                    if settings.swapped {
                        studio.act(1, 1, Action::SwapBindings)?;
                    }
                    studio.lab.settings = settings;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
            }
            app.manage(ConfigFile(path));
            app.manage(Shared::new(studio));
            app.manage(companion::Endpoint::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            set_connection,
            set_wb,
            open_monitor,
            lab_action,
            companion::open_companion
        ])
        .run(tauri::generate_context!())
        .expect("Middle Control startup failed");
}
