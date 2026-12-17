use super::control::{UNCERTAIN, UNSUPPORTED};
use super::*;
use std::process::Stdio;
use tauri::Manager;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[derive(serde::Deserialize)]
pub(super) struct Switcher {
    pub ip: Ipv4Addr,
    input: u8,
    tint: i32,
}

impl Switcher {
    pub(super) async fn execute(
        &self,
        app: tauri::AppHandle,
        nic: Ipv4Addr,
        op: &str,
        value: i32,
        check: impl Fn() -> Result<(), String>,
    ) -> Result<String, String> {
        const DOWN: &str = "Không đọc được ATEM hoặc input. Kiểm tra Node.js, mạng và số input.";
        if !(1..=40).contains(&self.input)
            || !matches!(
                (op, value),
                ("status", 0) | ("wb", 2500..=10000) | ("focus" | "iris" | "zoom", 0..=100)
            )
            || !(-50..=50).contains(&self.tint)
        {
            return Err(UNSUPPORTED.into());
        }
        let local = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|_| DOWN)?;
        local.connect((self.ip, 9910)).map_err(|_| DOWN)?;
        if local.local_addr().map_err(|_| DOWN)?.ip() != nic {
            return Err("Windows đang định tuyến ATEM qua card khác.".into());
        }
        let dir = app.path().resource_dir().map_err(|_| DOWN)?.join("atem");
        let mut cmd = tokio::process::Command::new(crate::runtime::node());
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        let mut child = cmd
            .arg(dir.join("atem.cjs"))
            .arg(self.ip.to_string())
            .arg(self.input.to_string())
            .kill_on_drop(true)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                log::error!("Không chạy được node cho ATEM ({}): {e}", dir.display());
                DOWN
            })?;
        let mut lines = BufReader::new(child.stdout.take().ok_or(DOWN)?).lines();
        let line = lines.next_line().await.map_err(|_| DOWN)?.ok_or(DOWN)?;
        let state: serde_json::Value = serde_json::from_str(&line).map_err(|_| DOWN)?;
        if state["input"] != self.input {
            return Err(DOWN.into());
        }
        check()?;
        if op == "status" {
            let mut fields = vec![format!("ATEM · Input {}", self.input)];
            for (key, label) in [
                ("PrgI", "PGM"),
                ("PrvI", "PVW"),
                ("wb", "WB"),
                ("tint", "Tint"),
                ("iris", "Iris %"),
            ] {
                if let Some(n) = state[key].as_i64() {
                    fields.push(format!("{label} {n}"))
                }
            }
            return Ok(fields.join(" · "));
        }
        let request = serde_json::json!({"op":op,"value":value,"tint":self.tint});
        child
            .stdin
            .as_mut()
            .ok_or(DOWN)?
            .write_all(format!("{request}\n").as_bytes())
            .await
            .map_err(|_| UNCERTAIN)?;
        if lines.next_line().await.map_err(|_| UNCERTAIN)?.as_deref() != Some("ACK") {
            return Err(UNCERTAIN.into());
        }
        Ok(format!(
            "ATEM đã nhận lệnh cho input {}. Kiểm tra lại trên camera.",
            self.input
        ))
    }
}
