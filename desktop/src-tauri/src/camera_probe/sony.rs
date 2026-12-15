use super::*;
use serde_json::{json, Value};
use std::{
    ffi::{c_char, CStr, CString},
    path::PathBuf,
    process::Stdio,
    sync::{mpsc, OnceLock},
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
    action: Option<(String, i32)>,
}

pub(super) async fn operate(
    local: Ipv4Addr,
    target: Ipv4Addr,
    expected: Option<&str>,
    login: Option<Login>,
    action: Option<(&str, i32)>,
    check: impl Fn() -> Result<(), String>,
) -> Result<Report, String> {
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
            if login.user.is_empty() != login.password.is_empty()
                || (ssh && login.user.is_empty())
                || login.user.len() > 128
                || login.password.len() > 256
            {
                return Err("Nhập đủ tài khoản và mật khẩu SSH Sony.".into());
            }
            check()?;
            if let Some((op, v)) = action {
                setting(&login.model, &login.mac, op, v).ok_or(super::control::UNSUPPORTED)?;
            }
            let outcome = run(
                Session {
                    target,
                    login,
                    action: action.map(|(k, v)| (k.to_owned(), v)),
                },
                check,
            )
            .await?;
            r.values.push(("Sony SDK", outcome.into()));
        }
        return Ok(r);
    }
    Err(error.into())
}

fn install() -> ReadResult<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(MISSING)?)
        .join("Programs/Middle Control");
    if !base.join("CrAdapter/Cr_PTP_IP.dll").is_file() {
        return Err(MISSING);
    }
    Ok(base)
}

// Keep native SDK callbacks and shutdown isolated from the desktop. No secrets in argv or logs.
async fn run(session: Session, check: impl Fn() -> Result<(), String>) -> ReadResult<&'static str> {
    let mut cmd = tokio::process::Command::new(std::env::current_exe().map_err(|_| FAILED)?);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let mut child = cmd
        .current_dir(install()?)
        .arg("--sony-probe")
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(if session.action.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| FAILED)?;
    let input = serde_json::to_vec(&session).map_err(|_| INVALID)?;
    let mut pipe = child.stdin.take().ok_or(FAILED)?;
    pipe.write_all(&input).await.map_err(|_| FAILED)?;
    pipe.write_all(b"\n").await.map_err(|_| FAILED)?;
    if session.action.is_some() {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
        let mut output = BufReader::new(child.stdout.as_mut().ok_or(FAILED)?.take(65536));
        let ready = async {
            let mut line = String::new();
            while output.read_line(&mut line).await.is_ok_and(|n| n > 0) {
                if line.trim() == "MC_PANEL_READY" {
                    return true;
                }
                line.clear()
            }
            false
        };
        if tokio::time::timeout(Duration::from_secs(44), ready)
            .await
            .map_err(|_| TIMEOUT)?
        {
            check().map_err(|_| "CAM đã đổi. Không gửi lệnh Sony.")?;
            pipe.write_all(b"Y").await.map_err(|_| FAILED)?;
        }
    }
    drop(pipe);
    let status = tokio::time::timeout(Duration::from_secs(48), child.wait())
        .await
        .map_err(|_| TIMEOUT)?
        .map_err(|_| FAILED)?;
    match status.code() {
        Some(6) => Ok(super::control::SENT),
        Some(0) if session.action.is_some() => Err(super::control::UNCERTAIN),
        Some(0) => Ok("Đã nhận thông số và đóng phiên"),
        Some(2) => Err(MISSING),
        Some(3) => Err("Sony từ chối kết nối. Kiểm tra ghép cặp hoặc xác thực SSH."),
        Some(4) => Err(TIMEOUT),
        Some(5) => Ok("Đã kết nối và đóng phiên, chưa nhận thông số"),
        _ => Err(FAILED),
    }
}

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
        "sdk_error" | "connect_result" => Some(3),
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
                let _ = tx.try_send(code);
            }
        }
    }
}

fn setting(model: &str, id: &str, op: &str, v: i32) -> Option<Value> {
    let fx = model.starts_with("ILME-FX6");
    let mut cmd = json!({"command":"set_parameter","camera_id":id});
    match (op, v) {
        ("af", 0 | 1) => {
            let mode = if v == 1 { "AFC" } else { "MF" };
            cmd["parameter"] = format!("focus_mode_{mode}{}", if fx { "_FX6" } else { "" }).into()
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
        _ => return None,
    }
    Some(cmd)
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
        if let Some((op, v)) = session.action {
            if result == 0 {
                use std::io::{Read, Write};
                println!("\nMC_PANEL_READY");
                let _ = std::io::stdout().flush();
                let mut permit = [0];
                if std::io::stdin().read_exact(&mut permit).is_ok() && permit == *b"Y" {
                    if let Some(cmd) = setting(&model, &mac, &op, v) {
                        send(cmd);
                        std::thread::sleep(Duration::from_millis(500));
                        result = if rx.try_iter().any(|code| code == 3) {
                            3
                        } else {
                            6
                        };
                    }
                }
            } else if result == 5 {
                result = 4
            }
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
        assert!(setting("ILME-FX3", "id", "record", 1).is_none());
        assert!(setting("ILME-FX6", "id", "center", 0).is_none());
        assert_eq!(
            setting("ILME-FX6", "id", "record", 0).unwrap()["parameter"],
            "rec_stop_FX6"
        );
        assert_eq!(
            setting("ILME-FR7", "id", "center", 0).unwrap()["command"],
            "ptz_home"
        );
        assert_eq!(setting("ILME-FR7", "id", "iris", 28).unwrap()["value"], 280);
    }
    #[test]
    fn sdk_filters_other_sessions_and_does_not_treat_ack_as_snapshot() {
        let id = "AA:BB:CC:DD:EE:FF";
        for (kind, ok, expected) in [
            ("connect_result", true, Some(5)),
            ("connect_result", false, Some(3)),
            ("parameters", true, Some(0)),
            ("disconnect_result", true, None),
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
