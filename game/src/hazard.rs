//! Room-authored obstacle cycles. One simulation tick selects both the
//! visible obstacle and its contact area, also after a save or a retry.
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum HazardKind {
    Spill,
    Steam,
    Arc,
    Tap {
        warning: u16,
        flow: u16,
        edge: u16,
        dry: u16,
        offset: u16,
    },
    Rail {
        travel: u16,
        ticks: u16,
        offset: u16,
    },
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hazard {
    pub kind: HazardKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Danger {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HazardFrame {
    Dry,
    Drip(f32),
    Active(Danger),
}

impl HazardFrame {
    pub fn contact(self) -> Option<Danger> {
        match self {
            Self::Active(bounds) => Some(bounds),
            Self::Dry | Self::Drip(_) => None,
        }
    }
}

fn phase(tick: u64, offset: u16, period: u64) -> u64 {
    // Reduce before adding so even the last tick of a long session is safe.
    (tick % period + u64::from(offset)) % period
}

impl Hazard {
    /// Check the whole route, not only the resting end of the track.
    pub(crate) fn span(self) -> Result<f32, String> {
        match self.kind {
            HazardKind::Tap {
                warning,
                flow,
                edge,
                dry,
                offset,
            } => {
                let period = [warning, flow, edge, dry]
                    .map(u64::from)
                    .iter()
                    .sum::<u64>();
                if warning < 2
                    || self.y + self.h + 44. > 270.
                    || edge == 0
                    || flow <= edge
                    || dry == 0
                    || u64::from(offset) >= period
                {
                    return Err(format!(
                        "Tap needs room for the spout, two warning drips, water reaching the floor, a dry interval and a valid offset: {self:?}"
                    ));
                }
                Ok(self.w)
            }
            HazardKind::Rail {
                travel,
                ticks,
                offset,
            } => {
                if travel == 0
                    || ticks == 0
                    || u32::from(offset) >= 2 * u32::from(ticks)
                    || f32::from(travel) / f32::from(ticks) > self.w
                {
                    return Err(format!(
                        "Rail needs a continuous sweep and an offset within its cycle: {self:?}"
                    ));
                }
                Ok(self.footprint())
            }
            _ => Ok(self.w),
        }
    }

    /// Reserve every possible position for path planning. A new enemy leg
    /// can outlast a dry phase or a reversal of the rail.
    pub(crate) fn footprint(self) -> f32 {
        self.w
            + match self.kind {
                HazardKind::Rail { travel, .. } => f32::from(travel),
                _ => 0.,
            }
    }

    /// One event per drip and one at the leading edge, never a per-frame loop.
    pub(crate) fn cue(self, tick: u64, listener: f32) -> Option<crate::GameEvent> {
        if (self.x + self.w * 0.5 - listener).abs() > 256. {
            return None;
        }
        let HazardKind::Tap {
            warning,
            flow,
            edge,
            dry,
            offset,
        } = self.kind
        else {
            return None;
        };
        let period = [warning, flow, edge, dry].map(u64::from).into_iter().sum();
        let t = phase(tick, offset, period);
        let w = u64::from(warning);
        if t == 0 || t == w.div_ceil(2) {
            Some(crate::GameEvent::Drip)
        } else if t == w {
            Some(crate::GameEvent::Pour)
        } else {
            None
        }
    }

    pub fn frame(self, tick: u64) -> HazardFrame {
        let mut b = Danger {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        };
        match self.kind {
            HazardKind::Tap {
                warning,
                flow,
                edge,
                dry,
                offset,
            } => {
                let [warning, flow, edge, dry] = [warning, flow, edge, dry].map(u64::from);
                let t = phase(tick, offset, warning + flow + edge + dry);
                if t < warning {
                    return HazardFrame::Drip(t as f32 / warning as f32);
                }
                let pouring = t - warning;
                if pouring < edge {
                    // The leading edge falls from the spout.
                    b.h *= (pouring + 1) as f32 / edge as f32;
                    b.y += self.h - b.h;
                } else if pouring >= flow {
                    // After the valve closes, the trailing edge falls too.
                    let draining = pouring - flow;
                    if draining >= edge {
                        return HazardFrame::Dry;
                    }
                    b.h *= (edge - draining) as f32 / (edge + 1) as f32;
                }
            }
            HazardKind::Rail {
                travel,
                ticks,
                offset,
            } => {
                let ticks = u64::from(ticks);
                let t = phase(tick, offset, 2 * ticks);
                b.x += f32::from(travel) * t.min(2 * ticks - t) as f32 / ticks as f32;
            }
            HazardKind::Spill | HazardKind::Steam | HazardKind::Arc => {}
        }
        HazardFrame::Active(b)
    }
}
