use serde::Serialize;
use std::collections::VecDeque;

#[derive(Clone, Serialize)]
pub struct Camera {
    id: u8,
    name: &'static str,
    model: &'static str,
    session: u64,
    online: bool,
    wb: u16,
    pending: Option<u64>,
}

#[derive(Clone, Serialize)]
pub struct Entry {
    operation: u64,
    camera: u8,
    session: u64,
    message: &'static str,
}

#[derive(Clone, Serialize)]
pub struct Studio {
    revision: u64,
    cameras: Vec<Camera>,
    log: VecDeque<Entry>,
}

#[derive(Clone, Copy)]
pub struct Request {
    id: u8,
    session: u64,
    operation: u64,
    wb: u16,
}

impl Default for Studio {
    fn default() -> Self {
        Self {
            revision: 0,
            cameras: (1..=2)
                .map(|id| Camera {
                    id,
                    name: if id == 1 { "Toàn cảnh" } else { "Cận cảnh" },
                    model: "Studio Sim",
                    session: 1,
                    online: true,
                    wb: 5600,
                    pending: None,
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
        let camera = self.camera(id, session)?;
        if camera.online != online {
            camera.online = online;
            camera.session += 1;
            camera.pending = None;
            self.revision += 1;
        }
        Ok(())
    }

    pub fn begin(&mut self, id: u8, session: u64, wb: u16) -> Result<Request, String> {
        let operation = self.revision + 1;
        let camera = self.camera(id, session)?;
        if !camera.online {
            return Err("CAM mất kết nối".into());
        }
        if camera.pending.is_some() {
            return Err("CAM đang chờ phản hồi".into());
        }
        if !(2500..=10000).contains(&wb) || wb % 100 != 0 {
            return Err("WB ngoài miền mô phỏng".into());
        }
        camera.pending = Some(operation);
        let request = Request {
            id,
            session,
            operation,
            wb,
        };
        self.record(request, "Đã gửi");
        Ok(request)
    }

    pub fn finish(&mut self, request: Request) {
        let message = match self.camera(request.id, request.session) {
            Ok(camera) if camera.pending == Some(request.operation) => {
                camera.wb = request.wb;
                camera.pending = None;
                "Đã xác nhận"
            }
            _ => "Bỏ qua phản hồi cũ",
        };
        self.record(request, message);
    }

    fn record(&mut self, request: Request, message: &'static str) {
        self.revision += 1;
        self.log.push_front(Entry {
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
        for (id, wb) in [(3, 5600), (1, 2400), (2, 5601), (2, 10100)] {
            assert!(s.begin(id, 1, wb).is_err());
        }
        assert_eq!(s.revision, 0);
        s.begin(1, 1, 2500).unwrap();
        assert!(s.begin(1, 1, 10000).is_err());
        assert_eq!(s.revision, 1);
    }
}
