#[path = "hyperdeck.rs"]
pub mod hyperdeck;
use super::Studio;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

const CAPACITY: Duration = Duration::from_secs(3600);

#[derive(Default, Clone, Serialize)]
pub struct Center {
    devices: BTreeMap<String, Device>,
    members: BTreeSet<String>,
    operation: u64,
    master: bool,
}
#[derive(Default, Clone, Serialize)]
struct Device {
    deck: Option<hyperdeck::Deck>,
    full: bool,
    remaining_secs: u64,
    drop_reply: bool,
    unknown: bool,
    recording: bool,
    error: Option<&'static str>,
    #[serde(skip)]
    started: Option<Instant>,
    #[serde(skip)]
    used: Duration,
}
impl Device {
    fn update(&mut self, now: Instant, cameras: &mut [super::Camera], serial: &str) {
        if let Some(start) = self.started {
            self.used = (self.used + now.duration_since(start)).min(CAPACITY);
            self.started = (self.used < CAPACITY).then_some(now);
        }
        self.remaining_secs = CAPACITY.as_secs() - self.used.as_secs();
        self.full = self.remaining_secs == 0;
        if self.full && !self.unknown {
            self.error = Some("Media đầy");
            self.recording = false;
            if let Some(c) = cameras.iter_mut().find(|c| c.serial == serial) {
                c.recording = false;
            }
        }
    }
}
pub(super) const MASTER: &str = "ATEM Master";
impl Studio {
    pub(super) fn bind_deck(
        &mut self,
        serial: String,
        address: Option<std::net::SocketAddrV4>,
        uid: String,
    ) -> Result<(), String> {
        if !matches!(serial.as_str(), "HyperDeck A" | "HyperDeck B")
            || self.recorders.members.contains(&serial)
            || self
                .recorders
                .devices
                .get(&serial)
                .is_some_and(|d| d.recording || d.busy())
        {
            return Err("Kiểm tra nhóm, trạng thái ghi và phiên HyperDeck".into());
        }
        let mut device = Device::default();
        if let Some(addr) = address {
            let deck = hyperdeck::Deck::new(addr, uid)?;
            if self.recorders.devices.iter().any(|(name, d)| {
                name != &serial && d.deck.as_ref().is_some_and(|other| deck.conflicts(other))
            }) {
                return Err("Trùng HyperDeck".into());
            }
            device.deck = Some(deck);
            device.enqueue(None)?;
        } else {
            device.remaining_secs = CAPACITY.as_secs();
        }
        self.recorders.devices.insert(serial, device);
        Ok(())
    }
    pub(super) fn recorder_connection(&mut self, serial: &str, online: bool) -> Result<(), String> {
        if online {
            return self.query(serial);
        }
        let d = self.recorders.devices.entry(serial.into()).or_default();
        d.unknown = true;
        d.update(Instant::now(), &mut self.cameras, serial);
        d.recording = false;
        if let Some(c) = self.cameras.iter_mut().find(|c| c.serial == serial) {
            c.recording = false;
        }
        Ok(())
    }
    pub(super) fn tick_recorders(&mut self, now: Instant) -> bool {
        let mut changed = false;
        for (serial, d) in &mut self.recorders.devices {
            if d.started.is_none() {
                continue;
            }
            let before = d.remaining_secs;
            d.update(now, &mut self.cameras, serial);
            changed |= before != d.remaining_secs;
        }
        changed
    }
    pub(super) fn validate_device(&self, serial: &str) -> Result<(), String> {
        if [MASTER, "ATEM Aux", "HyperDeck A", "HyperDeck B"].contains(&serial)
            || self.cameras.iter().any(|c| c.serial == serial)
        {
            Ok(())
        } else {
            Err("Recorder không tồn tại".into())
        }
    }
    fn available(&self, serial: &str) -> bool {
        (serial != MASTER || self.lab.switcher)
            && self.cameras.iter().all(|c| c.serial != serial || c.online)
    }
    pub(super) fn media(
        &mut self,
        serial: &str,
        full: bool,
        drop_reply: bool,
    ) -> Result<(), String> {
        self.validate_device(serial)?;
        let d = self.recorders.devices.entry(serial.into()).or_default();
        if d.deck.is_some() {
            return Err("Không mô phỏng media trên HyperDeck TCP".into());
        }
        if full {
            d.used = CAPACITY;
        } else if d.full {
            d.used = Duration::ZERO;
            d.error = None;
        }
        d.update(Instant::now(), &mut self.cameras, serial);
        d.drop_reply = drop_reply;
        Ok(())
    }
    pub(super) fn query(&mut self, serial: &str) -> Result<(), String> {
        self.validate_device(serial)?;
        if !self.available(serial) {
            return Err("Recorder mất kết nối".into());
        }
        let d = self.recorders.devices.entry(serial.into()).or_default();
        if d.deck.is_some() {
            return d.enqueue(None);
        }
        d.unknown = false;
        d.error = None;
        d.update(Instant::now(), &mut self.cameras, serial);
        d.recording = d.started.is_some();
        if let Some(c) = self.cameras.iter_mut().find(|c| c.serial == serial) {
            c.recording = d.recording;
        }
        Ok(())
    }
    pub(super) fn transport(&mut self, serial: &str, on: bool) -> Result<(), String> {
        self.validate_device(serial)?;
        let online = self.available(serial);
        let d = self.recorders.devices.entry(serial.into()).or_default();
        if d.unknown {
            return Err("Đọc lại transport trước khi gửi".into());
        }
        if d.deck.is_some() {
            if on && d.error.is_some() {
                return Err("Đọc lại media HyperDeck".into());
            }
            return d.enqueue(Some(on));
        }
        let now = Instant::now();
        d.update(now, &mut self.cameras, serial);
        if !online {
            d.error = Some("Mất kết nối");
        } else if !on || !d.full {
            d.started = on.then_some(now);
            d.error = None;
            if on && d.drop_reply {
                d.drop_reply = false;
                self.recorder_connection(serial, false)?;
            } else {
                self.query(serial)?;
            }
        }
        Ok(())
    }
    pub(super) fn group(&mut self, on: bool, master: bool) -> Result<(), String> {
        if master && !self.lab.settings.master_to_group {
            return Err("Đồng bộ từ Master đang tắt".into());
        }
        if master && !self.lab.switcher {
            return Err("ATEM mất kết nối".into());
        }
        if on {
            if !self.recorders.members.is_empty() {
                return Err("Dừng nhóm hiện tại trước".into());
            }
            self.recorders.members = self.lab.settings.armed.clone();
            if master || self.lab.settings.ui_to_master {
                self.recorders.members.insert(MASTER.into());
            } else {
                self.recorders.members.remove(MASTER);
            }
        }
        let targets = self.recorders.members.clone();
        if targets.is_empty() {
            return Err(if on {
                "Chưa chọn đích ghi"
            } else {
                "Chưa có nhóm ghi"
            }
            .into());
        }
        self.recorders.master = master;
        self.recorders.operation = self.revision + 1;
        for serial in targets {
            if let Some(d) = self
                .recorders
                .devices
                .get_mut(&serial)
                .filter(|d| d.deck.is_some())
            {
                if on && (d.unknown || d.error.is_some() || d.recording) {
                    self.recorders.members.remove(&serial);
                } else if !on && d.unknown {
                    if !d.busy() {
                        d.enqueue(None)?;
                    }
                } else if !on && !d.recording {
                    self.recorders.members.remove(&serial);
                } else {
                    d.enqueue(Some(on))?;
                }
                continue;
            }
            if self
                .recorders
                .devices
                .get(&serial)
                .is_some_and(|d| d.unknown)
                && (on || self.query(&serial).is_err())
            {
                continue;
            }
            self.transport(&serial, on)?;
            if !on && self.available(&serial) {
                self.recorders.members.remove(&serial);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::lab::Action;

    #[test]
    fn sync_settings_preserve_legacy_defaults_and_guard_both_directions() {
        use crate::studio::lab::Settings;
        let mut s = Studio::default();
        let mut old = serde_json::to_value(Settings::default()).unwrap();
        old.as_object_mut().unwrap().remove("ui_to_master");
        old.as_object_mut().unwrap().remove("master_to_group");
        s.lab.settings = serde_json::from_value(old).unwrap();
        assert!(s.lab.settings.ui_to_master && s.lab.settings.master_to_group);
        s.lab.settings.ui_to_master = false;
        assert!(s.group(true, false).is_err());
        s.lab.settings.armed.insert("HyperDeck B".into());
        s.group(true, false).unwrap();
        assert!(!s.recorders.devices.contains_key(MASTER));
        s.lab.settings.master_to_group = false;
        assert!(s.group(false, true).is_err());
        assert!(s.recorders.devices["HyperDeck B"].recording);
        s.group(false, false).unwrap();
        assert!(s.group(true, true).is_err());
        assert!(s.recorders.members.is_empty());
    }

    #[test]
    fn media_exhaustion_stops_only_that_camera() {
        let mut s = Studio::default();
        let serial = s.cameras[0].serial;
        s.transport(serial, true).unwrap();
        let start = s.recorders.devices[serial].started.unwrap();
        s.tick(start + CAPACITY - Duration::from_secs(1));
        assert_eq!(s.recorders.devices[serial].remaining_secs, 1);
        assert!(s.cameras[0].recording);
        s.tick(start + CAPACITY);
        assert!(!s.cameras[0].recording);
        assert_eq!(s.recorders.devices[serial].error, Some("Media đầy"));
        s.transport(serial, true).unwrap();
        assert!(!s.cameras[0].recording);
        s.media(serial, false, false).unwrap();
        s.transport(serial, true).unwrap();
        assert!(s.cameras[0].recording);
    }

    #[test]
    fn switcher_reconnect_reads_transport_without_replaying_start_or_stop() {
        let mut s = Studio::default();
        let serial = s.cameras[1].serial;
        s.lab.settings.armed.insert(serial.into());
        s.lab.settings.armed.insert("HyperDeck A".into());
        s.group(true, false).unwrap();
        s.act(1, 1, Action::Switcher { online: false }).unwrap();
        assert!(!s.cameras[1].recording);
        assert!(s.recorders.devices[MASTER].unknown);
        s.group(false, false).unwrap();
        assert_eq!(s.recorders.members.len(), 2);
        assert!(!s.recorders.devices["HyperDeck A"].recording);
        // The camera stopped independently while the switcher was unavailable.
        s.recorders.devices.get_mut(serial).unwrap().started = None;
        s.act(1, 1, Action::Switcher { online: true }).unwrap();
        assert!(!s.cameras[1].recording);
        assert!(!s.recorders.devices[serial].unknown);
        assert!(s.recorders.devices[MASTER].recording);
        s.group(false, false).unwrap();
        assert!(s.recorders.members.is_empty());
        assert!(!s.recorders.devices[MASTER].recording);
    }
}
