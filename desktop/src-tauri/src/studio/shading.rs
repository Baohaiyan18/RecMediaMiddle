use super::{Camera, Studio};
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Serialize)]
pub struct Link {
    wb: u16,
    iris: u8,
    panel_wb: Option<u16>,
    panel_iris: Option<u8>,
    updates: u64,
}
impl Link {
    pub(super) fn update(&mut self, wb: u16, iris: u8, panel_wb: Option<u16>) {
        if (self.wb, self.iris) == (wb, iris) {
            return;
        }
        if self.wb != wb {
            self.panel_wb = panel_wb;
            self.wb = wb;
        }
        if self.iris != iris {
            self.panel_iris = panel_wb.map(|_| iris);
            self.iris = iris;
        }
        self.updates += 1;
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Wb,
    Iris,
    Shutter,
}
impl Field {
    fn read(self, c: &Camera) -> u16 {
        match self {
            Self::Wb => c.wb,
            Self::Iris => c.iris.into(),
            Self::Shutter => c.shutter,
        }
    }
    fn blocked(self, c: &Camera) -> Option<&'static str> {
        if !c.online {
            Some("Mất kết nối")
        } else if c.pending.is_some() || c.cue.as_ref().is_some_and(|r| r.sequence()) {
            Some("CAM đang bận")
        } else if self == Self::Iris && c.iris_auto {
            Some("Iris khóa Auto")
        } else if c.id == 9 {
            Some("Thiếu profile sao chép")
        } else {
            None
        }
    }
}
#[derive(Clone, Serialize)]
struct Row {
    id: u8,
    serial: &'static str,
    session: u64,
    field: Field,
    before: u16,
    source: u16,
    value: u16,
    reason: Option<&'static str>,
    actual: Option<u16>,
    retry: bool,
}
#[derive(Clone, Serialize)]
pub struct Preview {
    token: u64,
    source: u8,
    session: u64,
    round: bool,
    rows: Vec<Row>,
    applied: bool,
}
impl Studio {
    pub(super) fn sync_links(&mut self) {
        for c in &mut self.cameras {
            if !self.lab.switcher {
                if c.pending_panel_wb.take().is_some() {
                    c.pending = None;
                }
                c.link = None;
            }
            if let Some(link) = &mut c.link {
                link.update(c.wb, c.iris, None);
            }
        }
    }
    pub(super) fn preview(
        &mut self,
        id: u8,
        targets: Vec<u8>,
        fields: Vec<Field>,
        round: bool,
    ) -> Result<(), String> {
        let source = &self.cameras[usize::from(id - 1)];
        if targets.is_empty() || fields.is_empty() {
            return Err("Chọn đích và trường".into());
        }
        let mut rows = vec![];
        for target in targets {
            let c = self
                .cameras
                .iter()
                .find(|c| c.id == target && target != id)
                .ok_or("Đích không hợp lệ")?;
            for &field in &fields {
                if rows
                    .iter()
                    .any(|r: &Row| r.id == target && r.field == field)
                {
                    return Err("Trùng trường hoặc đích".into());
                }
                if let Some(reason) = field.blocked(source) {
                    return Err(reason.into());
                }
                let raw = field.read(source);
                // Simulated CAM 3 accepts shutter denominators in increments of ten.
                let value = if target == 3 && field == Field::Shutter {
                    ((raw + 5) / 10 * 10).max(10)
                } else {
                    raw
                };
                let reason = field
                    .blocked(c)
                    .or((raw != value && !round).then_some("Cần cho phép làm tròn"));
                rows.push(Row {
                    id: target,
                    serial: c.serial,
                    session: c.session,
                    field,
                    before: field.read(c),
                    source: raw,
                    value,
                    reason,
                    actual: None,
                    retry: false,
                });
            }
        }
        self.copy = Some(Preview {
            source: id,
            token: self.revision + 1,
            session: source.session,
            round,
            rows,
            applied: false,
        });
        Ok(())
    }
    pub(super) fn apply_copy(
        &mut self,
        id: u8,
        token: u64,
        row: Option<usize>,
    ) -> Result<(), String> {
        let p = self
            .copy
            .as_mut()
            .filter(|p| p.source == id && p.token == token && p.applied == row.is_some())
            .ok_or("Cần xem trước lại")?;
        let source = &self.cameras[usize::from(id - 1)];
        if p.session != source.session
            || p.rows
                .iter()
                .any(|r| r.field.read(source) != r.source || r.field.blocked(source).is_some())
        {
            return Err("Nguồn đã đổi · xem trước lại".into());
        }
        if let Some(i) = row {
            if !p.rows.get(i).is_some_and(|r| r.retry) {
                return Err("Không thể thử lại".into());
            }
        }
        for (i, r) in p.rows.iter_mut().enumerate() {
            if row.is_some_and(|n| n != i) || (row.is_none() && r.reason.is_some()) {
                continue;
            }
            let c = &mut self.cameras[usize::from(r.id - 1)];
            r.reason = if c.serial != r.serial || (row.is_none() && r.session != c.session) {
                Some("Phiên đã đổi")
            } else {
                r.field.blocked(c)
            };
            r.retry = r.reason.is_some() && c.serial == r.serial;
            if r.reason.is_none() {
                match r.field {
                    Field::Wb => c.wb = r.value,
                    Field::Iris => c.iris = r.value as u8,
                    Field::Shutter => c.shutter = r.value,
                }
                r.actual = Some(r.field.read(c));
            }
        }
        p.applied = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::lab::Action;
    #[test]
    fn retry_only_failed_field_and_check_rounding() {
        let mut s = Studio::default();
        s.cameras[0].shutter = 125;
        s.cameras[0].iris = 8;
        s.preview(1, vec![3], vec![Field::Shutter], false).unwrap();
        assert!(s.copy.as_ref().unwrap().rows[0].reason.is_some());
        s.preview(1, vec![3, 4], vec![Field::Shutter, Field::Iris], true)
            .unwrap();
        let token = s.copy.as_ref().unwrap().token;
        s.connect(4, 1, false).unwrap();
        s.apply_copy(1, token, None).unwrap();
        assert_eq!(s.cameras[2].shutter, 130);
        s.connect(4, 2, true).unwrap();
        assert!(s.apply_copy(1, token, Some(0)).is_err());
        s.apply_copy(1, token, Some(2)).unwrap();
        assert_eq!((s.cameras[3].shutter, s.cameras[3].iris), (125, 4));
    }
    #[test]
    fn link_drops_stale_panel_reply_and_tally_is_independent() {
        let mut s = Studio::default();
        s.act(1, 1, Action::Link { on: true }).unwrap();
        let r = s
            .act(1, 1, Action::Panel { wb: 5651, iris: 7 })
            .unwrap()
            .unwrap();
        s.act(1, 1, Action::Switcher { online: false }).unwrap();
        s.act(1, 1, Action::Switcher { online: true }).unwrap();
        s.finish(r);
        assert_eq!(s.cameras[0].wb, 5600);
        assert!(s.cameras[0].link.is_none());
        s.act(1, 1, Action::Tally { program: true }).unwrap();
        s.act(1, 1, Action::Link { on: true }).unwrap();
        let r = s.begin(1, 1, 4500).unwrap();
        s.finish(r);
        assert_eq!(s.cameras[0].link.as_ref().unwrap().wb, 4500);
        assert!(s
            .act(1, 1, Action::Panel { wb: 4510, iris: 4 })
            .unwrap()
            .is_none());
        assert_eq!(s.cameras[0].link.as_ref().unwrap().updates, 2);
    }
}
