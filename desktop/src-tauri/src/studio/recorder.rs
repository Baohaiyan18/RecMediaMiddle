use super::Studio;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone, Serialize)]
pub struct Center {
    devices: BTreeMap<String, Device>,
    members: BTreeSet<String>,
    operation: u64,
    master: bool,
}
#[derive(Default, Clone, Serialize)]
struct Device {
    full: bool,
    drop_reply: bool,
    unknown: bool,
    recording: bool,
    error: Option<&'static str>,
    #[serde(skip)]
    actual: bool,
}
const MASTER: &str = "ATEM Master";
impl Studio {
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
        d.full = full;
        d.drop_reply = drop_reply;
        Ok(())
    }
    pub(super) fn query(&mut self, serial: &str) -> Result<(), String> {
        self.validate_device(serial)?;
        if !self.available(serial) {
            return Err("Recorder mất kết nối".into());
        }
        let d = self.recorders.devices.entry(serial.into()).or_default();
        d.recording = d.actual;
        d.unknown = false;
        d.error = None;
        if let Some(c) = self.cameras.iter_mut().find(|c| c.serial == serial) {
            c.recording = d.actual;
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
        if !online {
            d.error = Some("Mất kết nối");
        } else if on && d.full && !d.actual {
            d.error = Some("Media đầy");
        } else {
            d.actual = on;
            d.error = None;
            if on && d.drop_reply {
                d.unknown = true;
                d.drop_reply = false;
                d.recording = false;
                if let Some(c) = self.cameras.iter_mut().find(|c| c.serial == serial) {
                    c.recording = false;
                }
            } else {
                self.query(serial)?;
            }
        }
        Ok(())
    }
    pub(super) fn group(&mut self, on: bool, master: bool) -> Result<(), String> {
        if master && !self.lab.switcher {
            return Err("ATEM mất kết nối".into());
        }
        if on {
            if !self.recorders.members.is_empty() {
                return Err("Dừng nhóm hiện tại trước".into());
            }
            self.recorders.members = self.lab.settings.armed.clone();
            self.recorders.members.insert(MASTER.into());
        }
        let targets = self.recorders.members.clone();
        if targets.is_empty() {
            return Err("Chưa có nhóm ghi".into());
        }
        self.recorders.master = master;
        self.recorders.operation = self.revision + 1;
        for serial in targets {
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
            if !on && self.recorders.devices[&serial].error.is_none() {
                self.recorders.members.remove(&serial);
            }
        }
        Ok(())
    }
}
