use super::{panel::Command, Studio};
use crate::Shared;
use serde::Serialize;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tokio::net::UdpSocket;

#[derive(Clone, Default, Serialize)]
pub struct Listener {
    address: Option<SocketAddr>,
    peer: Option<SocketAddr>,
    error: String,
    #[serde(skip)]
    epoch: u64,
}

#[tauri::command]
pub async fn visca_listener(
    app: AppHandle,
    address: Option<SocketAddrV4>,
    peer: Ipv4Addr,
) -> Result<(), String> {
    let socket = if let Some(addr) = address {
        let local = |ip: Ipv4Addr| ip.is_private() || ip.is_loopback() || ip.is_link_local();
        if !local(*addr.ip()) || !local(peer) {
            return Err("Chọn IPv4 nội bộ của NIC và panel".into());
        }
        Some(
            UdpSocket::bind(addr)
                .await
                .map_err(|e| format!("Không mở được UDP {addr} · {e}"))?,
        )
    } else {
        None
    };
    let epoch = {
        let state = app.state::<Shared>();
        let mut s = state.lock().unwrap();
        if !s.pro || socket.is_some() && (!s.panels[0].online || s.visca.address.is_some()) {
            return Err("Gán VISCA và đóng listener cũ trước".into());
        }
        let epoch = s.visca.epoch + 1;
        s.visca = Listener {
            epoch,
            address: socket
                .as_ref()
                .map(|u| u.local_addr())
                .transpose()
                .map_err(|e| e.to_string())?,
            ..Default::default()
        };
        s.release_device(3);
        s.panels[0].generation += 1;
        s.revision += 1;
        let _ = app.emit("studio", &*s);
        epoch
    };
    if let Some(socket) = socket {
        tauri::async_runtime::spawn(serve(app, socket, peer, epoch));
    }
    Ok(())
}

fn packet(kind: u8, seq: u32, data: &[u8]) -> Vec<u8> {
    let mut out = vec![if kind == 1 { 2 } else { 1 }, kind, 0, data.len() as u8];
    out.extend(seq.to_be_bytes());
    out.extend(data);
    out
}

fn digits(data: &mut Vec<u8>, v: i16) {
    for shift in [12, 8, 4, 0] {
        data.push(((v >> shift) & 15) as u8)
    }
}

#[derive(Default)]
struct Session {
    previous: Option<(u32, Vec<Vec<u8>>)>,
    target: Option<(u64, u64)>,
    motion: [Option<Instant>; 2],
    blocked: [bool; 2],
}

impl Session {
    fn expire(&mut self, s: &mut Studio) -> bool {
        let p = &s.panels[0];
        let target = (p.generation, s.cameras[usize::from(p.cam - 1)].session);
        let changed = self.target.replace(target).is_some_and(|old| old != target);
        let mut stopped = false;
        for i in 0..2 {
            if self.motion[i].is_some_and(|t| changed || t.elapsed() >= Duration::from_millis(800))
            {
                self.motion[i] = None;
                self.blocked[i] = true;
                stop(s, i);
                stopped = true;
            }
        }
        if stopped {
            s.visca.error = "Đã dừng · nhả cần trước khi điều khiển tiếp".into()
        }
        stopped
    }

    fn execute(&mut self, s: &mut Studio, data: &[u8]) -> Result<Vec<u8>, String> {
        let p = &s.panels[0];
        let id = p.cam;
        let generation = p.generation;
        let c = &s.cameras[usize::from(id - 1)];
        if !p.online || !c.online {
            return Err(format!("Kiểm tra phiên VISCA và CAM {id}"));
        }
        let mut result = vec![0x90, 0x50];
        let (cmd, value, axis) = match data {
            [0x81, 9, 6, 0x12, 255] => {
                digits(&mut result, c.pan);
                digits(&mut result, c.tilt);
                (Command::Enquiry, 0, None)
            }
            [0x81, 9, 4, key, 255] => {
                let value = match key {
                    0x47 => c.zoom,
                    0x44 => (c.wb as i16 - 2500) / 100,
                    0x43 => c.tint + 100,
                    _ => return Err("Enquiry không hỗ trợ".into()),
                };
                digits(&mut result, value);
                (Command::Enquiry, 0, None)
            }
            [0x81, 1, 4, key @ (3 | 4), dir @ (2 | 3), 255] => (
                if *key == 4 {
                    Command::Blue
                } else {
                    Command::Red
                },
                if *dir == 2 { 1 } else { -1 },
                None,
            ),
            [0x81, 1, 4, 7, v, 255] => {
                let speed = match v {
                    0 => 0,
                    2 => 50,
                    3 => -50,
                    0x20..=0x27 => ((*v & 7) + 1) as i8 * 12,
                    0x30..=0x37 => -(((*v & 7) + 1) as i8) * 12,
                    _ => return Err("Zoom không hợp lệ".into()),
                };
                (Command::Zoom, speed, Some(1))
            }
            [0x81, 1, 6, 1, x, y, h, v, 255] => {
                let (cmd, speed) = match (h, v) {
                    (3, 3) => (Command::Stop, 0),
                    (1 | 2, 3) if (1..=24).contains(x) => (
                        Command::Pan,
                        (*x as i16 * 100 / 24) as i8 * if *h == 1 { -1 } else { 1 },
                    ),
                    (3, 1 | 2) if (1..=20).contains(y) => {
                        (Command::Tilt, *y as i8 * 5 * if *v == 1 { 1 } else { -1 })
                    }
                    _ => return Err("Chỉ hỗ trợ một trục pan hoặc tilt mỗi lệnh".into()),
                };
                (cmd, speed, Some(0))
            }
            _ => return Err("Lệnh VISCA không hỗ trợ".into()),
        };
        if let Some(i) = axis {
            if value == 0 {
                stop(s, i);
                self.motion[i] = None;
                self.blocked[i] = false;
                s.panels[0].last = Command::Stop;
                return Ok(vec![]);
            }
            if self.blocked[i] {
                return Err("Nhả cần trước khi điều khiển tiếp".into());
            }
        }
        s.panel_input(id, false, generation, cmd, value)?;
        if let Some(i) = axis {
            self.motion[i] = Some(Instant::now())
        }
        result.push(255);
        Ok(if data[1] == 9 { result } else { vec![] })
    }

    fn receive(&mut self, s: &mut Studio, buf: &[u8]) -> Vec<Vec<u8>> {
        if buf.len() < 9 || usize::from(u16::from_be_bytes([buf[2], buf[3]])) != buf.len() - 8 {
            return vec![];
        }
        let seq = u32::from_be_bytes(buf[4..8].try_into().unwrap());
        let data = &buf[8..];
        if buf[..2] == [2, 0] && data == [1] {
            self.previous = None;
            s.release_device(3);
            self.motion = [None; 2];
            return vec![packet(1, seq, &[1])];
        }
        if !matches!(
            (buf[0], buf[1], data),
            (1, 0, [0x81, 1, .., 255]) | (1, 16, [0x81, 9, .., 255])
        ) {
            return vec![];
        }
        if let Some((old, replies)) = &self.previous {
            if seq == *old {
                return replies.clone();
            }
            if seq.wrapping_sub(*old) > i32::MAX as u32 {
                return vec![];
            }
        }
        s.visca.error.clear();
        let reply = |bytes: &[u8]| packet(17, seq, bytes);
        let replies = match self.execute(s, data) {
            Ok(d) if d.is_empty() => vec![reply(&[144, 65, 255]), reply(&[144, 81, 255])],
            Ok(d) => vec![reply(&d)],
            Err(e) => {
                s.visca.error = e;
                vec![reply(&[144, 96, 65, 255])]
            }
        };
        self.previous = Some((seq, replies.clone()));
        replies
    }
}

fn stop(s: &mut Studio, axis: usize) {
    for c in &mut s.cameras {
        if axis == 0 && c.owner == Some(3) {
            c.owner = None;
            c.speed = 0
        }
        if axis == 1 && c.zoom_owner == Some(3) {
            c.zoom_owner = None;
            c.zoom_speed = 0
        }
    }
}

async fn serve(app: AppHandle, socket: UdpSocket, peer: Ipv4Addr, epoch: u64) {
    let mut session = Session::default();
    let mut buf = [0; 65535];
    loop {
        let received =
            tokio::time::timeout(Duration::from_millis(100), socket.recv_from(&mut buf)).await;
        let mut outgoing = None;
        {
            let state = app.state::<Shared>();
            let mut s = state.lock().unwrap();
            if s.visca.epoch != epoch {
                return;
            }
            let mut changed = session.expire(&mut s);
            match received {
                Ok(Ok((n, src)))
                    if n <= 256
                        && src.ip() == peer
                        && s.visca.peer.is_none_or(|addr| addr == src) =>
                {
                    let replies = session.receive(&mut s, &buf[..n]);
                    if !replies.is_empty() {
                        s.visca.peer = Some(src);
                        s.sync_links();
                        changed = true;
                        outgoing = Some((src, replies));
                    }
                }
                Ok(Err(e)) => {
                    s.release_device(3);
                    s.visca.error = e.to_string();
                    s.visca.address = None;
                    changed = true
                }
                _ => (),
            }
            if changed {
                s.revision += 1;
                let _ = app.emit("studio", &*s);
            }
            if s.visca.address.is_none() {
                return;
            }
        }
        if let Some((src, replies)) = outgoing {
            for bytes in replies {
                let _ = socket.send_to(&bytes, src).await;
            }
        }
    }
}
