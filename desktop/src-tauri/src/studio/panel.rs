use super::Studio;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    #[default]
    Stop,
    Pan,
    Tilt,
    Zoom,
    Blue,
    Red,
    Focus,
    Iris,
    Enquiry,
}
#[derive(Clone, Default, Serialize)]
pub struct Panel {
    pub(super) cam: u8,
    pub(super) online: bool,
    pub(super) generation: u64,
    pub(super) last: Command,
    axis: Command,
}
impl Studio {
    pub(super) fn panel_input(
        &mut self,
        id: u8,
        xc: bool,
        generation: u64,
        command: Command,
        value: i8,
    ) -> Result<(), String> {
        let index = usize::from(xc);
        let device = 3 + u8::from(xc);
        let p = &self.panels[index];
        if !p.online || p.cam != id || p.generation != generation || value.unsigned_abs() > 100 {
            return Err("Panel hoặc đích đã đổi".into());
        }
        let c = &mut self.cameras[usize::from(id - 1)];
        if !c.online {
            return Err(format!("Panel online · CAM {id} offline"));
        }
        let free = |owner: Option<u8>| owner.is_none_or(|old| old == device);
        let delta = i16::from(value) / 10;
        match command {
            Command::Stop => self.release_device(device),
            Command::Pan | Command::Tilt => {
                if !free(c.owner)
                    || !c.apcr_lan
                    || !c.gimbal
                    || c.pending_position && c.pending.is_some()
                    || c.cue.as_ref().is_some_and(|r| r.gimbal())
                {
                    return Err("Trục gimbal không khả dụng".into());
                }
                let pan = matches!(command, Command::Pan);
                self.panels[index].axis = command;
                c.speed = (i16::from(value) * i16::from(c.motion_limit) / 100) as i8;
                c.owner = (c.speed != 0).then_some(device);
                let axis = if pan { &mut c.pan } else { &mut c.tilt };
                *axis = (*axis + i16::from(c.speed) / 10).clamp(-1800, 1800);
            }
            Command::Zoom => {
                if !free(c.zoom_owner) || !c.motor || c.cue.as_ref().is_some_and(|r| r.zoom()) {
                    return Err("Zoom không khả dụng".into());
                }
                c.zoom_owner = (value != 0).then_some(device);
                c.zoom_speed = value;
                c.zoom = (c.zoom + delta).clamp(0, 1000);
            }
            Command::Enquiry => (),
            Command::Focus if xc => c.focus = (c.focus + delta).clamp(0, 1000),
            _ if c.pending.is_some() || c.cue.as_ref().is_some_and(|r| r.sequence()) => {
                return Err("CAM đang bận".into())
            }
            Command::Blue if !xc => {
                c.wb = (c.wb as i16 + i16::from(value.signum()) * 100).clamp(2500, 10000) as u16
            }
            Command::Red if !xc => c.tint = (c.tint + i16::from(value.signum())).clamp(-100, 100),
            Command::Iris if xc && !c.iris_auto => {
                c.iris = c.iris.saturating_add_signed(value.signum()).clamp(1, 16)
            }
            _ => return Err("Trường bị khóa hoặc không hỗ trợ".into()),
        }
        self.panels[index].last = command;
        Ok(())
    }
}
