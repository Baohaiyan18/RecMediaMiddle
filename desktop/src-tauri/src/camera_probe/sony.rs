use super::*;
use serde_json::{json, Value};
use std::{
    ffi::{c_char, CStr, CString},
    path::PathBuf,
    process::Stdio,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, OnceLock,
    },
};
use tokio::io::AsyncWriteExt;

const MISSING: &str = "Không tìm thấy SonySDK và CrAdapter đúng bản Middle Control 4.2.0 đã cài.";
const FAILED: &str = "Không khởi động được Sony SDK. Kiểm tra DLL và đóng phiên Sony khác.";
const TIMEOUT: &str = "Sony SDK hết thời gian chờ. Kiểm tra ghép cặp và quyền truy cập trên máy.";

fn mac(raw: &str) -> ReadResult<String> {
    let digits = raw.replace([':', '-'], "").to_ascii_uppercase();
    if digits.len() != 12
        || !digits.bytes().all(|c| c.is_ascii_hexdigit())
        || digits == "000000000000"
        || digits == "FFFFFFFFFFFF"
    {
        return Err(INVALID);
    }
    Ok((0..6)
        .map(|i| &digits[2 * i..2 * i + 2])
        .collect::<Vec<_>>()
        .join(":"))
}
fn descriptor(dd: &str, desc: &str) -> ReadResult<(Report, String, bool)> {
    let root = roxmltree::Document::parse(dd).map_err(|_| INVALID)?;
    let doc = roxmltree::Document::parse(desc).map_err(|_| INVALID)?;
    let get = |d: &roxmltree::Document, k: &str| {
        field(
            d.descendants()
                .filter(|n| n.is_element())
                .filter_map(|n| Some((n.tag_name().name(), n.text()?))),
            k,
        )
    };
    let model = get(&doc, "X_ModelName")?
        .or(get(&root, "friendlyName")?)
        .ok_or(INVALID)?;
    if ![
        "ILCE-", "ILME-", "PXW-", "HXR-", "BRC-", "ZV-", "DSC-", "ILX-", "MPC-",
    ]
    .iter()
    .any(|p| model.starts_with(p))
        || !model
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
    {
        return Err(INVALID);
    }
    let raw = get(&doc, "X_MacAddress")?
        .or_else(|| {
            get(&root, "UDN")
                .ok()
                .flatten()?
                .rsplit_once('-')
                .map(|(_, v)| v.to_owned())
        })
        .ok_or(INVALID)?;
    let id = mac(&raw)?;
    let ssh = get(&doc, "X_SSH_Support")?.is_some_and(|v| v.eq_ignore_ascii_case("enable"));
    let r = Report {
        model: Some(model),
        serial: get(&doc, "X_SerialVersion")?,
        firmware: get(&doc, "X_FirmwareVersion")?,
        values: vec![
            ("MAC", id.clone()),
            ("SSH", if ssh { "Bật" } else { "Chưa thấy bật" }.into()),
        ],
    };
    Ok((r, id, ssh))
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Login {
    pub(super) mac: String,
    pub(super) model: String,
    pub(super) user: String,
    pub(super) password: String,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Session {
    target: Ipv4Addr,
    login: Login,
    panel: bool,
    #[serde(default)]
    host: Option<Ipv4Addr>,
}

pub(super) async fn operate(
    local: Ipv4Addr,
    target: Ipv4Addr,
    expected: Option<&str>,
    login: Option<Login>,
    action: Option<(&str, i32)>,
    owner: Option<Owner>,
    check: impl Fn() -> Result<(), String>,
) -> Result<Report, String> {
    // A close request can arrive while HTTP or the SDK is still connecting.
    let pending = owner
        .as_ref()
        .map(|key| Pending::claim(key.token))
        .transpose()?;
    let check = || {
        if pending
            .as_ref()
            .is_some_and(|p| *CONNECTING.lock().unwrap() != Some(p.0))
        {
            return Err("Phiên Sony đã đóng.".into());
        }
        check()
    };
    let client = http_client(local)?;
    let mut error = OFFLINE;
    for port in [64321, 18080] {
        let addr = SocketAddrV4::new(target, port);
        let dd = match get(&client, addr, "/dd.xml").await {
            Ok(s) => s,
            Err(e) => {
                error = e;
                continue;
            }
        };
        let desc = get(&client, addr, "/DigitalImagingDesc.xml").await?;
        let (mut r, id, ssh) = descriptor(&dd, &desc)?;
        if expected.is_some() && r.serial.as_deref() != expected {
            return Err("Không xác nhận được serial Sony đã lưu.".into());
        }
        r.values.push(("Cổng mô tả", port.to_string()));
        if let Some(login) = login {
            if login.mac != id || r.model.as_ref() != Some(&login.model) {
                return Err("MAC hoặc model Sony đã đổi. Đọc lại camera.".into());
            }
            check()?;
            if let Some((op, v)) = action {
                setting(&login.model, &login.mac, op, v, Some(local))
                    .ok_or(super::control::UNSUPPORTED)?;
            }
            let outcome = run(
                Session {
                    target,
                    login,
                    panel: action.is_some(),
                    host: Some(local),
                },
                action,
                owner,
                ssh,
                check,
            )
            .await?;
            r.values.push(("Sony SDK", outcome.into()));
        }
        return Ok(r);
    }
    Err(error.into())
}

/// Thư mục Middle Control 4.2.0 có Sony SDK, dùng cho tự kiểm tra thành phần.
pub fn sdk_dir() -> Option<PathBuf> {
    install().ok()
}

fn install() -> ReadResult<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(MISSING)?)
        .join("Programs/Middle Control");
    if !base.join("CrAdapter/Cr_PTP_IP.dll").is_file() {
        return Err(MISSING);
    }
    Ok(base)
}

// A panel owns its worker. Credentials are only written to the child on connection.
#[derive(PartialEq, Eq)]
pub(super) struct Owner {
    pub token: uuid::Uuid,
    pub device: u64,
    pub version: u64,
    pub cam: u8,
    pub index: u32,
    pub local: Ipv4Addr,
    pub target: Ipv4Addr,
    pub mac: String,
    pub model: String,
}

struct Worker {
    child: tokio::process::Child,
    output: tokio::io::BufReader<tokio::process::ChildStdout>,
}
static LIVE: tokio::sync::Mutex<Option<(Owner, Worker)>> = tokio::sync::Mutex::const_new(None);

static CONNECTING: std::sync::Mutex<Option<uuid::Uuid>> = std::sync::Mutex::new(None);
struct Pending(uuid::Uuid);
impl Pending {
    fn claim(id: uuid::Uuid) -> ReadResult<Self> {
        let mut current = CONNECTING.lock().unwrap();
        if current.is_some() {
            return Err("Sony SDK đang bận.");
        }
        *current = Some(id);
        Ok(Self(id))
    }
    fn cancel(id: uuid::Uuid) {
        let mut current = CONNECTING.lock().unwrap();
        if *current == Some(id) {
            *current = None
        }
    }
}
impl Drop for Pending {
    fn drop(&mut self) {
        Self::cancel(self.0)
    }
}

#[tauri::command]
pub async fn close_sony(token: String) {
    let Ok(id) = uuid::Uuid::parse_str(&token) else {
        return;
    };
    Pending::cancel(id);
    super::savonar::close_relay(id);
    let mut live = LIVE.lock().await;
    if live.as_ref().is_some_and(|(key, _)| key.token == id) {
        if let Some((_, worker)) = live.take() {
            let _ = worker.close().await;
        }
    }
}

impl Worker {
    async fn start(session: &Session) -> ReadResult<Self> {
        let mut cmd = tokio::process::Command::new(std::env::current_exe().map_err(|_| FAILED)?);
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        let mut child = cmd
            .current_dir(install()?)
            .arg("--sony-probe")
            .kill_on_drop(true)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                log::error!("Không chạy được tiến trình Sony SDK: {e}");
                FAILED
            })?;
        write_line(&mut child, session).await?;
        let output = tokio::io::BufReader::new(child.stdout.take().ok_or(FAILED)?);
        Ok(Self { child, output })
    }
    async fn wait_marker(&mut self, marker: &str, seconds: u64) -> ReadResult<()> {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt};
        tokio::time::timeout(Duration::from_secs(seconds), async {
            let mut output = (&mut self.output).take(65536);
            let mut line = Vec::new();
            while output
                .read_until(b'\n', &mut line)
                .await
                .map_err(|_| FAILED)?
                > 0
            {
                if line.trim_ascii() == marker.as_bytes() {
                    return Ok(());
                }
                line.clear();
            }
            Err(FAILED)
        })
        .await
        .map_err(|_| TIMEOUT)?
    }
    async fn close(mut self) -> ReadResult<&'static str> {
        drop(self.child.stdin.take());
        let status = tokio::time::timeout(Duration::from_secs(5), self.child.wait())
            .await
            .map_err(|_| TIMEOUT)?
            .map_err(|_| FAILED)?;
        match status.code() {
            Some(0) => Ok("Đã nhận thông số và đóng phiên"),
            Some(2) => Err(MISSING),
            Some(3) => Err("Sony từ chối kết nối. Kiểm tra ghép cặp hoặc xác thực SSH."),
            Some(4) => Err(TIMEOUT),
            Some(5) => Ok("Đã kết nối và đóng phiên, chưa nhận thông số"),
            _ => Err(FAILED),
        }
    }
}
async fn write_line(
    child: &mut tokio::process::Child,
    value: &impl serde::Serialize,
) -> ReadResult<()> {
    let mut input = serde_json::to_vec(value).map_err(|_| INVALID)?;
    input.push(b'\n');
    child
        .stdin
        .as_mut()
        .ok_or(FAILED)?
        .write_all(&input)
        .await
        .map_err(|_| FAILED)
}

async fn run(
    session: Session,
    action: Option<(&str, i32)>,
    owner: Option<Owner>,
    ssh: bool,
    check: impl Fn() -> Result<(), String>,
) -> ReadResult<&'static str> {
    let mut live = LIVE.try_lock().map_err(|_| "Sony SDK đang bận.")?;
    let mut worker = if let Some((key, _)) = live.as_ref() {
        if Some(key) != owner.as_ref() {
            return Err("Đóng phiên Sony đang mở trước khi đổi thiết bị hoặc panel.");
        }
        live.take().unwrap().1
    } else {
        let login = &session.login;
        if login.user.is_empty() != login.password.is_empty()
            || (ssh && login.user.is_empty())
            || login.user.len() > 128
            || login.password.len() > 256
        {
            return Err("Nhập đủ tài khoản và mật khẩu SSH Sony.");
        }
        let mut worker = Worker::start(&session).await?;
        if let Err(err) = worker.wait_marker("MC_PANEL_READY", 46).await {
            return Err(worker.close().await.err().unwrap_or(err));
        }
        worker
    };
    if let Some(action) = action {
        check().map_err(|_| "CAM hoặc card mạng đã đổi. Không gửi lệnh Sony.")?;
        write_line(&mut worker.child, &action).await?;
        worker
            .wait_marker("MC_PANEL_SENT", 5)
            .await
            .map_err(|_| super::control::UNCERTAIN)?;
        if let Some(key) = owner {
            *live = Some((key, worker));
        } else {
            worker.close().await?;
        }
        Ok(super::control::SENT)
    } else {
        worker.close().await
    }
}
static DISCONNECTED: AtomicBool = AtomicBool::new(false);
static EVENTS: OnceLock<(String, mpsc::SyncSender<u8>)> = OnceLock::new();
fn event(v: &Value, id: &str) -> Option<u8> {
    if v["type"] == "get_all_cameras" {
        return v["cameras"]
            .as_array()?
            .iter()
            .any(|item| item["id"] == id)
            .then_some(0);
    }
    if v["camera_id"] != id {
        return None;
    }
    match v["type"].as_str()? {
        "connect_result" if v["success"] == true => Some(5),
        "sdk_error" | "disconnect_result" | "connect_result" => Some(3),
        "parameters" => Some(0),
        _ => None,
    }
}
extern "C" fn receive(ptr: *const c_char) {
    let Some((id, tx)) = EVENTS.get() else { return };
    if ptr.is_null() {
        return;
    }
    // The shim owns the null-terminated UTF-8 buffer for the duration of this callback.
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    if bytes.len() <= 1024 * 1024 {
        if let Ok(v) = serde_json::from_slice(bytes) {
            if let Some(code) = event(&v, id) {
                if code == 3 {
                    DISCONNECTED.store(true, Ordering::Release);
                }
                let _ = tx.try_send(code);
            }
        }
    }
}

fn setting(model: &str, id: &str, op: &str, v: i32, host: Option<Ipv4Addr>) -> Option<Value> {
    let fx = model.starts_with("ILME-FX6");
    let mut cmd = json!({"command":"set_parameter","camera_id":id});
    match (op, v) {
        ("af", 0 | 1) => {
            let mode = if v == 1 { "AFC" } else { "MF" };
            cmd["parameter"] = format!("focus_mode_{mode}{}", if fx { "_FX6" } else { "" }).into()
        }
        ("iso", 100..=102400) if !fx => {
            cmd["parameter"] = "iso".into();
            cmd["value"] = v.into();
        }
        ("iris", 10..=220) => {
            cmd["parameter"] = "iris".into();
            cmd["value"] = (v * 10).into()
        }
        ("record", 0 | 1) if fx => {
            cmd["parameter"] = if v == 1 {
                "rec_start_FX6"
            } else {
                "rec_stop_FX6"
            }
            .into()
        }
        ("auto_iris" | "auto_wb" | "auto_gain" | "auto_shutter", 0 | 1) => {
            cmd["command"] = if v == 1 {
                "set_auto_mode"
            } else {
                "set_manual_mode"
            }
            .into();
            cmd["value"] = op.strip_prefix("auto_")?.into()
        }
        ("center", _) if model == "ILME-FR7" || model == "BRC-AM7" => {
            cmd["command"] = "ptz_home".into()
        }
        _ => return super::savonar::command(model, id, op, v, host),
    }
    Some(cmd)
}

fn panel_loop(
    input: impl std::io::BufRead,
    model: &str,
    mac: &str,
    host: Option<Ipv4Addr>,
    disconnected: impl Fn() -> bool,
    mut send: impl FnMut(Value),
) -> u8 {
    use std::io::Write;
    for line in input.lines() {
        let Ok(line) = line else { return 1 };
        let Ok((op, v)) = serde_json::from_str::<(String, i32)>(&line) else {
            return 1;
        };
        let Some(cmd) = setting(model, mac, &op, v, host) else {
            return 1;
        };
        if disconnected() {
            return 3;
        }
        send(cmd);
        if disconnected() {
            return 3;
        }
        println!("\nMC_PANEL_SENT");
        let _ = std::io::stdout().flush();
    }
    0
}

pub fn worker() -> i32 {
    use std::io::{BufRead, Read};
    let mut input = String::new();
    if std::io::stdin()
        .lock()
        .take(8192)
        .read_line(&mut input)
        .is_err()
    {
        return 1;
    }
    let Ok(session) = serde_json::from_str::<Option<Session>>(&input) else {
        return 1;
    };
    native(session).unwrap_or(1)
}

#[cfg(not(windows))]
fn native(_: Option<Session>) -> Option<i32> {
    Some(2)
}
#[cfg(windows)]
fn native(session: Option<Session>) -> Option<i32> {
    use libloading::os::windows::{
        Library, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };
    use sha2::{Digest, Sha256};
    let dir = install().ok()?.join("SonySDK");
    for (file, digest) in [
        (
            "MiddleSonyShim.dll",
            "2BD276035419E098459B8BD9E570177B0B3820E7BF3771DA3DC4892A69088433",
        ),
        (
            "Cr_Core.dll",
            "42A0CBDA57C27FA0125892C3176DBFB00C197FD711E6CDAD1B47768CF50D62C2",
        ),
    ] {
        let Ok(bytes) = std::fs::read(dir.join(file)) else {
            return Some(2);
        };
        if Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<String>()
            != digest
        {
            return Some(2);
        }
    }
    let (tx, rx) = mpsc::sync_channel(8);
    EVENTS
        .set((
            session
                .as_ref()
                .map(|s| s.login.mac.clone())
                .unwrap_or_default(),
            tx,
        ))
        .ok()?;
    // ABI of the pinned x64 4.2.0 shim. Keep it mapped until this worker exits.
    unsafe {
        let lib = Box::leak(Box::new(
            Library::load_with_flags(
                dir.join("MiddleSonyShim.dll"),
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
            .ok()?,
        ));
        let set = lib
            .get::<unsafe extern "C" fn(extern "C" fn(*const c_char))>(b"mc_sony_set_callback")
            .ok()?;
        let init = lib
            .get::<unsafe extern "C" fn() -> i32>(b"mc_sony_init")
            .ok()?;
        let handle = lib
            .get::<unsafe extern "C" fn(*const c_char)>(b"mc_sony_handle_json")
            .ok()?;
        let release = lib
            .get::<unsafe extern "C" fn() -> i32>(b"mc_sony_release")
            .ok()?;
        set(receive);
        if init() != 1 {
            return None;
        }
        let Some(session) = session else {
            release();
            return Some(0);
        };
        let Login {
            mac,
            model,
            user,
            password,
        } = session.login;
        let send = |v: Value| {
            if let Ok(s) = CString::new(v.to_string()) {
                handle(s.as_ptr())
            }
        };
        let mut cmd = json!({"command":"connect_direct","ip":session.target,"model":model,"mac":mac,"ssh":!user.is_empty()});
        if !user.is_empty() {
            cmd["user"] = user.into();
            cmd["password"] = password.into()
        }
        send(cmd);
        let mut result = rx.recv_timeout(Duration::from_secs(40)).unwrap_or(4);
        if result == 5 {
            send(json!({"command":"get_all_cameras"}));
            result = rx.recv_timeout(Duration::from_secs(3)).unwrap_or(5);
        }
        use std::io::Write;
        if result == 0 || (result == 5 && !session.panel) {
            println!("\nMC_PANEL_READY");
            let _ = std::io::stdout().flush();
            if session.panel {
                result = panel_loop(
                    std::io::stdin().lock(),
                    &model,
                    &mac,
                    session.host,
                    || DISCONNECTED.load(Ordering::Acquire),
                    |cmd| {
                        send(cmd);
                        std::thread::sleep(Duration::from_millis(500));
                    },
                );
            }
        } else if result == 5 {
            result = 4;
        }
        send(json!({"command":"disconnect","camera_id":mac}));
        release();
        Some(result.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closing_an_old_panel_cannot_cancel_a_new_connection() {
        let first = uuid::Uuid::new_v4();
        let next = uuid::Uuid::new_v4();
        let old = Pending::claim(first).unwrap();
        assert!(Pending::claim(next).is_err());
        Pending::cancel(first);
        let current = Pending::claim(next).unwrap();
        drop(old);
        assert_eq!(*CONNECTING.lock().unwrap(), Some(next));
        drop(current);
        assert!(CONNECTING.lock().unwrap().is_none());
    }
    #[test]
    fn worker_accepts_multiple_actions_until_eof_or_disconnect() {
        let input = b"[\"iris\",28]\n[\"af\",1]\n";
        let mut sent = Vec::new();
        assert_eq!(
            panel_loop(
                &input[..],
                "ILME-FX3",
                "cam",
                None,
                || false,
                |cmd| sent.push(cmd)
            ),
            0
        );
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[0]["value"], 280);
        assert_eq!(sent[1]["camera_id"], "cam");
        let lost = std::cell::Cell::new(false);
        assert_eq!(
            panel_loop(
                &input[..],
                "ILME-FX3",
                "cam",
                None,
                || lost.get(),
                |_| {
                    assert!(!lost.replace(true));
                }
            ),
            3
        );
        assert_eq!(
            panel_loop(
                &b"[\"record\",1]\n"[..],
                "ILME-FX3",
                "cam",
                None,
                || false,
                |_| panic!()
            ),
            1
        );
    }
    #[test]
    fn sony_xml_identity_and_ssh() {
        let dd = "<root><device><UDN>uuid:sony-abc-0123456789ab</UDN></device></root>";
        let xml="<scpd><X_ModelName>ILME-FX3</X_ModelName><X_FirmwareVersion>6.0</X_FirmwareVersion><X_SerialVersion>SN1</X_SerialVersion><X_SSH_Support>Enable</X_SSH_Support></scpd>";
        let (r, id, ssh) = descriptor(dd, xml).unwrap();
        assert!(ssh);
        assert_eq!(id, "01:23:45:67:89:AB");
        assert_eq!(r.model.as_deref(), Some("ILME-FX3"));
        assert_eq!(r.serial.as_deref(), Some("SN1"));
        assert_eq!(r.firmware.as_deref(), Some("6.0"));
        assert!(descriptor("<root/>", xml).is_err());
        assert!(descriptor(dd, &xml.replace("ILME-FX3", "Other")).is_err());
        assert!(descriptor(
            dd,
            &xml.replace(
                "</scpd>",
                "<X_MacAddress>00:00:00:00:00:00</X_MacAddress></scpd>"
            )
        )
        .is_err());
    }
    #[test]
    fn sdk_actions_are_model_specific() {
        assert_eq!(
            setting("ILME-FX3", "id", "iso", 800, None).unwrap()["value"],
            800
        );
        assert!(setting("ILME-FX6", "id", "iso", 800, None).is_none());
        assert!(setting("ILME-FX3", "id", "iso", 0, None).is_none());
        assert!(setting("ILME-FX3", "id", "record", 1, None).is_none());
        assert!(setting("ILME-FX6", "id", "center", 0, None).is_none());
        assert_eq!(
            setting("ILME-FX6", "id", "record", 0, None).unwrap()["parameter"],
            "rec_stop_FX6"
        );
        assert_eq!(
            setting("ILME-FR7", "id", "center", 0, None).unwrap()["command"],
            "ptz_home"
        );
        assert_eq!(
            setting("ILME-FR7", "id", "iris", 28, None).unwrap()["value"],
            280
        );
        // Savonar operations fall through to the shim command table.
        assert_eq!(
            setting("ILME-FX3", "id", "menu", 0, None).unwrap()["command"],
            "set_menu"
        );
        assert!(
            panel_loop(
                &b"[\"stream\",5004]\n"[..],
                "ILME-FX3",
                "cam",
                None,
                || false,
                |_| panic!()
            ) == 1
        );
    }
    #[test]
    fn sdk_filters_other_sessions_and_does_not_treat_ack_as_snapshot() {
        let id = "AA:BB:CC:DD:EE:FF";
        for (kind, ok, expected) in [
            ("connect_result", true, Some(5)),
            ("connect_result", false, Some(3)),
            ("parameters", true, Some(0)),
            ("disconnect_result", true, Some(3)),
        ] {
            let v = json!({"type":kind,"success":ok,"camera_id":id});
            assert_eq!(event(&v, id), expected);
            assert_eq!(event(&v, "other"), None);
        }
        let snapshot = json!({"type":"get_all_cameras","cameras":[{"id":id,"model":"ILME-FX3"}]});
        assert_eq!(event(&snapshot, id), Some(0));
        assert_eq!(event(&snapshot, "other"), None);
    }
}
