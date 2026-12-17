use super::{Request, Studio};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Preset {
    pub(super) wb: u16,
    pub(super) iris: u8,
    pub(super) position: [i16; 3],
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
    #[serde(default)]
    pub master: bool,
    #[serde(default)]
    pub zoom: bool,
    #[serde(default)]
    pub operator: u8,
    pub deadband: u8,
    pub invert: bool,
    pub center: i8,
    pub button_slot: u8,
}

fn sync_enabled() -> bool {
    true
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub registry: super::devices::Registry,
    #[serde(default = "sync_enabled")]
    pub ui_to_master: bool,
    #[serde(default = "sync_enabled")]
    pub master_to_group: bool,
    #[serde(default)]
    pub swapped: bool,
    #[serde(default)]
    pub cues: BTreeMap<String, super::cue::Cue>,
    #[serde(default)]
    pub armed: std::collections::BTreeSet<String>,
    pub mappings: [Mapping; 3],
    pub slots: BTreeMap<String, Preset>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            registry: Default::default(),
            armed: Default::default(),
            ui_to_master: true,
            master_to_group: true,
            mappings: [Mapping {
                cam: 1,
                master: false,
                zoom: false,
                operator: 0,
                deadband: 10,
                invert: false,
                center: 0,
                button_slot: 0,
            }; 3],
            slots: BTreeMap::new(),
            swapped: false,
            cues: BTreeMap::new(),
        }
    }
}
#[derive(Clone, Serialize)]
pub struct Lab {
    pub switcher: bool,
    pgm: u8,
    pvw: u8,
    #[serde(skip)]
    gamepad_sample: Option<std::time::Instant>,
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
            gamepad_sample: None,
            controllers: [true; 3],
            generations: [1; 3],
            settings: Settings::default(),
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    Devices {
        version: u64,
        change: super::devices::Change,
    },
    Feed {
        url: String,
        mjpeg: bool,
    },
    GamepadAxis {
        generation: u64,
        value: i8,
    },
    PanelSession {
        xc: bool,
        online: bool,
    },
    PanelInput {
        xc: bool,
        generation: u64,
        command: super::panel::Command,
        value: i8,
    },
    BindDeck {
        serial: String,
        address: Option<std::net::SocketAddrV4>,
        uid: String,
    },
    Arm {
        serial: String,
        on: bool,
    },
    RecordSync {
        from_master: bool,
        on: bool,
    },
    Group {
        on: bool,
        master: bool,
    },
    Transport {
        serial: String,
        on: bool,
    },
    Media {
        serial: String,
        full: bool,
        drop_reply: bool,
    },
    Query {
        serial: String,
    },
    Link {
        on: bool,
    },
    Panel {
        wb: u16,
        iris: u8,
    },
    Exposure {
        auto: bool,
        shutter: u16,
    },
    Preview {
        targets: Vec<u8>,
        fields: Vec<super::shading::Field>,
        round: bool,
    },
    ApplyCopy {
        token: u64,
        row: Option<usize>,
    },
    SaveCue {
        bank: u8,
        cue: super::cue::Cue,
    },
    StartCue {
        bank: u8,
    },
    StopCue,
    Motor {
        online: bool,
    },
    Video {
        on: bool,
    },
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
        master: bool,
        zoom: bool,
        operator: u8,
        deadband: u8,
        invert: bool,
        center: i8,
        button_slot: u8,
    },
    Axis {
        device: u8,
        generation: u64,
        value: i8,
        #[serde(default)]
        takeover: bool,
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
            takeover: false,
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
                master: false,
                zoom: false,
                operator: 0,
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
    fn master_and_fixed_ownership() {
        let mut s = Studio::default();
        s.lab.settings.mappings[0].master = true;
        s.lab.settings.mappings[1].cam = 2;
        s.lab.settings.mappings[1].zoom = true;
        let axis = |device, generation, takeover| Action::Axis {
            device,
            generation,
            value: 50,
            takeover,
        };
        s.act(1, 1, input(50, 1)).unwrap();
        s.act(2, 1, axis(1, 1, false)).unwrap();
        s.act(2, 1, input(50, 1)).unwrap();
        assert_eq!(s.cameras[0].speed, 0);
        assert_eq!(s.cameras[1].owner, Some(0));
        assert_eq!(s.cameras[1].zoom_owner, Some(1));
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
        assert_eq!(s.cameras[1].zoom_speed, 50);
        assert_eq!(s.cameras[1].speed, 0);
        assert!(s.act(1, 1, input(50, 1)).is_err());
        s.act(1, 1, input(50, 3)).unwrap();
        assert!(s.act(1, 1, axis(2, 1, false)).is_err());
        assert_eq!(s.cameras[0].owner, Some(0));
        s.act(1, 1, axis(2, 1, true)).unwrap();
        assert_eq!(s.cameras[0].owner, Some(2));
        assert!(s.act(1, 1, input(50, 3)).is_err());
        s.act(2, 1, Action::Stop).unwrap();
        assert_eq!(s.cameras[1].zoom_speed, 0);
    }

    #[test]
    fn unrelated_feeds_survive_pair_swap() {
        let mut s = Studio::default();
        s.act(9, 1, Action::Tally { program: true }).unwrap();
        s.act(3, 1, Action::Video { on: false }).unwrap();
        let r = s.begin(4, 1, 3200).unwrap();
        s.act(1, 1, Action::SwapBindings).unwrap();
        s.finish(r);
        assert_eq!(s.lab.pgm, 9);
        assert!(!s.cameras[2].video && s.cameras[2].online);
        assert_eq!(s.cameras[3].wb, 3200);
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
        let mut mapping = self.lab.settings.mappings[i];
        mapping.master &= self.pro;
        if !self.lab.controllers[i]
            || self.lab.generations[i] != generation
            || (!mapping.master && mapping.cam != id)
        {
            return Err("Kiểm tra kết nối, phiên và mapping controller".into());
        }
        Ok(mapping)
    }
    pub(super) fn expire_gamepad(&mut self, now: std::time::Instant) -> bool {
        if self
            .lab
            .gamepad_sample
            .is_some_and(|t| now.duration_since(t).as_millis() >= 500)
        {
            self.release_device(0);
            self.lab.generations[0] += 1;
            return true;
        }
        false
    }
    pub(super) fn release_device(&mut self, device: u8) {
        if device == 0 {
            self.lab.gamepad_sample = None;
        }
        for c in &mut self.cameras {
            if c.zoom_owner == Some(device) {
                c.zoom_owner = None;
                c.zoom_speed = 0;
            }
            if c.owner == Some(device) {
                c.owner = None;
                c.speed = 0;
            }
        }
    }

    pub fn act(&mut self, id: u8, session: u64, action: Action) -> Result<Option<Request>, String> {
        if let Action::GamepadAxis { generation, value } = action {
            let result = self.act(
                id,
                session,
                Action::Axis {
                    device: 0,
                    generation,
                    value,
                    takeover: false,
                },
            )?;
            if value != 0 {
                self.lab.gamepad_sample = Some(std::time::Instant::now());
            }
            return Ok(result);
        }
        self.camera(id, session)?;
        if !self.pro {
            match &action {
                Action::Devices { .. }
                | Action::Feed { .. }
                | Action::Video { .. }
                | Action::SwapBindings
                | Action::Pair { .. }
                | Action::Iris { .. }
                | Action::Gimbal { .. }
                | Action::Apcr { .. }
                | Action::UsbSetup { .. }
                | Action::Controller { .. }
                | Action::Map {
                    master: false,
                    operator: 0,
                    ..
                }
                | Action::Axis {
                    takeover: false, ..
                }
                | Action::Button { .. }
                | Action::Encoder { .. }
                | Action::Tally { .. }
                | Action::Switcher { .. }
                | Action::Save { .. }
                | Action::Recall { .. }
                | Action::Stop
                | Action::Record { .. } => (),
                _ => return Err("Pro đang tắt".into()),
            }
        }
        if self.lab.settings.registry.apcr_bindings.contains_key(&id)
            && matches!(action, Action::Apcr { .. } | Action::Gimbal { .. })
        {
            return Err("Chưa hỗ trợ giao thức APC-R qua IP".into());
        }
        let bound = self.lab.settings.registry.at(id).map(|(_, ip, _, _)| ip);
        if let Some(ip) = bound {
            match &action {
                Action::Feed { url, .. } if !url.is_empty() => {
                    let source = tauri::Url::parse(url).map_err(|_| "URL không hợp lệ")?;
                    if !matches!(source.scheme(), "rtsp" | "http" | "https")
                        || source.host_str().and_then(|s| s.parse().ok()) != Some(ip)
                    {
                        return Err("Dùng URL HTTP(S) hoặc RTSP tại IP camera đã gán.".into());
                    }
                }
                Action::Video { on: true } if self.camera(id, session)?.feed.is_none() => {
                    return Err("Chọn nguồn video của camera trước.".into())
                }
                _ => (),
            }
        }
        match action {
            Action::Devices { version, change } => self.change_devices(version, change)?,
            // A bound CAM stores any cue for the IP panel; the simulated runner stays locked.
            Action::SaveCue { bank, cue } if bound.is_some() => {
                cue.validate(bank)?;
                self.lab.settings.cues.insert(format!("{id}/{bank}"), cue);
            }
            Action::PanelSession { xc, online } => {
                self.release_device(3 + u8::from(xc));
                let p = &mut self.panels[usize::from(xc)];
                p.cam = id;
                p.online = online;
                p.generation += 1;
                p.last = super::panel::Command::Stop;
            }
            Action::PanelInput {
                xc,
                generation,
                command,
                value,
            } => self.panel_input(id, xc, generation, command, value)?,
            Action::BindDeck {
                serial,
                address,
                uid,
            } => self.bind_deck(serial, address, uid)?,
            Action::Arm { serial, on } => {
                self.validate_device(&serial)?;
                if on {
                    self.lab.settings.armed.insert(serial);
                } else {
                    self.lab.settings.armed.remove(&serial);
                }
            }
            Action::RecordSync { from_master, on } => {
                if from_master {
                    self.lab.settings.master_to_group = on;
                } else {
                    self.lab.settings.ui_to_master = on;
                }
            }
            Action::Group { on, master } => self.group(on, master)?,
            Action::Transport { serial, on } => self.transport(&serial, on)?,
            Action::Media {
                serial,
                full,
                drop_reply,
            } => self.media(&serial, full, drop_reply)?,
            Action::Query { serial } => self.query(&serial)?,
            Action::Feed { url, mjpeg } => {
                let c = self.camera(id, session)?;
                let direct = !url.is_empty() && !super::video::input(&url)?.is_empty();
                c.receiver = None;
                if bound.is_some() {
                    c.video = !url.is_empty();
                }
                if url.is_empty() {
                    c.feed = None;
                } else {
                    c.feed = Some((url, !direct && mjpeg));
                }
            }
            Action::Video { on } => self.camera(id, session)?.video = on,
            Action::SwapBindings => {
                if self
                    .lab
                    .settings
                    .registry
                    .bindings
                    .keys()
                    .chain(self.lab.settings.registry.apcr_bindings.keys())
                    .any(|id| *id <= 2)
                {
                    return Err("Bỏ gán thiết bị IP trước khi đổi CAM 1 và 2".into());
                }
                self.lab.settings.swapped = !self.lab.settings.swapped;
                let session = self.cameras.iter().map(|c| c.session).max().unwrap() + 1;
                self.cameras.swap(0, 1);
                for (i, c) in self.cameras[..2].iter_mut().enumerate() {
                    c.link = None;
                    c.cue = None;
                    c.id = (i + 1) as u8;
                    c.session = session;
                    c.zoom_owner = None;
                    c.zoom_speed = 0;
                    c.pending = None;
                    c.speed = 0;
                    c.owner = None;
                }
                for tally in [&mut self.lab.pgm, &mut self.lab.pvw] {
                    if *tally <= 2 {
                        *tally = 3 - *tally;
                    }
                }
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
                    self.recorder_connection(super::recorder::MASTER, online)?;
                    let c = self
                        .cameras
                        .iter()
                        .find(|c| c.serial == "ATEM-SIM-02")
                        .unwrap();
                    if !self.lab.settings.registry.bindings.contains_key(&c.id) {
                        self.connect(c.id, c.session, online)?;
                    }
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
                master,
                zoom,
                operator,
                deadband,
                invert,
                center,
                button_slot,
            } => {
                let i = index(device)?;
                if operator > 2 {
                    return Err("Operator không hợp lệ".into());
                }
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
                    master,
                    zoom,
                    operator,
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
            Action::Axis {
                device,
                generation,
                value: 0,
                ..
            } => {
                self.mapped_input(device, generation, id)?;
                self.release_device(device);
            }
            other => {
                let c = &self.cameras[(id - 1) as usize];
                if !c.online {
                    return Err("CAM mất kết nối".into());
                }
                match other {
                    Action::Link { on } => {
                        if on && (!self.lab.switcher || c.id == 9) {
                            return Err(
                                "Cần ATEM và profile shading · generic VISCA không hỗ trợ".into()
                            );
                        }
                        let c = self.camera(id, session)?;
                        if !on && c.pending_panel_wb.take().is_some() {
                            c.pending = None;
                        }
                        c.link = on.then(super::shading::Link::default);
                    }
                    Action::Panel { wb, iris } => {
                        if c.link.is_none()
                            || !self.lab.switcher
                            || c.iris_auto
                            || !(1..=16).contains(&iris)
                            || !(2500..=10000).contains(&wb)
                        {
                            return Err("Kiểm tra Link, WB và iris manual".into());
                        }
                        let quantized = ((wb + 50) / 100) * 100;
                        if quantized == c.wb && iris == c.iris {
                            return Ok(None);
                        }
                        let mut request = self.begin(id, session, quantized)?;
                        self.camera(id, session)?.pending_panel_wb = Some(wb);
                        request.iris = Some(iris);
                        return Ok(Some(request));
                    }
                    Action::Exposure { auto, shutter } => {
                        if c.pending.is_some()
                            || c.cue.as_ref().is_some_and(|r| r.sequence())
                            || !(1..=10000).contains(&shutter)
                        {
                            return Err("Kiểm tra shutter hoặc lệnh đang chờ".into());
                        }
                        let c = self.camera(id, session)?;
                        c.iris_auto = auto;
                        c.shutter = shutter;
                    }
                    Action::Preview {
                        targets,
                        fields,
                        round,
                    } => self.preview(id, targets, fields, round)?,
                    Action::ApplyCopy { token, row } => self.apply_copy(id, token, row)?,
                    Action::SaveCue { bank, cue } => {
                        cue.validate(bank)?;
                        self.lab.settings.cues.insert(format!("{id}/{bank}"), cue);
                    }
                    Action::StartCue { bank } => self.start_cue(id, bank)?,
                    Action::StopCue => self.camera(id, session)?.cue = None,
                    Action::Motor { online } => {
                        let c = self.camera(id, session)?;
                        c.motor = online;
                        if !online {
                            c.zoom_speed = 0;
                            c.zoom_owner = None;
                            if c.cue.as_ref().is_some_and(|r| r.zoom()) {
                                c.cue = None;
                            }
                        }
                    }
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
                        takeover,
                    } => {
                        let mapping = self.mapped_input(device, generation, id)?;
                        if (mapping.zoom && !c.motor)
                            || (!mapping.zoom && (!c.gimbal || !c.apcr_lan))
                            || value.unsigned_abs() > 100
                        {
                            return Err("Kiểm tra gimbal, APC-R LAN và giá trị trục".into());
                        }
                        let owner = if mapping.zoom { c.zoom_owner } else { c.owner };
                        if c.pending.is_some() {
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
                        if !self.pro
                            && speed != 0
                            && self.cameras.iter().any(|cam| {
                                [cam.owner, cam.zoom_owner]
                                    .into_iter()
                                    .flatten()
                                    .any(|o| o != device)
                            })
                        {
                            return Err("Nhả controller đang dùng trước khi đổi thiết bị".into());
                        }
                        if speed != 0
                            && c.cue.as_ref().is_some_and(|r| {
                                if mapping.zoom {
                                    r.zoom()
                                } else {
                                    r.gimbal()
                                }
                            })
                        {
                            if !takeover {
                                return Err(format!(
                                    "CAM {id} · cue đang giữ trục, từ chối controller {}",
                                    device + 1
                                ));
                            }
                            self.camera(id, session)?.cue = None;
                        }
                        if let Some(old) = owner.filter(|o| *o != device && speed != 0 && !takeover)
                        {
                            let source = match old {
                                3 => "VISCA".to_owned(),
                                4 => "Canon XC".to_owned(),
                                _ => format!("controller {}", old + 1),
                            };
                            return Err(format!(
                                "CAM {id} · {source} đang giữ trục, từ chối controller {}",
                                device + 1
                            ));
                        }
                        self.release_device(device);
                        if speed != 0 {
                            if let Some(old) = owner.filter(|o| *o != device) {
                                // Only replace the contested axis below. A panel can hold both.
                                if old < 3 {
                                    self.lab.generations[index(old)?] += 1;
                                } else {
                                    self.panels[usize::from(old - 3)].generation += 1;
                                }
                            }
                            let c = self.camera(id, session)?;
                            if mapping.zoom {
                                c.zoom_speed = speed;
                                c.zoom_owner = Some(device);
                                c.zoom = (c.zoom + i16::from(speed) / 10).clamp(0, 1000);
                            } else {
                                let speed =
                                    (i16::from(speed) * i16::from(c.motion_limit) / 100) as i8;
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
                        }
                    }
                    Action::Iris { value } => {
                        if c.iris_auto
                            || c.cue.as_ref().is_some_and(|r| r.sequence())
                            || !(c.profile.iris_min..=c.profile.iris_max).contains(&value)
                            || c.pending.is_some()
                        {
                            return Err("Kiểm tra iris và lệnh đang chờ".into());
                        }
                        self.camera(id, session)?.iris = value;
                    }
                    Action::Gimbal { online } => {
                        let c = self.camera(id, session)?;
                        if !online && c.cue.as_ref().is_some_and(|r| r.gimbal()) {
                            c.cue = None;
                        }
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
                        if !online && c.cue.as_ref().is_some_and(|r| r.gimbal()) {
                            c.cue = None;
                        }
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
                        if (shading && c.iris_auto)
                            || (position && c.cue.as_ref().is_some_and(|r| r.gimbal()))
                            || (!shading && !position)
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
                        c.cue = None;
                        c.pending = None;
                        c.zoom_owner = None;
                        c.zoom_speed = 0;
                        c.owner = None;
                        c.speed = 0;
                    }
                    Action::Record { on } => self.transport(c.serial, on)?,
                    _ => unreachable!(),
                }
            }
        }
        self.sync_links();
        self.revision += 1;
        Ok(None)
    }
}

#[test]
fn gamepad_silence_revokes_lease() {
    let mut studio = Studio::default();
    let axis = || Action::GamepadAxis {
        generation: 1,
        value: 60,
    };
    studio.act(1, 1, axis()).unwrap();
    assert_eq!(studio.cameras[0].speed, 60);
    studio.tick(std::time::Instant::now() + std::time::Duration::from_secs(1));
    assert_eq!(studio.cameras[0].speed, 0);
    assert!(studio.act(1, 1, axis()).is_err());
}
