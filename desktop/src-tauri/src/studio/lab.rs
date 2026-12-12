use super::{Request, Studio};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Preset {
    wb: u16,
    iris: u8,
    position: [i16; 3],
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxisName {
    Pan,
    Tilt,
    Roll,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Mapping {
    pub cam: u8,
    pub deadband: u8,
    pub invert: bool,
    pub center: i8,
    pub button_slot: u8,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub swapped: bool,
    pub mappings: [Mapping; 3],
    pub slots: BTreeMap<String, Preset>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            mappings: [Mapping {
                cam: 1,
                deadband: 10,
                invert: false,
                center: 0,
                button_slot: 0,
            }; 3],
            slots: BTreeMap::new(),
            swapped: false,
        }
    }
}
#[derive(Clone, Serialize)]
pub struct Lab {
    pub switcher: bool,
    pgm: u8,
    pvw: u8,
    controllers: [bool; 3],
    generations: [u64; 3],
    pub settings: Settings,
}
impl Default for Lab {
    fn default() -> Self {
        Self {
            switcher: true,
            pgm: 1,
            pvw: 2,
            controllers: [true; 3],
            generations: [1; 3],
            settings: Settings::default(),
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    SwapBindings,
    Pair {
        endpoint: String,
        code: String,
    },
    Iris {
        value: u8,
    },
    Gimbal {
        online: bool,
    },
    Apcr {
        online: bool,
    },
    UsbSetup {
        axis: AxisName,
        limit: u8,
    },
    Controller {
        device: u8,
        online: bool,
    },
    Map {
        device: u8,
        deadband: u8,
        invert: bool,
        center: i8,
        button_slot: u8,
    },
    Axis {
        device: u8,
        generation: u64,
        value: i8,
    },
    Button {
        device: u8,
        generation: u64,
    },
    Encoder {
        device: u8,
        generation: u64,
        step: i8,
    },
    Tally {
        program: bool,
    },
    Switcher {
        online: bool,
    },
    Save {
        slot: u8,
    },
    Recall {
        slot: u8,
        shading: bool,
        position: bool,
    },
    Stop,
    Record {
        on: bool,
    },
}

fn index(device: u8) -> Result<usize, String> {
    if device < 3 {
        Ok(device as usize)
    } else {
        Err("Controller không tồn tại".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input(value: i8, generation: u64) -> Action {
        Action::Axis {
            device: 0,
            value,
            generation,
        }
    }
    #[test]
    fn mapping_disconnect_and_usb_paths() {
        let mut s = Studio::default();
        s.act(
            2,
            1,
            Action::Map {
                device: 0,
                deadband: 10,
                invert: true,
                center: 5,
                button_slot: 0,
            },
        )
        .unwrap();
        assert!(s.act(1, 1, input(50, 2)).is_err());
        s.act(2, 1, input(14, 2)).unwrap();
        assert_eq!(s.cameras[1].speed, 0);
        for axis in [AxisName::Pan, AxisName::Tilt, AxisName::Roll] {
            s.act(2, 1, Action::UsbSetup { axis, limit: 50 }).unwrap();
            s.act(2, 1, input(85, 2)).unwrap();
            assert_eq!(s.cameras[1].speed, -40);
            s.act(2, 1, input(0, 2)).unwrap();
        }
        let c = &s.cameras[1];
        assert_eq!([c.pan, c.tilt, c.roll], [-4; 3]);
        s.act(2, 1, input(85, 2)).unwrap();
        s.act(
            2,
            1,
            Action::Controller {
                device: 0,
                online: false,
            },
        )
        .unwrap();
        s.act(
            2,
            1,
            Action::Controller {
                device: 0,
                online: true,
            },
        )
        .unwrap();
        assert_eq!(s.cameras[1].speed, 0);
        assert!(s.act(2, 1, input(85, 2)).is_err());
        s.act(2, 1, input(85, 4)).unwrap();
        s.act(2, 1, Action::Gimbal { online: false }).unwrap();
        assert!(s.cameras[1].apcr_lan && s.cameras[1].online);
        assert!(s.act(2, 1, input(85, 4)).is_err());
        s.act(2, 1, Action::Gimbal { online: true }).unwrap();
        s.act(2, 1, Action::Apcr { online: false }).unwrap();
        assert!(s.act(2, 1, input(85, 4)).is_err());
    }
    #[test]
    fn recall_groups_stop_and_target_isolation() {
        let mut s = Studio::default();
        s.act(1, 1, Action::Save { slot: 1 }).unwrap();
        s.act(1, 1, input(90, 1)).unwrap();
        s.act(1, 1, input(0, 1)).unwrap();
        s.act(1, 1, Action::Iris { value: 11 }).unwrap();
        let recall = |shading, position| Action::Recall {
            slot: 1,
            shading,
            position,
        };
        assert!(s.act(2, 1, recall(true, true)).is_err());
        let r = s.act(1, 1, recall(true, false)).unwrap().unwrap();
        s.finish(r);
        assert_eq!((s.cameras[0].iris, s.cameras[0].pan), (4, 9));
        let r = s.act(1, 1, recall(false, true)).unwrap().unwrap();
        s.act(1, 1, Action::Stop).unwrap();
        s.finish(r);
        assert_eq!(s.cameras[0].pan, 9);
        let r = s.act(1, 1, recall(false, true)).unwrap().unwrap();
        s.finish(r);
        assert_eq!(s.cameras[0].pan, 0);
        s.act(1, 1, Action::Gimbal { online: false }).unwrap();
        assert!(s.act(1, 1, recall(true, true)).is_err());
        assert!(s.act(1, 1, recall(true, false)).is_ok());
    }
    #[test]
    fn switcher_loss_invalidates_inflight_commands_for_atem_only() {
        let mut s = Studio::default();
        let a = s.begin(1, 1, 3200).unwrap();
        let b = s.begin(2, 1, 4300).unwrap();
        s.act(1, 1, Action::Switcher { online: false }).unwrap();
        s.finish(a);
        s.finish(b);
        assert_eq!((s.cameras[0].wb, s.cameras[1].wb), (3200, 5600));
        assert!(!s.cameras[1].online);
        assert!(s.act(1, 1, Action::Tally { program: true }).is_err());
        s.act(1, 1, Action::Switcher { online: true }).unwrap();
        assert_eq!(s.cameras[1].session, 3);
    }
    #[test]
    fn swap_invalidates_both_sessions_and_follows_physical_switcher() {
        let mut s = Studio::default();
        let old = s.begin(1, 1, 4300).unwrap();
        s.act(1, 1, Action::SwapBindings).unwrap();
        s.finish(old);
        assert_eq!(s.cameras[0].serial, "ATEM-SIM-02");
        assert_eq!(s.cameras[1].wb, 5600);
        assert!(s.act(1, 1, Action::Iris { value: 8 }).is_err());
        s.act(2, 2, Action::Switcher { online: false }).unwrap();
        assert!(!s.cameras[0].online && s.cameras[1].online);
        let r = s.begin(2, 2, 3200).unwrap();
        s.act(2, 2, Action::Gimbal { online: false }).unwrap();
        s.finish(r);
        assert_eq!(s.cameras[1].wb, 3200);
    }
}
fn slot_key(id: u8, slot: u8) -> Result<String, String> {
    if (1..=8).contains(&slot) {
        Ok(format!("{id}/{slot}"))
    } else {
        Err("Slot ngoài miền 1–8".into())
    }
}

impl Studio {
    fn mapped_input(&self, device: u8, generation: u64, id: u8) -> Result<Mapping, String> {
        let i = index(device)?;
        let mapping = self.lab.settings.mappings[i];
        if !self.lab.controllers[i] || self.lab.generations[i] != generation || mapping.cam != id {
            return Err("Kiểm tra kết nối, phiên và mapping controller".into());
        }
        Ok(mapping)
    }
    fn release_device(&mut self, device: u8) {
        for c in &mut self.cameras {
            if c.owner == Some(device) {
                c.owner = None;
                c.speed = 0;
            }
        }
    }

    pub fn act(&mut self, id: u8, session: u64, action: Action) -> Result<Option<Request>, String> {
        self.camera(id, session)?;
        match action {
            Action::SwapBindings => {
                self.lab.settings.swapped = !self.lab.settings.swapped;
                let session = self.cameras.iter().map(|c| c.session).max().unwrap() + 1;
                self.cameras.swap(0, 1);
                for (i, c) in self.cameras.iter_mut().enumerate() {
                    c.id = (i + 1) as u8;
                    c.session = session;
                    c.pending = None;
                    c.speed = 0;
                    c.owner = None;
                }
                self.lab.pgm = 3 - self.lab.pgm;
                self.lab.pvw = 3 - self.lab.pvw;
                for epoch in &mut self.lab.generations {
                    *epoch += 1;
                }
            }
            Action::Pair { endpoint, code } => {
                let expected = self.camera(id, session)?.endpoint;
                if endpoint != expected || code != "SIM" {
                    return Err("Sai endpoint hoặc mã ghép mô phỏng".into());
                }
                self.connect(id, session, true)?;
            }
            Action::Switcher { online } => {
                if self.lab.switcher != online {
                    self.lab.switcher = online;
                    let c = self
                        .cameras
                        .iter()
                        .find(|c| c.serial == "ATEM-SIM-02")
                        .unwrap();
                    self.connect(c.id, c.session, online)?;
                }
            }
            Action::Tally { program } => {
                if !self.lab.switcher {
                    return Err("Tally cũ · ATEM mất kết nối".into());
                }
                if program {
                    self.lab.pgm = id;
                } else {
                    self.lab.pvw = id;
                }
            }
            Action::Map {
                device,
                deadband,
                invert,
                center,
                button_slot,
            } => {
                let i = index(device)?;
                if deadband > 99 {
                    return Err("Deadband phải nhỏ hơn 100".into());
                }
                if center.unsigned_abs() > 50 || button_slot > 8 {
                    return Err("Sai tâm trục hoặc slot".into());
                }
                self.release_device(device);
                self.lab.generations[i] += 1;
                self.lab.settings.mappings[i] = Mapping {
                    cam: id,
                    deadband,
                    invert,
                    center,
                    button_slot,
                };
            }
            Action::Controller { device, online } => {
                let i = index(device)?;
                if !online {
                    self.release_device(device);
                }
                if self.lab.controllers[i] != online {
                    self.lab.generations[i] += 1;
                }
                self.lab.controllers[i] = online;
            }
            other => {
                let c = &self.cameras[(id - 1) as usize];
                if !c.online {
                    return Err("CAM mất kết nối".into());
                }
                match other {
                    Action::Button { device, generation } => {
                        let mapping = self.mapped_input(device, generation, id)?;
                        let action = if mapping.button_slot == 0 {
                            Action::Stop
                        } else {
                            Action::Recall {
                                slot: mapping.button_slot,
                                shading: true,
                                position: true,
                            }
                        };
                        return self.act(id, session, action);
                    }
                    Action::Encoder {
                        device,
                        generation,
                        step,
                    } => {
                        self.mapped_input(device, generation, id)?;
                        if device == 0 || ![-1, 1].contains(&step) {
                            return Err("Encoder không hỗ trợ".into());
                        }
                        return self.act(
                            id,
                            session,
                            Action::Iris {
                                value: c.iris.saturating_add_signed(step).clamp(1, 16),
                            },
                        );
                    }
                    Action::Axis {
                        device,
                        generation,
                        value,
                    } => {
                        let mapping = self.mapped_input(device, generation, id)?;
                        if !c.gimbal || !c.apcr_lan || value.unsigned_abs() > 100 {
                            return Err("Kiểm tra gimbal, APC-R LAN và giá trị trục".into());
                        }
                        if c.owner.is_some_and(|owner| owner != device) {
                            return Err("Trục đang có người điều khiển".into());
                        }
                        if c.pending.is_some() && value != 0 {
                            return Err("CAM đang chờ phản hồi".into());
                        }
                        let adjusted =
                            (i16::from(value) - i16::from(mapping.center)).clamp(-100, 100) as i8;
                        let speed = if value == 0 || adjusted.unsigned_abs() <= mapping.deadband {
                            0
                        } else if mapping.invert {
                            -adjusted
                        } else {
                            adjusted
                        };
                        let c = self.camera(id, session)?;
                        let speed = (i16::from(speed) * i16::from(c.motion_limit) / 100) as i8;
                        c.speed = speed;
                        c.owner = (speed != 0).then_some(device);
                        // Each injected joystick sample represents 100 ms at up to 100 tenths of a degree/s.
                        let position = match c.motion_axis {
                            AxisName::Pan => &mut c.pan,
                            AxisName::Tilt => &mut c.tilt,
                            AxisName::Roll => &mut c.roll,
                        };
                        *position = (*position + i16::from(speed) / 10).clamp(-1800, 1800);
                    }
                    Action::Iris { value } => {
                        if !(c.profile.iris_min..=c.profile.iris_max).contains(&value)
                            || c.pending.is_some()
                        {
                            return Err("Kiểm tra iris và lệnh đang chờ".into());
                        }
                        self.camera(id, session)?.iris = value;
                    }
                    Action::Gimbal { online } => {
                        let c = self.camera(id, session)?;
                        c.gimbal = online;
                        if !online {
                            c.owner = None;
                            c.speed = 0;
                            if c.pending_position {
                                c.pending = None;
                            }
                        }
                    }
                    Action::UsbSetup { axis, limit } => {
                        if !(1..=100).contains(&limit) {
                            return Err("Tốc độ phải từ 1–100%".into());
                        }
                        let c = self.camera(id, session)?;
                        c.speed = 0;
                        c.owner = None;
                        c.motion_axis = axis;
                        c.motion_limit = limit;
                    }
                    Action::Apcr { online } => {
                        let c = self.camera(id, session)?;
                        c.apcr_lan = online;
                        if !online {
                            c.speed = 0;
                            c.owner = None;
                            if c.pending_position {
                                c.pending = None;
                            }
                        }
                    }
                    Action::Save { slot } => {
                        if c.pending.is_some() {
                            return Err("Chờ xác nhận trước khi lưu".into());
                        }
                        self.lab.settings.slots.insert(
                            slot_key(id, slot)?,
                            Preset {
                                wb: c.wb,
                                iris: c.iris,
                                position: [c.pan, c.tilt, c.roll],
                            },
                        );
                    }
                    Action::Recall {
                        slot,
                        shading,
                        position,
                    } => {
                        let p = *self
                            .lab
                            .settings
                            .slots
                            .get(&slot_key(id, slot)?)
                            .ok_or("Slot trống")?;
                        if (!shading && !position)
                            || (position && (!c.gimbal || !c.apcr_lan || c.owner.is_some()))
                        {
                            return Err("Nhóm recall không khả dụng".into());
                        }
                        let mut request =
                            self.begin(id, session, if shading { p.wb } else { c.wb })?;
                        request.iris = shading.then_some(p.iris);
                        request.position = position.then_some(p.position);
                        self.camera(id, session)?.pending_position = position;
                        return Ok(Some(request));
                    }
                    Action::Stop => {
                        let c = self.camera(id, session)?;
                        c.pending = None;
                        c.owner = None;
                        c.speed = 0;
                    }
                    Action::Record { on } => self.camera(id, session)?.recording = on,
                    _ => unreachable!(),
                }
            }
        }
        self.revision += 1;
        Ok(None)
    }
}
