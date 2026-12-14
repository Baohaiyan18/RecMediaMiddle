use serde::Serialize;
use std::collections::VecDeque;
pub mod cue;
pub mod devices;
pub mod lab;
pub mod panel;
pub mod recorder;
pub mod rtsp;
pub mod shading;
pub mod video;
pub mod visca;

#[derive(Clone, Serialize)]
struct CameraProfile {
    wb_min: u16,
    wb_max: u16,
    wb_step: u16,
    iris_min: u8,
    iris_max: u8,
}

#[derive(Clone, Serialize)]
pub struct Camera {
    id: u8,
    name: &'static str,
    model: &'static str,
    serial: &'static str,
    endpoint: &'static str,
    profile: CameraProfile,
    session: u64,
    online: bool,
    wb: u16,
    pending: Option<u64>,
    #[serde(skip)]
    pending_position: bool,
    #[serde(skip)]
    pending_panel_wb: Option<u16>,
    iris: u8,
    gimbal: bool,
    pan: i16,
    tilt: i16,
    roll: i16,
    apcr_lan: bool,
    motion_axis: lab::AxisName,
    motion_limit: u8,
    zoom: i16,
    zoom_speed: i8,
    zoom_owner: Option<u8>,
    speed: i8,
    owner: Option<u8>,
    cue: Option<cue::Run>,
    motor: bool,
    tint: i16,
    focus: i16,
    link: Option<shading::Link>,
    iris_auto: bool,
    shutter: u16,
    recording: bool,
    video: bool,
    #[serde(skip)]
    receiver: Option<video::Receiver>,
    feed: Option<(String, bool)>,
}

#[derive(Clone, Serialize)]
pub struct Entry {
    elapsed_us: u64,
    operation: u64,
    camera: u8,
    session: u64,
    message: &'static str,
}

#[derive(Clone, Serialize)]
pub struct Studio {
    pub pro: bool,
    pub lab: lab::Lab,
    visca: visca::Listener,
    panels: [panel::Panel; 2],
    recorders: recorder::Center,
    copy: Option<shading::Preview>,
    revision: u64,
    cameras: Vec<Camera>,
    log: VecDeque<Entry>,
}

#[derive(Clone, Copy)]
pub struct Request {
    received: std::time::Instant,
    id: u8,
    session: u64,
    operation: u64,
    wb: u16,
    iris: Option<u8>,
    position: Option<[i16; 3]>,
}

pub const CAMERA_COUNT: u8 = 9;

impl Default for Studio {
    fn default() -> Self {
        Self {
            pro: true,
            lab: lab::Lab::default(),
            visca: Default::default(),
            panels: Default::default(),
            recorders: Default::default(),
            copy: None,
            revision: 0,
            cameras: (1..=CAMERA_COUNT)
                .map(|id| Camera {
                    id,
                    name: [
                        "Toàn cảnh",
                        "Cận cảnh",
                        "Trái",
                        "Phải",
                        "Sân khấu",
                        "Khán giả",
                        "Trên cao",
                        "Hậu trường",
                        "Dự phòng",
                    ][usize::from(id - 1)],
                    model: "Studio Sim",
                    profile: CameraProfile {
                        wb_min: 2500,
                        wb_max: 10000,
                        wb_step: 100,
                        iris_min: 1,
                        iris_max: 16,
                    },
                    serial: [
                        "IP-SIM-01",
                        "ATEM-SIM-02",
                        "IP-SIM-03",
                        "IP-SIM-04",
                        "IP-SIM-05",
                        "IP-SIM-06",
                        "IP-SIM-07",
                        "IP-SIM-08",
                        "IP-SIM-09",
                    ][usize::from(id - 1)],
                    endpoint: [
                        "192.0.2.11",
                        "atem-sim/2",
                        "192.0.2.13",
                        "192.0.2.14",
                        "192.0.2.15",
                        "192.0.2.16",
                        "192.0.2.17",
                        "192.0.2.18",
                        "192.0.2.19",
                    ][usize::from(id - 1)],
                    video: true,
                    receiver: None,
                    feed: None,
                    session: 1,
                    online: true,
                    wb: 5600,
                    pending: None,
                    pending_position: false,
                    pending_panel_wb: None,
                    iris: 4,
                    gimbal: true,
                    pan: 0,
                    tilt: 0,
                    roll: 0,
                    apcr_lan: true,
                    motion_axis: lab::AxisName::Pan,
                    motion_limit: 100,
                    zoom: 500,
                    zoom_speed: 0,
                    zoom_owner: None,
                    speed: 0,
                    owner: None,
                    cue: None,
                    motor: true,
                    tint: 0,
                    focus: 500,
                    link: None,
                    iris_auto: false,
                    shutter: 50,
                    recording: false,
                })
                .collect(),
            log: VecDeque::new(),
        }
    }
}

impl Studio {
    fn camera(&mut self, id: u8, session: u64) -> Result<&mut Camera, String> {
        let camera = self
            .cameras
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or("CAM không tồn tại")?;
        if camera.session != session {
            return Err("Phiên đã thay đổi".into());
        }
        Ok(camera)
    }

    pub fn connect(&mut self, id: u8, session: u64, online: bool) -> Result<(), String> {
        if online && self.lab.settings.registry.bindings.contains_key(&id) {
            return Err("Chưa hỗ trợ giao thức".into());
        }
        let switcher = self.lab.switcher;
        let camera = self.camera(id, session)?;
        if online && camera.serial == "ATEM-SIM-02" && !switcher {
            return Err("ATEM mất kết nối".into());
        }
        if camera.online != online {
            camera.cue = None;
            camera.link = None;
            camera.online = online;
            camera.session += 1;
            camera.pending = None;
            camera.zoom_speed = 0;
            camera.zoom_owner = None;
            camera.speed = 0;
            camera.owner = None;
            let serial = camera.serial;
            self.recorder_connection(serial, online)?;
            self.revision += 1;
        }
        Ok(())
    }

    pub fn begin(&mut self, id: u8, session: u64, wb: u16) -> Result<Request, String> {
        self.begin_at(id, session, wb, std::time::Instant::now())
    }

    pub fn begin_at(
        &mut self,
        id: u8,
        session: u64,
        wb: u16,
        received: std::time::Instant,
    ) -> Result<Request, String> {
        let operation = self.revision + 1;
        let camera = self.camera(id, session)?;
        if !camera.online {
            return Err("CAM mất kết nối".into());
        }
        if camera.pending.is_some() || camera.cue.as_ref().is_some_and(|r| r.sequence()) {
            return Err("CAM đang chờ phản hồi".into());
        }
        let profile = &camera.profile;
        if !(profile.wb_min..=profile.wb_max).contains(&wb)
            || (wb - profile.wb_min) % profile.wb_step != 0
        {
            return Err("WB ngoài miền mô phỏng".into());
        }
        camera.pending = Some(operation);
        camera.pending_panel_wb = None;
        camera.pending_position = false;
        let request = Request {
            received,
            id,
            session,
            operation,
            wb,
            iris: None,
            position: None,
        };
        self.record(request, "Đã gửi");
        Ok(request)
    }

    pub fn finish(&mut self, request: Request) {
        let message = match self.camera(request.id, request.session) {
            Ok(camera) if camera.pending == Some(request.operation) => {
                camera.wb = request.wb;
                if let Some(iris) = request.iris {
                    camera.iris = iris;
                }
                if let Some(position) = request.position {
                    if camera.gimbal && camera.apcr_lan {
                        [camera.pan, camera.tilt, camera.roll] = position;
                    }
                }
                camera.pending = None;
                if let (Some(link), Some(wb)) = (&mut camera.link, camera.pending_panel_wb.take()) {
                    link.update(camera.wb, camera.iris, Some(wb));
                }
                "Đã xác nhận"
            }
            _ => "Bỏ qua phản hồi cũ",
        };
        self.sync_links();
        self.record(request, message);
    }

    fn record(&mut self, request: Request, message: &'static str) {
        self.revision += 1;
        self.log.push_front(Entry {
            elapsed_us: request.received.elapsed().as_micros() as u64,
            operation: request.operation,
            camera: request.id,
            session: request.session,
            message,
        });
        self.log.truncate(50);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_in_reverse_order_keep_their_targets() {
        let mut s = Studio::default();
        let a = s.begin(1, 1, 3200).unwrap();
        let b = s.begin(2, 1, 6500).unwrap();
        s.finish(b);
        s.finish(a);
        assert_eq!((s.cameras[0].wb, s.cameras[1].wb), (3200, 6500));
        assert_eq!(s.log[0].operation, a.operation);
    }

    #[test]
    fn stale_and_duplicate_replies_cannot_clear_new_work() {
        let mut s = Studio::default();
        let old = s.begin(1, 1, 3200).unwrap();
        s.connect(1, 1, false).unwrap();
        assert!(s.begin(1, 2, 3200).is_err());
        s.connect(1, 2, true).unwrap();
        assert!(s.begin(1, 1, 3200).is_err());
        let new = s.begin(1, 3, 6500).unwrap();
        s.finish(old);
        assert_eq!(s.cameras[0].pending, Some(new.operation));
        assert_eq!(s.cameras[0].wb, 5600);
        s.finish(new);
        let next = s.begin(1, 3, 4300).unwrap();
        s.finish(new);
        assert_eq!(s.cameras[0].pending, Some(next.operation));
        assert_eq!(s.log[0].message, "Bỏ qua phản hồi cũ");
    }

    #[test]
    fn invalid_commands_leave_state_unchanged() {
        let mut s = Studio::default();
        for (id, wb) in [(10, 5600), (1, 2400), (2, 5601), (2, 10100)] {
            assert!(s.begin(id, 1, wb).is_err());
        }
        assert_eq!(s.revision, 0);
        s.begin(1, 1, 2500).unwrap();
        assert!(s.begin(1, 1, 10000).is_err());
        assert_eq!(s.revision, 1);
    }
}
