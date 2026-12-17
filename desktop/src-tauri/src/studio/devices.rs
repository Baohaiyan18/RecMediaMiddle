use super::{Studio, CAMERA_COUNT};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, net::Ipv4Addr};

#[derive(Clone, Serialize, Deserialize)]
pub struct Device {
    ip: Ipv4Addr,
    kind: String,
    name: String,
    hardware_id: Option<String>,
    onvif_uuid: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Registry {
    version: u64,
    devices: BTreeMap<u64, Device>,
    pub bindings: BTreeMap<u8, u64>,
    #[serde(default)]
    pub apcr_bindings: BTreeMap<u8, u64>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Change {
    Save {
        device: Option<u64>,
        ip: String,
        kind: String,
        confirmed_ip: Option<Ipv4Addr>,
        checked_serial: Option<String>,
        onvif_uuid: Option<String>,
    },
    ConfirmOnvif {
        device: u64,
        old_ip: Ipv4Addr,
        old_uuid: Option<String>,
        ip: Ipv4Addr,
        onvif_uuid: String,
        checked_serial: Option<String>,
    },
    SetSerial {
        device: u64,
        serial: String,
    },
    Bind {
        device: u64,
        cam: Option<u8>,
    },
    Remove {
        device: u64,
    },
}

impl Device {
    fn check_serial(&self, serial: Option<&str>) -> Result<(), String> {
        if self.hardware_id.is_some() && self.hardware_id.as_deref() != serial.map(str::trim) {
            return Err("Serial không khớp với camera đã lưu".into());
        }
        Ok(())
    }
}

impl Registry {
    pub fn apcr_target(&self, id: u64, version: u64) -> Result<Ipv4Addr, String> {
        self.devices
            .get(&id)
            .filter(|d| self.version == version && d.kind == "apcr")
            .map(|d| d.ip)
            .ok_or("APC-R đã thay đổi. Mở lại thiết bị.".into())
    }

    pub fn camera_target(
        &self,
        id: u64,
        version: u64,
    ) -> Result<(Ipv4Addr, String, Option<String>), String> {
        let d = self
            .devices
            .get(&id)
            .filter(|d| self.version == version && d.kind != "apcr")
            .ok_or("Camera đã thay đổi. Mở lại thiết bị.")?;
        Ok((d.ip, d.kind.clone(), d.hardware_id.clone()))
    }

    pub fn visca_target(
        &self,
        id: u64,
        version: u64,
    ) -> Result<(Ipv4Addr, Option<String>), String> {
        let device = self
            .devices
            .get(&id)
            .filter(|d| self.version == version && d.kind == "visca_ip")
            .ok_or("Camera VISCA đã thay đổi. Mở lại thiết bị.")?;
        Ok((device.ip, device.hardware_id.clone()))
    }
    fn validate(&self) -> Result<(), String> {
        #[derive(Deserialize)]
        struct Kind {
            code: String,
        }
        let types: Vec<Kind> =
            serde_json::from_str(include_str!("../../../src/camera-types.json")).unwrap();
        let mut ips = std::collections::HashSet::new();
        let mut endpoints = std::collections::HashSet::new();
        for (&id, d) in &self.devices {
            if id == 0
                || id > self.version
                || (d.kind != "apcr" && !types.iter().any(|k| k.code == d.kind))
            {
                return Err("Loại hoặc ID thiết bị không hợp lệ".into());
            }
            if let Some(value) = &d.onvif_uuid {
                if d.kind == "apcr"
                    || !uuid::Uuid::parse_str(value)
                        .is_ok_and(|id| !id.is_nil() && id.to_string() == *value)
                {
                    return Err("UUID ONVIF không hợp lệ".into());
                }
                if !endpoints.insert(value) {
                    return Err("UUID ONVIF đã tồn tại".into());
                }
            }
            if !ips.insert(d.ip) {
                return Err("IP đã tồn tại".into());
            }
        }
        let mut assigned = std::collections::HashSet::new();
        for (apcr, bindings) in [(false, &self.bindings), (true, &self.apcr_bindings)] {
            for (&cam, &device) in bindings {
                if !(1..=CAMERA_COUNT).contains(&cam)
                    || !self
                        .devices
                        .get(&device)
                        .is_some_and(|d| (d.kind == "apcr") == apcr)
                    || !assigned.insert(device)
                {
                    return Err("Liên kết CAM không hợp lệ".into());
                }
            }
        }
        Ok(())
    }

    pub(super) fn at(&self, cam: u8) -> Option<(u64, Ipv4Addr, &str, Option<&str>)> {
        let id = *self.bindings.get(&cam)?;
        let d = &self.devices[&id];
        Some((id, d.ip, &d.kind, d.onvif_uuid.as_deref()))
    }
}

impl Studio {
    pub fn change_devices(&mut self, version: u64, change: Change) -> Result<(), String> {
        let mut next = self.lab.settings.registry.clone();
        if version != next.version {
            return Err("Danh sách đã thay đổi, vui lòng mở lại".into());
        }
        next.version += 1;
        match change {
            Change::SetSerial { device, serial } => {
                let d = next
                    .devices
                    .get_mut(&device)
                    .ok_or("Không tìm thấy thiết bị")?;
                let serial = serial.trim();
                if d.kind == "apcr"
                    || serial.chars().count() > 64
                    || serial.chars().any(char::is_control)
                {
                    return Err("Serial camera không hợp lệ".into());
                }
                d.hardware_id = (!serial.is_empty()).then(|| serial.to_owned());
            }
            Change::Save {
                device,
                ip,
                kind,
                confirmed_ip,
                checked_serial,
                mut onvif_uuid,
            } => {
                let apcr = kind == "apcr";
                let ip = ip
                    .trim()
                    .parse::<Ipv4Addr>()
                    .map_err(|_| "Nhập IPv4 hợp lệ, ví dụ 192.168.10.84")?;
                let mut hardware_id = None;
                if let Some(id) = device {
                    let old = next.devices.get(&id).ok_or("Không tìm thấy thiết bị")?;
                    if (old.kind == "apcr") != apcr {
                        return Err("Không thể đổi nhóm thiết bị".into());
                    }
                    if onvif_uuid.is_some() {
                        return Err("Cần xác nhận UUID ONVIF".into());
                    }
                    if old.ip == ip {
                        onvif_uuid = old.onvif_uuid.clone();
                    } else {
                        old.check_serial(checked_serial.as_deref())?;
                        let bound = next
                            .bindings
                            .values()
                            .chain(next.apcr_bindings.values())
                            .any(|&bound| bound == id);
                        if confirmed_ip != Some(old.ip) && (bound || old.onvif_uuid.is_some()) {
                            return Err("Cần xác nhận địa chỉ IP cũ trước khi đổi IP".into());
                        }
                    }
                    hardware_id = old.hardware_id.clone();
                }
                let id = device.unwrap_or(next.version);
                next.devices.insert(
                    id,
                    Device {
                        ip,
                        kind,
                        name: if apcr {
                            format!("APC-R {id}")
                        } else {
                            format!("Camera {id}")
                        },
                        hardware_id,
                        onvif_uuid,
                    },
                );
            }
            Change::ConfirmOnvif {
                device,
                old_ip,
                old_uuid,
                ip,
                onvif_uuid,
                checked_serial,
            } => {
                let d = next
                    .devices
                    .get_mut(&device)
                    .ok_or("Không tìm thấy thiết bị")?;
                if d.ip != old_ip
                    || d.onvif_uuid != old_uuid
                    || (old_ip != ip && old_uuid.as_ref() != Some(&onvif_uuid))
                {
                    return Err("IP hoặc UUID ONVIF không khớp".into());
                }
                d.check_serial(checked_serial.as_deref())?;
                d.ip = ip;
                d.onvif_uuid = Some(onvif_uuid);
            }
            Change::Bind { device, cam } => {
                let d = next.devices.get(&device).ok_or("Không tìm thấy thiết bị")?;
                let bindings = if d.kind == "apcr" {
                    &mut next.apcr_bindings
                } else {
                    &mut next.bindings
                };
                bindings.retain(|_, id| *id != device);
                if let Some(cam) = cam {
                    bindings.insert(cam, device);
                }
            }
            Change::Remove { device } => {
                next.bindings.retain(|_, id| *id != device);
                next.apcr_bindings.retain(|_, id| *id != device);
                next.devices.remove(&device);
            }
        }
        self.install_registry(next)
    }

    pub fn install_registry(&mut self, next: Registry) -> Result<(), String> {
        next.validate()?;
        let old = std::mem::replace(&mut self.lab.settings.registry, next);
        for id in 1..=CAMERA_COUNT {
            let apcr = self.lab.settings.registry.apcr_bindings.get(&id);
            if old.apcr_bindings.get(&id) != apcr {
                let c = &mut self.cameras[usize::from(id - 1)];
                c.apcr_lan = apcr.is_none();
                c.gimbal = apcr.is_none();
                c.speed = 0;
                c.owner = None;
                if c.pending_position {
                    c.pending = None;
                }
                if c.cue.as_ref().is_some_and(|r| r.gimbal()) {
                    c.cue = None;
                }
            }
            let binding = self.lab.settings.registry.at(id);
            if old.at(id) == binding {
                continue;
            }
            let c = &mut self.cameras[usize::from(id - 1)];
            let online = binding.is_none() && (c.serial != "ATEM-SIM-02" || self.lab.switcher);
            c.feed = None;
            c.receiver = None;
            c.video = binding.is_none();
            c.pending_panel_wb = None;
            if c.online == online {
                c.session += 1;
            } else {
                let session = c.session;
                self.connect(id, session, online)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::lab::Settings;

    fn save(ip: &str, kind: &str) -> Change {
        Change::Save {
            device: None,
            ip: ip.into(),
            kind: kind.into(),
            confirmed_ip: None,
            checked_serial: None,
            onvif_uuid: None,
        }
    }

    #[test]
    fn bound_ip_change_requires_current_address_and_version() {
        for kind in ["canon", "apcr"] {
            let mut s = Studio::default();
            s.change_devices(0, save("10.0.0.1", kind)).unwrap();
            s.change_devices(
                1,
                Change::Bind {
                    device: 1,
                    cam: Some(3),
                },
            )
            .unwrap();
            let edit = |confirmed_ip| Change::Save {
                device: Some(1),
                ip: "10.0.0.2".into(),
                kind: kind.into(),
                confirmed_ip,
                checked_serial: None,
                onvif_uuid: None,
            };
            let old = "10.0.0.1".parse().unwrap();
            assert!(s.change_devices(2, edit(None)).is_err());
            assert!(s
                .change_devices(2, edit(Some(Ipv4Addr::LOCALHOST)))
                .is_err());
            assert!(s.change_devices(1, edit(Some(old))).is_err());
            assert_eq!(s.lab.settings.registry.devices[&1].ip, old);
            s.change_devices(2, edit(Some(old))).unwrap();
            let registry = &s.lab.settings.registry;
            assert_eq!(registry.devices[&1].ip.to_string(), "10.0.0.2");
            assert_eq!(
                registry.bindings.get(&3).or(registry.apcr_bindings.get(&3)),
                Some(&1)
            );
        }
    }

    #[test]
    fn unbound_uuid_requires_confirmation_before_manual_ip_change() {
        let mut s = Studio::default();
        let uuid = uuid::Uuid::new_v4().to_string();
        let old = Ipv4Addr::new(10, 0, 0, 1);
        s.change_devices(
            0,
            Change::Save {
                device: None,
                ip: old.to_string(),
                kind: "canon".into(),
                confirmed_ip: None,
                checked_serial: None,
                onvif_uuid: Some(uuid.clone()),
            },
        )
        .unwrap();
        let edit = |confirmed_ip| Change::Save {
            device: Some(1),
            ip: "10.0.0.2".into(),
            kind: "canon".into(),
            confirmed_ip,
            checked_serial: None,
            onvif_uuid: None,
        };
        assert!(s.change_devices(1, edit(None)).is_err());
        assert!(s
            .change_devices(1, edit(Some(Ipv4Addr::LOCALHOST)))
            .is_err());
        assert_eq!(
            s.lab.settings.registry.devices[&1].onvif_uuid.as_ref(),
            Some(&uuid)
        );
        s.change_devices(1, edit(Some(old))).unwrap();
        assert_eq!(s.lab.settings.registry.devices[&1].onvif_uuid, None);
    }

    #[test]
    fn confirm_onvif_checks_previous_values_and_preserves_cam() {
        let mut s = Studio::default();
        let first = "aabbccdd-1234-4123-8111-123456789abc";
        let second = "bbbbccdd-1234-4123-8111-123456789abc";
        let add = |ip: &str| Change::Save {
            device: None,
            ip: ip.into(),
            kind: "canon".into(),
            onvif_uuid: Some(first.into()),
            confirmed_ip: None,
            checked_serial: None,
        };
        s.change_devices(0, add("10.0.0.1")).unwrap();
        assert!(s.change_devices(1, add("10.0.0.2")).is_err());
        s.change_devices(
            1,
            Change::Bind {
                device: 1,
                cam: Some(3),
            },
        )
        .unwrap();
        let update = |old, new, previous: &str, uuid: &str| Change::ConfirmOnvif {
            device: 1,
            old_ip: Ipv4Addr::new(10, 0, 0, old),
            old_uuid: Some(previous.into()),
            ip: Ipv4Addr::new(10, 0, 0, new),
            onvif_uuid: uuid.into(),
            checked_serial: None,
        };
        let session = s.cameras[2].session;
        assert!(s.change_devices(1, update(1, 2, first, first)).is_err());
        assert!(s.change_devices(2, update(3, 2, first, first)).is_err());
        assert!(s.change_devices(2, update(1, 1, second, second)).is_err());
        assert!(s.change_devices(2, update(1, 2, first, second)).is_err());
        assert!(s.change_devices(2, update(1, 1, first, "bad")).is_err());
        assert_eq!(s.cameras[2].session, session);
        s.change_devices(2, update(1, 2, first, first)).unwrap();
        s.change_devices(3, update(2, 2, first, second)).unwrap();
        assert_eq!(s.cameras[2].session, session + 2);
        let loaded: Settings =
            serde_json::from_slice(&serde_json::to_vec(&s.lab.settings).unwrap()).unwrap();
        assert_eq!(
            loaded.registry.at(3),
            Some((1, Ipv4Addr::new(10, 0, 0, 2), "canon", Some(second)))
        );
        let mut manual = save("10.0.0.3", "canon");
        if let Change::Save {
            device,
            confirmed_ip,
            ..
        } = &mut manual
        {
            *device = Some(1);
            *confirmed_ip = Some(Ipv4Addr::new(10, 0, 0, 2));
        }
        s.change_devices(4, manual).unwrap();
        assert_eq!(s.lab.settings.registry.devices[&1].onvif_uuid, None);
    }

    #[test]
    fn serial_protects_manual_and_discovered_changes() {
        let mut s = Studio::default();
        let serial = |value: &str| Change::SetSerial {
            device: 1,
            serial: value.into(),
        };
        s.change_devices(0, save("10.0.0.1", "canon")).unwrap();
        assert!(s.change_devices(1, serial("A\nB")).is_err());
        assert!(s.change_devices(1, serial(&"a".repeat(65))).is_err());
        s.change_devices(1, serial(" SN-01 ")).unwrap();
        let edit = |checked_serial| Change::Save {
            device: Some(1),
            ip: "10.0.0.2".into(),
            kind: "canon".into(),
            confirmed_ip: None,
            onvif_uuid: None,
            checked_serial,
        };
        assert!(s.change_devices(2, edit(None)).is_err());
        s.change_devices(2, edit(Some("SN-01".into()))).unwrap();
        let update = |value: &str| Change::ConfirmOnvif {
            device: 1,
            old_ip: Ipv4Addr::new(10, 0, 0, 2),
            old_uuid: None,
            ip: Ipv4Addr::new(10, 0, 0, 2),
            onvif_uuid: uuid::Uuid::new_v4().to_string(),
            checked_serial: Some(value.into()),
        };
        assert!(s.change_devices(3, update("sn-01")).is_err());
        s.change_devices(3, update("SN-01")).unwrap();
        assert_eq!(
            s.lab.settings.registry.devices[&1].hardware_id.as_deref(),
            Some("SN-01")
        );
        s.change_devices(4, serial("")).unwrap();
        assert!(s.lab.settings.registry.devices[&1].hardware_id.is_none());
    }

    #[test]
    fn legacy_and_all_camera_types_round_trip() {
        let mut legacy = serde_json::to_value(Settings::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("registry");
        let mut s = Studio::default();
        s.lab.settings = serde_json::from_value(legacy).unwrap();
        let types: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../src/camera-types.json")).unwrap();
        assert_eq!(types.len(), 14);
        for (i, t) in types.iter().enumerate() {
            s.change_devices(
                i as u64,
                save(&format!("10.0.0.{}", i + 1), t["code"].as_str().unwrap()),
            )
            .unwrap();
        }
        let data = serde_json::to_vec(&s.lab.settings).unwrap();
        let loaded: Settings = serde_json::from_slice(&data).unwrap();
        loaded.registry.validate().unwrap();
        for (d, t) in loaded.registry.devices.values().zip(types) {
            assert_eq!(d.kind, t["code"]);
        }
    }

    #[test]
    fn reject_invalid_duplicate_and_stale_edits() {
        let mut s = Studio::default();
        for ip in ["", "192.168.1.999", "::1", "10.0.0.1:80"] {
            assert!(s.change_devices(0, save(ip, "canon")).is_err());
        }
        assert!(s.change_devices(0, save("10.0.0.1", "bad")).is_err());
        s.change_devices(0, save("10.0.0.1", "canon")).unwrap();
        assert!(s.change_devices(0, save("10.0.0.2", "canon")).is_err());
        assert!(s.change_devices(1, save("10.0.0.1", "sony")).is_err());
        assert!(s
            .change_devices(
                1,
                Change::Bind {
                    device: 1,
                    cam: Some(10)
                }
            )
            .is_err());
        assert_eq!(s.lab.settings.registry.devices.len(), 1);
    }

    #[test]
    fn apcr_is_independent_of_camera_and_blocks_simulated_motion() {
        use crate::studio::lab::Action;
        let mut s = Studio::default();
        let mut legacy = serde_json::to_value(Registry::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("apcr_bindings");
        s.install_registry(serde_json::from_value(legacy).unwrap())
            .unwrap();
        s.change_devices(0, save("10.0.0.1", "apcr")).unwrap();
        assert!(s.change_devices(1, save("10.0.0.1", "canon")).is_err());
        s.cameras[0].speed = 25;
        s.change_devices(
            1,
            Change::Bind {
                device: 1,
                cam: Some(1),
            },
        )
        .unwrap();
        let c = &s.cameras[0];
        assert!(c.online && !c.gimbal && !c.apcr_lan);
        assert_eq!(c.speed, 0);
        assert!(s.act(1, 1, Action::Apcr { online: true }).is_err());
        assert!(s.act(1, 1, Action::Gimbal { online: true }).is_err());
        assert!(s.act(1, 1, Action::SwapBindings).is_err());
        s.change_devices(2, save("10.0.0.2", "canon")).unwrap();
        s.change_devices(
            3,
            Change::Bind {
                device: 3,
                cam: Some(1),
            },
        )
        .unwrap();
        let session = s.cameras[0].session;
        let mut invalid = s.lab.settings.registry.clone();
        invalid.bindings.insert(1, 1);
        assert!(s.install_registry(invalid).is_err());
        s.change_devices(4, Change::Remove { device: 1 }).unwrap();
        assert_eq!(s.lab.settings.registry.bindings[&1], 3);
        assert_eq!(s.cameras[0].session, session);
        assert!(s.cameras[0].apcr_lan && s.cameras[0].gimbal);
    }

    #[test]
    fn video_requires_the_bound_ip_and_never_enables_simulated_control() {
        use crate::studio::lab::Action;
        let mut s = Studio::default();
        s.change_devices(0, save("192.0.2.4", "canon")).unwrap();
        s.change_devices(
            1,
            Change::Bind {
                device: 1,
                cam: Some(3),
            },
        )
        .unwrap();
        let session = s.cameras[2].session;
        let feed = |url: &str| Action::Feed {
            url: url.into(),
            mjpeg: false,
        };
        assert!(s.act(3, session, Action::Video { on: true }).is_err());
        assert!(s.act(3, session, feed("rtsp://192.0.2.5/live")).is_err());
        assert!(s
            .act(3, session, feed("http://user:pass@192.0.2.4/"))
            .is_err());
        s.act(3, session, feed("rtsp://192.0.2.4/live")).unwrap();
        assert!(s.cameras[2].video && !s.cameras[2].online);
        assert!(s.begin(3, session, 3200).is_err());
        s.act(3, session, feed("")).unwrap();
        assert!(!s.cameras[2].video);
        s.act(3, session, feed("http://192.0.2.4/frame")).unwrap();
        s.change_devices(2, Change::Remove { device: 1 }).unwrap();
        assert!(s.cameras[2].feed.is_none());
        assert!(s.act(3, session, feed("http://192.0.2.4/frame")).is_err());
    }
    #[test]
    fn bound_cam_stores_ip_cues_without_running_the_simulator() {
        use crate::studio::{cue::Cue, lab::Action};
        let mut s = Studio::default();
        s.change_devices(0, save("192.0.2.4", "visca_ip")).unwrap();
        s.change_devices(
            1,
            Change::Bind {
                device: 1,
                cam: Some(3),
            },
        )
        .unwrap();
        let session = s.cameras[2].session;
        let zoom = Cue::Zoom {
            reverse: true,
            seconds: 2,
            rest: 0,
            speed: 40,
        };
        s.act(3, session, Action::SaveCue { bank: 2, cue: zoom })
            .unwrap();
        assert!(matches!(s.lab.settings.cues["3/2"], Cue::Zoom { .. }));
        let bad = Cue::Shake {
            axes: [false; 4],
            amplitude: 10,
            speed: 30,
        };
        assert!(s
            .act(3, session, Action::SaveCue { bank: 1, cue: bad })
            .is_err());
        assert!(s.act(3, session, Action::StartCue { bank: 2 }).is_err());
        assert!(s.cameras[2].cue.is_none());
    }
    #[test]
    fn binding_invalidates_pending_simulator_work() {
        let mut s = Studio::default();
        let request = s.begin(3, 1, 3200).unwrap();
        s.change_devices(0, save("192.168.10.84", "canon")).unwrap();
        assert!(s.cameras[2].online);
        s.change_devices(
            1,
            Change::Bind {
                device: 1,
                cam: Some(3),
            },
        )
        .unwrap();
        s.finish(request);
        assert_eq!(s.cameras[2].wb, 5600);
        assert!(s.cameras[2].gimbal && s.cameras[1].online);
        assert!(s.connect(3, 2, true).is_err());
        assert!(s.begin(3, 2, 4000).is_err());
        s.change_devices(2, Change::Remove { device: 1 }).unwrap();
        assert!(s.begin(3, 3, 4000).is_ok());
    }
}
