use super::{lab::Preset, Studio};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Cue {
    Sequence {
        slots: Vec<u8>,
        hold: u8,
        speed: u8,
    },
    Zoom {
        reverse: bool,
        seconds: u8,
        rest: u8,
        speed: u8,
    },
    Shake {
        axes: [bool; 4],
        amplitude: u8,
        speed: u8,
    },
}
impl Cue {
    pub fn validate(&self, bank: u8) -> Result<(), String> {
        let (speed, valid) = match self {
            Self::Sequence { slots, hold, speed } => (
                speed,
                !slots.is_empty()
                    && slots.len() <= 64
                    && slots.iter().all(|s| (1..=8).contains(s))
                    && *hold <= 60,
            ),
            Self::Zoom {
                seconds,
                rest,
                speed,
                ..
            } => (speed, (1..=60).contains(seconds) && *rest <= 60),
            Self::Shake {
                axes,
                amplitude,
                speed,
            } => (speed, axes.contains(&true) && (1..=100).contains(amplitude)),
        };
        if !(1..=7).contains(&bank) || !valid || !(1..=100).contains(speed) {
            return Err("Kiểm tra bank, slot, trục, thời gian và tốc độ cue".into());
        }
        Ok(())
    }
}
#[derive(Clone, Serialize)]
pub struct Run {
    bank: u8,
    cue: Cue,
    step: usize,
    remaining_ms: u64,
    resting: bool,
    #[serde(skip)]
    start: Instant,
    #[serde(skip)]
    origin: [i16; 4],
    #[serde(skip)]
    presets: Vec<Preset>,
}
impl Run {
    pub fn sequence(&self) -> bool {
        matches!(self.cue, Cue::Sequence { .. })
    }
    pub fn zoom(&self) -> bool {
        matches!(
            self.cue,
            Cue::Zoom { .. }
                | Cue::Shake {
                    axes: [_, _, _, true],
                    ..
                }
        )
    }
    pub fn gimbal(&self) -> bool {
        !matches!(self.cue, Cue::Zoom { .. })
    }
}
impl Studio {
    pub(super) fn start_cue(&mut self, id: u8, bank: u8) -> Result<(), String> {
        let settings = &self.lab.settings;
        let cue = settings
            .cues
            .get(&format!("{id}/{bank}"))
            .ok_or("Bank trống")?
            .clone();
        cue.validate(bank)?;
        let mut presets = vec![];
        if let Cue::Sequence { slots, .. } = &cue {
            if self.cameras[usize::from(id - 1)].iris_auto {
                return Err("Iris khóa Auto".into());
            }
            for slot in slots {
                presets.push(
                    *settings
                        .slots
                        .get(&format!("{id}/{slot}"))
                        .ok_or_else(|| format!("Slot {slot} trống"))?,
                );
            }
        }
        let c = &mut self.cameras[usize::from(id - 1)];
        let run = Run {
            bank,
            cue,
            step: 1,
            remaining_ms: 0,
            resting: false,
            start: Instant::now(),
            origin: [c.pan, c.tilt, c.roll, c.zoom],
            presets,
        };
        if c.pending.is_some() || c.cue.is_some() {
            return Err("CAM đang bận".into());
        }
        if run.gimbal() && (!c.apcr_lan || !c.gimbal) {
            return Err("Cần APC-R và gimbal".into());
        }
        if run.zoom() && !c.motor {
            return Err("Cần zoom motor".into());
        }
        if (run.zoom() && c.zoom_owner.is_some()) || (run.gimbal() && c.owner.is_some()) {
            return Err("Controller đang giữ trục".into());
        }
        c.cue = Some(run);
        Ok(())
    }
    pub fn tick(&mut self, now: Instant) -> bool {
        let mut changed = self.tick_recorders(now);
        changed |= self.expire_gamepad(now);
        for c in &mut self.cameras {
            if c.receiver
                .as_ref()
                .is_some_and(|r| !c.video || now.duration_since(r.last_view).as_secs() >= 2)
            {
                c.receiver = None;
            }
            let Some(run) = &mut c.cue else { continue };
            changed = true;
            let ms = now.duration_since(run.start).as_millis() as u64;
            match &run.cue {
                Cue::Sequence { hold, speed, .. } => {
                    let travel = 100000 / u64::from(*speed);
                    let cycle = travel + 1000 * u64::from(*hold);
                    let i = (ms / cycle) as usize % run.presets.len();
                    let phase = ms % cycle;
                    let to = run.presets[i];
                    let from = if ms < cycle {
                        [run.origin[0], run.origin[1], run.origin[2]]
                    } else {
                        run.presets[(i + run.presets.len() - 1) % run.presets.len()].position
                    };
                    [c.pan, c.tilt, c.roll] = std::array::from_fn(|j| {
                        (i64::from(from[j])
                            + (i64::from(to.position[j]) - i64::from(from[j]))
                                * phase.min(travel) as i64
                                / travel as i64) as i16
                    });
                    c.iris = to.iris;
                    c.wb = to.wb;
                    run.step = i + 1;
                    run.resting = phase >= travel;
                    run.remaining_ms = if run.resting {
                        cycle - phase
                    } else {
                        travel - phase
                    };
                }
                Cue::Zoom {
                    seconds,
                    rest,
                    speed,
                    reverse,
                } => {
                    let travel = u64::from(*seconds) * 500;
                    let cycle = travel + u64::from(*rest) * 1000;
                    let phase = ms % cycle;
                    let elapsed = phase.min(travel);
                    let back = ms / cycle % 2 == 1;
                    let distance = (travel * u64::from(*speed) / 1000).min(1000) as i16;
                    let start = run.origin[3];
                    let end = if *reverse {
                        (start - distance).max(0)
                    } else {
                        (start + distance).min(1000)
                    };
                    let delta = i64::from(end - start)
                        * (if back { travel - elapsed } else { elapsed }) as i64
                        / travel as i64;
                    c.zoom = start + delta as i16;
                    run.resting = phase >= travel;
                    run.step = 1 + usize::from(back);
                    run.remaining_ms = if run.resting {
                        cycle - phase
                    } else {
                        travel - phase
                    };
                }
                Cue::Shake {
                    axes,
                    amplitude,
                    speed,
                } => {
                    let period = 20000 / u64::from(*speed);
                    run.remaining_ms = period - ms % period;
                    for (j, out) in [&mut c.pan, &mut c.tilt, &mut c.roll, &mut c.zoom]
                        .into_iter()
                        .enumerate()
                    {
                        if axes[j] {
                            let wave = (std::f64::consts::TAU * ms as f64 / period as f64
                                + j as f64)
                                .sin();
                            let v = run.origin[j] + (wave * f64::from(*amplitude)).round() as i16;
                            *out = if j == 3 {
                                v.clamp(0, 1000)
                            } else {
                                v.clamp(-1800, 1800)
                            };
                        }
                    }
                }
            }
        }
        if changed {
            self.sync_links();
            self.revision += 1;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::lab::Action;
    use std::time::Duration;

    #[test]
    fn sequence_stops_mid_transition_while_zoom_continues() {
        let mut s = Studio::default();
        s.cameras[0].pan = 100;
        s.act(1, 1, Action::Save { slot: 1 }).unwrap();
        s.cameras[0].pan = 0;
        s.act(1, 1, Action::Save { slot: 2 }).unwrap();
        s.act(
            1,
            1,
            Action::SaveCue {
                bank: 7,
                cue: Cue::Sequence {
                    slots: vec![1, 2],
                    hold: 0,
                    speed: 100,
                },
            },
        )
        .unwrap();
        s.act(
            2,
            1,
            Action::SaveCue {
                bank: 1,
                cue: Cue::Zoom {
                    seconds: 10,
                    reverse: false,
                    speed: 100,
                    rest: 1,
                },
            },
        )
        .unwrap();
        s.start_cue(1, 7).unwrap();
        s.start_cue(2, 1).unwrap();
        let start = s.cameras[0].cue.as_ref().unwrap().start;
        s.tick(start + Duration::from_millis(1500));
        assert_eq!(s.cameras[0].pan, 50);
        let zoom = s.cameras[1].zoom;
        s.act(1, 1, Action::StopCue).unwrap();
        s.tick(start + Duration::from_secs(3));
        assert_eq!(s.cameras[0].pan, 50);
        assert!(s.cameras[1].zoom > zoom);
        s.connect(2, 1, false).unwrap();
        s.connect(2, 2, true).unwrap();
        assert!(!s.tick(start + Duration::from_secs(4)));
    }
    #[test]
    fn shake_requires_apcr_and_releases_on_takeover() {
        let mut s = Studio::default();
        let cue = Cue::Shake {
            axes: [true, false, false, false],
            amplitude: 20,
            speed: 50,
        };
        assert!(cue.validate(8).is_err());
        s.act(1, 1, Action::SaveCue { bank: 1, cue }).unwrap();
        s.act(1, 1, Action::Apcr { online: false }).unwrap();
        assert!(s.start_cue(1, 1).is_err());
        s.act(1, 1, Action::Apcr { online: true }).unwrap();
        s.start_cue(1, 1).unwrap();
        let start = s.cameras[0].cue.as_ref().unwrap().start;
        s.tick(start + Duration::from_millis(100));
        assert_eq!((s.cameras[0].pan, s.cameras[0].tilt), (20, 0));
        s.act(
            1,
            1,
            Action::Axis {
                device: 0,
                generation: 1,
                value: 50,
                takeover: true,
            },
        )
        .unwrap();
        assert!(!s.tick(start + Duration::from_millis(300)));
        assert_eq!(s.cameras[0].pan, 25);
    }
}
