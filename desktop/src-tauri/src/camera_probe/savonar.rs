// Sony Savonar: in Middle Control 4.2.0 SonySavonarDriver drives the body through the
// MiddleSonyShim JSON API (focus jog, zoom, menu keys, assignable buttons, tap focus, shutter
// kinds) and SavonarRtpRelay forwards the body's live RTP stream to a local player.
// Command names come from the shim; field names are unverified until tested on a body.
use serde_json::{json, Value};
use std::{
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::JoinHandle,
    time::Duration,
};

const MENU: [&str; 6] = [
    "multi_up",
    "multi_down",
    "multi_left",
    "multi_right",
    "multi_enter",
    "menu",
];
const TOUCH: [&str; 3] = ["focusAndAEOn", "trackingAndAEOn", "tracking"];
const AREAS: [&str; 5] = [
    "wide",
    "zone",
    "center",
    "flexible_spot_m",
    "tracking_flexible_spot_s",
];

fn ptz(model: &str) -> bool {
    model == "ILME-FR7" || model == "BRC-AM7"
}

pub(super) fn command(
    model: &str,
    id: &str,
    op: &str,
    v: i32,
    host: Option<Ipv4Addr>,
) -> Option<Value> {
    let fr7 = ptz(model);
    let parameter = |name: &str, value: Value| json!({"command":"set_parameter","camera_id":id,"parameter":name,"value":value});
    let named = |name: &str, extra: Value| {
        let mut cmd = json!({"command":name,"camera_id":id});
        if let (Some(cmd), Value::Object(extra)) = (cmd.as_object_mut(), extra) {
            cmd.extend(extra)
        }
        cmd
    };
    Some(match (op, v) {
        ("focus_jog", -7..=7) => parameter(if fr7 { "focusFR7" } else { "focus" }, v.into()),
        ("zoom_jog", -8..=8) => parameter(if fr7 { "zoomFR7" } else { "zoom" }, v.into()),
        ("menu", 0..=5) => named("set_menu", json!({"menu":MENU[v as usize]})),
        ("assign", 1..=9) => named("press_assignable_button", json!({"index":v,"down_ms":120})),
        // x and y are packed as x * 1000 + y, each 0–999 in permille of the live view.
        ("tap_focus", 0..=999_999) => named(
            "remote_touch",
            json!({"x":v / 1000,"y":v % 1000,"scale":1000}),
        ),
        ("cancel_touch", 0) => named("cancel_touch", json!({})),
        ("touch_mode", 0..=2) => named("set_touch_operation", json!({"mode":TOUCH[v as usize]})),
        ("focus_area", 0..=4) => named("set_area_focus", json!({"value":AREAS[v as usize]})),
        ("shutter_step", -1 | 1) => named(
            "set_increment_parameter",
            json!({"parameter":"shutter","value":v}),
        ),
        ("shutter_kind", 0 | 1) => named(
            "set_shutter_mode",
            json!({"mode":if v == 0 { "speed" } else { "angle" }}),
        ),
        // Extended clear scan, frequency in Hz × 1000.
        ("shutter_ecs", 1000..=10_000_000) => named("set_shutter_ecs", json!({"value":v})),
        ("preset_recall" | "preset_store", 1..=100) if fr7 => named(
            if op == "preset_store" {
                "preset_save"
            } else {
                "preset_load"
            },
            json!({"index":v}),
        ),
        ("ptz_reset", 0) if fr7 => named("ptz_reset", json!({})),
        ("standby", 0 | 1) if model == "ILME-FR7" => {
            parameter(if v == 1 { "sleep_FR7" } else { "wake_FR7" }, Value::Null)
        }
        ("tally", 0..=3) => parameter("tally", v.into()),
        ("stream", 0) => named("stop_stream", json!({})),
        ("stream", 1024..=65535) => named(
            "start_stream",
            json!({"host_ip":host?.to_string(),"port":v}),
        ),
        _ => return None,
    })
}

fn rtp(packet: &[u8]) -> bool {
    packet.len() >= 12 && packet[0] >> 6 == 2
}

// Forwards RTP datagrams from one body to a loopback player. Other senders are dropped.
pub struct Relay {
    listen: u16,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl Relay {
    pub fn start(
        local: Ipv4Addr,
        source: Ipv4Addr,
        forward: SocketAddrV4,
    ) -> std::io::Result<Self> {
        if !forward.ip().is_loopback() || forward.port() < 1024 {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        let socket = UdpSocket::bind((local, 0))?;
        socket.set_read_timeout(Some(Duration::from_millis(200)))?;
        let out = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let listen = socket.local_addr()?.port();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            let mut buf = vec![0; 65536];
            while !flag.load(Ordering::Acquire) {
                let Ok((n, from)) = socket.recv_from(&mut buf) else {
                    continue;
                };
                if from.ip() == std::net::IpAddr::V4(source) && rtp(&buf[..n]) {
                    let _ = out.send_to(&buf[..n], forward);
                }
            }
        });
        Ok(Self {
            listen,
            stop,
            thread: Some(thread),
        })
    }
    pub fn listen_port(&self) -> u16 {
        self.listen
    }
}
impl Drop for Relay {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

static RELAY: Mutex<Option<(uuid::Uuid, Relay)>> = Mutex::new(None);

pub(super) fn close_relay(token: uuid::Uuid) {
    let mut relay = RELAY.lock().unwrap();
    if relay.as_ref().is_some_and(|(t, _)| *t == token) {
        relay.take();
    }
}

#[derive(serde::Deserialize)]
pub struct RelayRequest {
    token: String,
    device: u64,
    version: u64,
    index: u32,
    local: Ipv4Addr,
    prefix: u8,
    forward: u16,
}

// Opens the relay for the Sony body saved under device/version and returns its UDP port.
// The Sony session then asks the body to stream to that port with op "stream".
#[tauri::command]
pub fn savonar_relay(
    state: tauri::State<'_, crate::Shared>,
    request: RelayRequest,
) -> Result<u16, String> {
    let token = uuid::Uuid::parse_str(&request.token).map_err(|_| super::INVALID)?;
    let (target, kind, _) = state
        .lock()
        .unwrap()
        .lab
        .settings
        .registry
        .camera_target(request.device, request.version)?;
    if kind != "sony" {
        return Err(super::control::UNSUPPORTED.into());
    }
    crate::identity::check_lan(request.index, request.local, request.prefix, target)?;
    let mut relay = RELAY.lock().unwrap();
    relay.take();
    let started = Relay::start(
        request.local,
        target,
        SocketAddrV4::new(Ipv4Addr::LOCALHOST, request.forward),
    )
    .map_err(|_| "Không mở được cổng nhận RTP. Chọn cổng chuyển tiếp 1024–65535.")?;
    let port = started.listen_port();
    *relay = Some((token, started));
    Ok(port)
}

#[tauri::command]
pub fn savonar_relay_stop(token: String) {
    if let Ok(id) = uuid::Uuid::parse_str(&token) {
        close_relay(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn savonar_commands_follow_model_and_ranges() {
        let c = command("ILME-FX3", "id", "focus_jog", -3, None).unwrap();
        assert_eq!(c["parameter"], "focus");
        assert_eq!(c["value"], -3);
        assert_eq!(
            command("ILME-FR7", "id", "zoom_jog", 8, None).unwrap()["parameter"],
            "zoomFR7"
        );
        assert!(command("ILME-FX3", "id", "zoom_jog", 9, None).is_none());
        assert_eq!(
            command("ILME-FX3", "id", "menu", 4, None).unwrap()["menu"],
            "multi_enter"
        );
        assert!(command("ILME-FX3", "id", "menu", 6, None).is_none());
        let t = command("ILME-FX3", "id", "tap_focus", 250_750, None).unwrap();
        assert_eq!((t["x"].as_i64(), t["y"].as_i64()), (Some(250), Some(750)));
        assert!(command("ILME-FX3", "id", "tap_focus", 1_001_000, None).is_none());
        assert!(command("ILME-FX3", "id", "preset_recall", 1, None).is_none());
        assert_eq!(
            command("BRC-AM7", "id", "preset_store", 5, None).unwrap()["command"],
            "preset_save"
        );
        assert!(command("BRC-AM7", "id", "standby", 1, None).is_none());
        assert!(command("ILME-FX3", "id", "stream", 5004, None).is_none());
        let s = command(
            "ILME-FX3",
            "id",
            "stream",
            5004,
            Some(Ipv4Addr::new(10, 0, 0, 2)),
        )
        .unwrap();
        assert_eq!(s["command"], "start_stream");
        assert_eq!(s["host_ip"], "10.0.0.2");
        assert_eq!(
            command("ILME-FX3", "id", "stream", 0, None).unwrap()["command"],
            "stop_stream"
        );
        assert!(command("ILME-FX3", "id", "shutter_ecs", 999, None).is_none());
        assert_eq!(
            command("ILME-FX6", "id", "shutter_kind", 1, None).unwrap()["mode"],
            "angle"
        );
    }
    #[test]
    fn relay_forwards_rtp_only_from_the_camera() {
        let player = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        player
            .set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        let forward = SocketAddrV4::new(Ipv4Addr::LOCALHOST, player.local_addr().unwrap().port());
        assert!(Relay::start(
            Ipv4Addr::LOCALHOST,
            Ipv4Addr::LOCALHOST,
            SocketAddrV4::new(Ipv4Addr::new(10, 0, 0, 1), 5004)
        )
        .is_err());
        let relay = Relay::start(Ipv4Addr::LOCALHOST, Ipv4Addr::LOCALHOST, forward).unwrap();
        let camera = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let to = (Ipv4Addr::LOCALHOST, relay.listen_port());
        let mut packet = vec![0x80, 96];
        packet.resize(20, 7);
        camera.send_to(&[0x40; 20], to).unwrap();
        camera.send_to(&packet, to).unwrap();
        let mut buf = [0; 64];
        let n = player.recv(&mut buf).unwrap();
        assert_eq!(&buf[..n], &packet[..]);
        drop(relay);
        camera.send_to(&packet, to).unwrap();
        assert!(player.recv(&mut buf).is_err());
    }
}
