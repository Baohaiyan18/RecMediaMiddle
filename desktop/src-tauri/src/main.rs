#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod studio;

use std::{sync::Mutex, time::Duration};
use studio::Studio;
use tauri::{AppHandle, Emitter, Manager, State};

type Shared = Mutex<Studio>;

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
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        let state = app.state::<Shared>();
        let mut studio = state.lock().unwrap();
        studio.finish(request);
        if let Err(err) = app.emit("studio", &*studio) {
            eprintln!("{err}");
        }
    });
    sent.map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .manage(Shared::default())
        .invoke_handler(tauri::generate_handler![
            snapshot,
            set_connection,
            set_wb,
            open_monitor
        ])
        .run(tauri::generate_context!())
        .expect("Middle Control startup failed");
}
