use super::*;
use crate::control_io::MidiMessage;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MidiMode {
    Unipolar,
    Bipolar,
    Gate,
    Toggle,
    Relative,
    Offset,
    SignMagnitude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MidiKind {
    Cc,
    Note,
    PitchBend,
    ChannelPressure,
    PolyPressure,
}
impl MidiKind {
    pub fn max_value(&self) -> u16 {
        if *self == Self::PitchBend { 16383 } else { 127 }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiModifier {
    pub source: Option<String>,
    pub channel: u8,
    pub kind: MidiKind,
    pub number: u8,
}

pub fn unity_percent() -> u16 {
    100
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiMapping {
    #[serde(default = "unity_percent")]
    pub sensitivity: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifier: Option<MidiModifier>,
    pub source: Option<String>,
    pub channel: Option<u8>,
    pub kind: MidiKind,
    pub number: u8,
    pub mode: MidiMode,
    pub invert: bool,
    pub pickup: bool,
    pub input: [u16; 2],
}

pub fn no_mappings(m: &[Option<MidiMapping>; 2]) -> bool {
    m.iter().all(Option::is_none)
}

impl ControlBinding {
    pub fn midi_axes(&self) -> usize {
        if self.target != ControlTarget::Parameter {
            return 0;
        }
        match self.widget {
            WidgetKind::XYPad => 2,
            WidgetKind::Label
            | WidgetKind::Meter
            | WidgetKind::Files
            | WidgetKind::VideoPreview => 0,
            _ => 1,
        }
    }
}

impl MidiMapping {
    pub(crate) fn matches_input(&self, channel: u8, device: Option<&str>) -> bool {
        self.channel.is_none_or(|v| v == channel)
            && self.source.as_deref().is_none_or(|s| Some(s) == device)
    }
    pub(crate) fn gain(&self) -> f32 {
        f32::from(self.sensitivity) / 100.
    }

    pub(crate) fn detents(&self, raw: u16) -> Option<i32> {
        if self.kind != MidiKind::Cc || raw > 127 {
            return None;
        }
        let v = raw as i32;
        let delta = match self.mode {
            MidiMode::Offset => v - 64,
            MidiMode::SignMagnitude => {
                if v >= 64 {
                    64 - v
                } else {
                    v
                }
            }
            MidiMode::Relative => match v {
                64 => 0,
                65.. => v - 128,
                _ => v,
            },
            _ => return None,
        };
        Some(if self.invert { -delta } else { delta })
    }
    pub fn valid(&self) -> bool {
        (1..=10000).contains(&self.sensitivity)
            && self.modifier.as_ref().is_none_or(|m| {
                matches!(m.kind, MidiKind::Note | MidiKind::Cc)
                    && m.channel < 16
                    && m.number < 128
                    && m.source.as_ref().is_none_or(|s| s.len() <= 1024)
            })
            && self.channel.is_none_or(|v| v < 16)
            && self.number < 128
            && self.input[0] < self.input[1]
            && self.input[1] <= self.kind.max_value()
            && (self.number == 0
                || !matches!(self.kind, MidiKind::PitchBend | MidiKind::ChannelPressure))
            && self.source.as_ref().is_none_or(|s| s.len() <= 1024)
    }
    pub(crate) fn parts(message: MidiMessage) -> (MidiKind, u8, u16) {
        match message {
            MidiMessage::Cc { controller, value } => (MidiKind::Cc, controller, value.into()),
            MidiMessage::Note { note, velocity } => (MidiKind::Note, note, velocity.into()),
            MidiMessage::PitchBend(v) => (MidiKind::PitchBend, 0, v),
            MidiMessage::ChannelPressure(v) => (MidiKind::ChannelPressure, 0, v.into()),
            MidiMessage::PolyPressure { note, value } => {
                (MidiKind::PolyPressure, note, value.into())
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct MidiState {
    last: Option<f32>,
    last_output: Option<f32>,
}
impl MidiState {
    pub fn apply(
        &mut self,
        map: &MidiMapping,
        raw: u16,
        current: f32,
        [lo, hi]: [f32; 2],
    ) -> Option<f32> {
        use MidiMode::*;
        let [a, b] = map.input.map(f32::from);
        let x = (raw as f32).clamp(a, b);
        let mut t = (x - a) / (b - a);
        let mid = ((a + b) * 0.5).round();
        if map.mode == Bipolar && mid < b {
            t = if x <= mid {
                0.5 * (x - a) / (mid - a)
            } else {
                0.5 + 0.5 * (x - mid) / (b - mid)
            };
        }
        if map.invert {
            t = 1. - t;
        }
        let previous = self.last.replace(t);
        match map.mode {
            Gate | Toggle => {
                let down = if map.kind == MidiKind::Note {
                    raw != 0
                } else {
                    x >= (a + b) * 0.5
                };
                let on = down ^ map.invert;
                let was_on = previous.is_some_and(|v| v >= 0.5);
                self.last = Some(f32::from(on));
                if map.mode == Gate {
                    return Some(if on { hi } else { lo });
                }
                return (on && !was_on).then_some(if current > (lo + hi) * 0.5 { lo } else { hi });
            }
            Relative | Offset | SignMagnitude => {
                let delta = map.detents(raw)?;
                return (delta != 0).then(|| {
                    (current + delta as f32 * map.gain() * (hi - lo) / (b - a)).clamp(lo, hi)
                });
            }
            _ => {}
        }
        let center = if lo < 0. && hi > 0. {
            0.
        } else {
            (lo + hi) * 0.5
        };
        let value = if map.mode != Bipolar {
            lo + t * (hi - lo)
        } else if t <= 0.5 {
            lo + 2. * t * (center - lo)
        } else {
            center + (2. * t - 1.) * (hi - center)
        };
        if map.pickup && self.last_output != Some(current) {
            let target = if map.mode != Bipolar {
                (current - lo) / (hi - lo)
            } else if current < center {
                0.5 * (current - lo) / (center - lo)
            } else {
                0.5 + 0.5 * (current - center) / (hi - center)
            };
            if (t - target).abs() > 0.51 / (b - a)
                && previous.is_none_or(|p| (p - target) * (t - target) > 0.)
            {
                return None;
            }
        }
        self.last_output = Some(value);
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn center_edges_pickup_and_encoder_deltas() {
        let mut m = MidiMapping {
            sensitivity: 100,
            modifier: None,
            source: None,
            channel: None,
            number: 1,
            kind: MidiKind::Cc,
            input: [0, 127],
            invert: false,
            pickup: false,
            mode: MidiMode::Bipolar,
        };
        let mut state = MidiState::default();
        for (raw, want) in [(0, -2.), (64, 0.), (127, 1.)] {
            assert_eq!(state.apply(&m, raw, 0., [-2., 1.]), Some(want));
        }
        m.mode = MidiMode::Unipolar;
        m.pickup = true;
        let mut state = MidiState::default();
        assert_eq!(state.apply(&m, 12, 0.5, [0., 1.]), None);
        assert!(state.apply(&m, 72, 0.5, [0., 1.]).is_some());
        m.mode = MidiMode::Relative;
        assert_eq!(state.apply(&m, 127, 3., [0., 127.]), Some(2.));
        m.mode = MidiMode::Offset;
        m.invert = true;
        assert_eq!(state.apply(&m, 65, 3., [0., 127.]), Some(2.));
        m.mode = MidiMode::Toggle;
        m.kind = MidiKind::Note;
        m.invert = false;
        let mut state = MidiState::default();
        for (raw, want) in [(15, Some(1.)), (10, None), (0, None), (1, Some(1.))] {
            assert_eq!(state.apply(&m, raw, 0., [0., 1.]), want);
        }
    }
}
