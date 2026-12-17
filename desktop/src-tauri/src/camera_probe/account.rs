//! Only the backend can load a panel password. The UI supplies a username, never a vault key.
use super::*;
use windows_sys::Win32::Security::Credentials::*;

fn key(kind: &str, addr: Ipv4Addr, device: u64, user: &str) -> ReadResult<Vec<u16>> {
    if user.trim().is_empty() || user.len() > 128 || user.chars().any(char::is_control) {
        return Err("Nhập tên tài khoản hợp lệ.");
    }
    use sha2::Digest;
    let digest: String = sha2::Sha256::digest(user.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(format!("RecMediaMiddle/{kind}/{addr}/{device}/{digest}\0")
        .encode_utf16()
        .collect())
}

pub(super) fn account(
    kind: &str,
    addr: Ipv4Addr,
    device: u64,
    user: &str,
    password: &str,
    action: &str,
) -> ReadResult<String> {
    let mut target = key(kind, addr, device, user)?;
    let error = "Không truy cập được tài khoản trong Windows Credential Manager.";
    match action {
        "remember" => {
            if password.is_empty() || password.len() > 256 || password.contains('\0') {
                return Err("Nhập mật khẩu hợp lệ.");
            }
            let mut name: Vec<u16> = user.encode_utf16().chain(Some(0)).collect();
            let mut bytes = password.as_bytes().to_vec();
            let cred = CREDENTIALW {
                Type: CRED_TYPE_GENERIC,
                TargetName: target.as_mut_ptr(),
                Persist: CRED_PERSIST_LOCAL_MACHINE,
                UserName: name.as_mut_ptr(),
                CredentialBlobSize: bytes.len() as u32,
                CredentialBlob: bytes.as_mut_ptr(),
                ..Default::default()
            };
            // Buffers live through the synchronous Windows call.
            let ok = unsafe { CredWriteW(&cred, 0) };
            bytes.fill(0);
            if ok == 0 {
                return Err(error);
            }
            Ok("Đã lưu vào Windows Credential Manager.".into())
        }
        "forget" => {
            if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
                return Err(error);
            }
            Ok("Đã xóa mật khẩu đã lưu.".into())
        }
        "load" => {
            let mut ptr = std::ptr::null_mut();
            if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut ptr) } == 0 {
                return Err(error);
            }
            // Copy only a bounded, valid UTF-8 blob before releasing the system allocation.
            unsafe {
                let cred = &*ptr;
                let result = if !cred.CredentialBlob.is_null()
                    && (1..=256).contains(&cred.CredentialBlobSize)
                {
                    let data = std::slice::from_raw_parts(
                        cred.CredentialBlob,
                        cred.CredentialBlobSize as usize,
                    );
                    std::str::from_utf8(data)
                        .map(String::from)
                        .map_err(|_| error)
                } else {
                    Err(error)
                };
                CredFree(ptr.cast());
                result
            }
        }
        _ => Err(control::UNSUPPORTED),
    }
}

#[test]
fn scopes_accounts_by_camera_ip_user_and_driver() {
    let id = |kind, ip, user| key(kind, Ipv4Addr::new(192, 0, 2, ip), 1, user).unwrap();
    let original = id("sony", 1, "operator");
    assert_ne!(original, id("sony", 2, "operator"));
    assert_ne!(original, id("sony", 1, "Operator"));
    assert_ne!(original, id("telycam", 1, "operator"));
    assert!(key("sony", Ipv4Addr::LOCALHOST, 1, "").is_err());
}
