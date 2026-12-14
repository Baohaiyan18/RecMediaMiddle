use super::Device;
use crate::Shared;
use serde::Serialize;
use std::net::SocketAddrV4;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

#[derive(Clone, Serialize)]
pub(super) struct Deck {
    address: SocketAddrV4,
    uid: String,
    slot: String,
    #[serde(skip)]
    queue: Option<Option<bool>>,
    busy: bool,
}

impl Deck {
    pub(super) fn new(address: SocketAddrV4, uid: String) -> Result<Self, String> {
        let ip = address.ip();
        if !(ip.is_loopback() || ip.is_private() || ip.is_link_local())
            || address.port() == 0
            || uid.trim().is_empty()
        {
            return Err("Cần IPv4 nội bộ, cổng và unique ID của HyperDeck".into());
        }
        Ok(Self {
            address,
            uid,
            slot: String::new(),
            queue: None,
            busy: false,
        })
    }
    pub(super) fn conflicts(&self, other: &Self) -> bool {
        self.address == other.address || self.uid == other.uid
    }
}

impl Device {
    pub(super) fn busy(&self) -> bool {
        self.deck.as_ref().is_some_and(|d| d.busy)
    }
    pub(super) fn enqueue(&mut self, on: Option<bool>) -> Result<(), String> {
        let deck = self.deck.as_mut().unwrap();
        if deck.busy {
            return Err("Đang đọc HyperDeck".into());
        }
        deck.queue = Some(on);
        deck.busy = true;
        self.error = None;
        self.unknown = true;
        self.recording = false;
        Ok(())
    }
}

type Connection = BufReader<TcpStream>;
type Reply = Result<String, &'static str>;

async fn message(conn: &mut Connection, command: &str, code: &str) -> Reply {
    if !command.is_empty() {
        conn.write_all(format!("{command}\r\n").as_bytes())
            .await
            .map_err(|_| "Lỗi gửi HyperDeck")?;
    }
    let mut body = String::new();
    let mut limited = conn.take(16384);
    loop {
        let mut line = String::new();
        if limited
            .read_line(&mut line)
            .await
            .map_err(|_| "Lỗi đọc HyperDeck")?
            == 0
        {
            return Err("Mất phản hồi HyperDeck");
        }
        let text = line.trim_end();
        if text.is_empty() {
            if !body.is_empty() {
                return Ok(body);
            }
            continue;
        }
        if body.is_empty() {
            if !text.starts_with(code) {
                return Err("HyperDeck từ chối hoặc sai phản hồi");
            }
            if !text.ends_with(':') {
                return Ok(text.to_owned());
            }
        }
        body.push_str(text);
        body.push('\n');
    }
}

fn field<'a>(body: &'a str, key: &str) -> Result<&'a str, &'static str> {
    body.lines()
        .find_map(|line| line.strip_prefix(key))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("Thiếu trường HyperDeck")
}

struct Reading {
    recording: bool,
    slot: String,
    seconds: u64,
    mounted: bool,
}

async fn exchange(deck: &Deck, on: Option<bool>) -> Result<Reading, &'static str> {
    let socket = TcpStream::connect(deck.address)
        .await
        .map_err(|_| "Không nối được HyperDeck")?;
    let mut conn = BufReader::new(socket);
    message(&mut conn, "", "500 ").await?;
    let identity = message(&mut conn, "device info", "204 ").await?;
    if field(&identity, "unique id:")? != deck.uid {
        return Err("Sai unique ID HyperDeck");
    }
    if let Some(start) = on {
        message(&mut conn, if start { "record" } else { "stop" }, "200 ").await?;
    }
    let info = message(&mut conn, "transport info", "208 ").await?;
    let recording = match field(&info, "status:")? {
        "record" => true,
        "preview" | "stopped" | "play" | "forward" | "rewind" | "jog" | "shuttle" => false,
        _ => return Err("Transport HyperDeck không rõ"),
    };
    let media = message(&mut conn, "slot info", "202 ").await?;
    let mounted = field(&media, "status:")? == "mounted";
    let seconds = if mounted {
        field(&media, "recording time:")?
            .parse()
            .map_err(|_| "Không đọc được thời gian ghi")?
    } else {
        0
    };
    Ok(Reading {
        recording,
        slot: field(&media, "slot id:")?.to_owned(),
        seconds,
        mounted,
    })
}

pub(crate) fn dispatch(app: &AppHandle, studio: &mut crate::studio::Studio) {
    for (serial, d) in &mut studio.recorders.devices {
        let Some(deck) = &mut d.deck else { continue };
        let Some(on) = deck.queue.take() else {
            continue;
        };
        let deck = deck.clone();
        let serial = serial.clone();
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let result = tokio::time::timeout(Duration::from_secs(4), exchange(&deck, on))
                .await
                .unwrap_or(Err("HyperDeck quá hạn · đọc lại transport"));
            let state = app.state::<Shared>();
            let mut s = state.lock().unwrap();
            // Rebinding is disabled while the request is in flight.
            let d = s.recorders.devices.get_mut(&serial).unwrap();
            let deck = d.deck.as_mut().unwrap();
            deck.busy = false;
            match result {
                Err(error) => d.error = Some(error),
                Ok(read) => {
                    d.unknown = false;
                    d.recording = read.recording;
                    deck.slot = read.slot;
                    d.remaining_secs = read.seconds;
                    d.full = read.mounted && read.seconds == 0;
                    d.error = if on.is_some_and(|expected| expected != read.recording) {
                        Some("Transport khác yêu cầu")
                    } else if !read.mounted {
                        Some("Media chưa sẵn sàng")
                    } else if d.full {
                        Some("Media đầy")
                    } else {
                        None
                    };
                    if on == Some(false) && !read.recording {
                        s.recorders.members.remove(&serial);
                    }
                }
            }
            s.revision += 1;
            let _ = app.emit("studio", &*s);
        });
    }
}
