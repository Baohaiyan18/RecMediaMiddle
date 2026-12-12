use super::{apply, Shared};
use crate::studio::lab::Action;
use serde::Deserialize;
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

#[derive(Default)]
pub struct Endpoint(Mutex<Option<u16>>);

#[tauri::command]
pub async fn open_companion(app: AppHandle) -> Result<u16, String> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    {
        let state = app.state::<Endpoint>();
        let mut existing = state.0.lock().unwrap();
        if let Some(port) = *existing {
            return Ok(port);
        }
        *existing = Some(port);
    }
    tauri::async_runtime::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = serve(app, socket).await;
            });
        }
        *app.state::<Endpoint>().0.lock().unwrap() = None;
    });
    Ok(port)
}

#[derive(Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
enum Message {
    Snapshot,
    Act {
        id: u8,
        session: u64,
        action: Action,
    },
}

async fn serve(app: AppHandle, socket: TcpStream) -> std::io::Result<()> {
    let (read, mut write) = socket.into_split();
    let mut reader = BufReader::new(read);
    let mut line = Vec::new();
    loop {
        line.clear();
        let mut limited = (&mut reader).take(4097);
        let bytes = tokio::time::timeout(
            Duration::from_secs(60),
            limited.read_until(b'\n', &mut line),
        )
        .await??;
        if bytes == 0 {
            return Ok(());
        }
        let invalid_frame = line.len() > 4096 || line.last() != Some(&b'\n');
        let result = if invalid_frame {
            Err("Yêu cầu cần một dòng JSON tối đa 4096 byte".to_string())
        } else {
            serde_json::from_slice::<Message>(&line)
                .map_err(|e| e.to_string())
                .and_then(|msg| match msg {
                    Message::Snapshot => Ok(app.state::<Shared>().lock().unwrap().clone()),
                    Message::Act {
                        id,
                        session,
                        action,
                    } if matches!(
                        action,
                        Action::PanelSession { .. }
                            | Action::StartCue { .. }
                            | Action::StopCue
                            | Action::Recall { .. }
                            | Action::Stop
                            | Action::Record { .. }
                    ) =>
                    {
                        apply(&app, id, session, action)
                    }
                    _ => Err("Action Companion không được hỗ trợ".into()),
                })
        };
        let reply = match result {
            Ok(studio) => serde_json::json!({"ok":true,"studio":studio}),
            Err(error) => serde_json::json!({"ok":false,"error":error}),
        };
        write.write_all(format!("{reply}\n").as_bytes()).await?;
        if invalid_frame {
            return Ok(());
        }
    }
}
