#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod camera_probe;
mod camera_visca;
mod companion;
mod crash;
mod discovery;
mod identity;
mod interfaces;
mod logging;
mod runtime;
mod studio;
mod support;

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
        Action::Devices { .. }
            | Action::Arm { .. }
            | Action::RecordSync { .. }
            | Action::SaveCue { .. }
            | Action::Map { .. }
            | Action::Save { .. }
            | Action::SwapBindings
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
    studio::recorder::hyperdeck::dispatch(app, &mut studio);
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

fn display_name(m: &tauri::Monitor) -> String {
    format!(
        "{} · {} × {} @ {},{}",
        m.name().map(String::as_str).unwrap_or("Display"),
        m.size().width,
        m.size().height,
        m.position().x,
        m.position().y
    )
}

#[tauri::command]
async fn output_display(window: tauri::WebviewWindow) -> Result<String, String> {
    window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .as_ref()
        .map(display_name)
        .ok_or_else(|| "Không xác định được màn hình".into())
}

#[tauri::command]
fn displays(app: AppHandle) -> Result<Vec<String>, String> {
    Ok(app
        .available_monitors()
        .map_err(|e| e.to_string())?
        .iter()
        .map(display_name)
        .collect())
}
#[tauri::command]
async fn open_output(app: AppHandle, display: String) -> Result<(), String> {
    if !app.state::<Shared>().lock().unwrap().pro {
        return Err("Pro đang tắt".into());
    }
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let m = monitors
        .iter()
        .find(|m| display_name(m) == display)
        .ok_or("Màn hình đã ngắt")?;
    if app.get_webview_window("output").is_some() {
        return Err("Đóng đầu ra cũ trước".into());
    }
    let window = tauri::WebviewWindowBuilder::new(
        &app,
        "output",
        tauri::WebviewUrl::App("index.html".into()),
    )
    .title("Middle Control · Output")
    .visible(false)
    .decorations(false)
    .build()
    .map_err(|e| e.to_string())?;
    window
        .set_position(*m.position())
        .and_then(|_| window.set_size(*m.size()))
        .and_then(|_| window.show())
        .and_then(|_| window.set_fullscreen(true))
        .and_then(|_| window.set_focus())
        .map_err(|e| {
            let _ = window.destroy();
            e.to_string()
        })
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
    let received = std::time::Instant::now();
    if delay_ms > 5000 {
        return Err("Độ trễ tối đa 5000 ms".into());
    }
    let mut studio = state.lock().unwrap();
    let request = studio.begin_at(id, session, wb, received)?;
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
            log::error!("Không gửi được sự kiện studio: {err}");
        }
    });
}

fn init(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let dir = match std::env::var_os("MIDDLE_CONTROL_SIM_DIR") {
        Some(path) => PathBuf::from(path),
        None => app.path().app_config_dir()?,
    };
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("simulation-v1.json");
    runtime::init(app.path().resource_dir().ok());
    logging::startup(app.handle(), &path);
    runtime::log_check();
    let mut studio = Studio::default();
    studio.pro = std::env::var("MIDDLE_CONTROL_PRO").as_deref() != Ok("0");
    match std::fs::File::open(&path) {
        Ok(file) => {
            let mut settings = serde_json::from_reader::<_, Settings>(file)?;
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
            let registry = std::mem::take(&mut settings.registry);
            studio.lab.settings = settings;
            studio.install_registry(registry)?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            log::info!("Chưa có cấu hình, dùng mặc định");
        }
        Err(e) => return Err(e.into()),
    }
    app.manage(ConfigFile(path));
    app.manage(Shared::new(studio));
    app.manage(studio::rtsp::Output::default());
    app.manage(studio::rtsp::Sdi(Default::default()));
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let state = handle.state::<Shared>();
            let mut studio = state.lock().unwrap();
            if studio.tick(std::time::Instant::now()) {
                let _ = handle.emit("studio", &*studio);
            }
        }
    });
    app.manage(companion::Endpoint::default());
    Ok(())
}

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--sony-probe")) {
        logging::install_panic_hook(logging::fallback_dir());
        std::process::exit(camera_probe::sony::worker());
    }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--symbolize")) {
        std::process::exit(crash::symbolize_cli(std::env::args_os().nth(2)));
    }
    tauri::Builder::default()
        .plugin(logging::plugin())
        .on_window_event(|window, event| {
            if window.label() == "main"
                && matches!(event, tauri::WindowEvent::CloseRequested { .. })
            {
                camera_probe::apcr_v2::shutdown();
            }
        })
        .setup(|app| {
            logging::install_panic_hook(logging::app_dir(app.handle()));
            init(app).inspect_err(|e| log::error!("Khởi động thất bại: {e}"))
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            interfaces::camera_interfaces,
            discovery::discover_cameras,
            identity::camera_identity,
            camera_probe::control::panel_command,
            camera_probe::apcr_v2::stop_apcr_v2,
            camera_probe::apcr_v2::motion::halt_apcr_v2,
            camera_probe::sony::close_sony,
            camera_probe::savonar::savonar_relay,
            camera_probe::savonar::savonar_relay_stop,
            camera_probe::atem_link::atem_link_start,
            camera_probe::atem_link::atem_link_send,
            camera_probe::atem_link::atem_link_stop,
            camera_probe::apcr_firmware::apcr_firmware_reference,
            camera_probe::apcr_firmware::open_middle_updater,
            camera_probe::vendor::vendor_probe,
            camera_probe::camera_probe,
            camera_probe::camera_aw_focus,
            camera_visca::camera_visca,
            set_connection,
            set_wb,
            displays,
            open_output,
            output_display,
            open_monitor,
            lab_action,
            studio::video::video_frame,
            studio::rtsp::rtsp_output,
            studio::rtsp::rtsp_frame,
            studio::rtsp::sdi_frame,
            studio::rtsp::sdi_output,
            studio::rtsp::sdi_probe,
            studio::visca::visca_listener,
            companion::open_companion,
            logging::frontend_log,
            support::support_info,
            support::open_log_folder,
            support::reveal_export,
            support::export_diagnostics,
            runtime::runtime_check
        ])
        .build(tauri::generate_context!())
        .expect("Middle Control startup failed")
        .run(|_, event| {
            if let tauri::RunEvent::Exit = event {
                log::info!("===== Middle Control thoát bình thường =====");
                log::logger().flush();
            }
        });
}
