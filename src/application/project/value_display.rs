use serde::{Deserialize, Serialize};

/// Presentation only: control ranges and signal values retain their original units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueFormat {
    #[default]
    Number,
    Timecode,
    Playback,
}
impl ValueFormat {
    pub const ALL: [Self; 3] = [Self::Number, Self::Timecode, Self::Playback];
    pub fn name(self) -> &'static str {
        match self {
            Self::Number => "Number",
            Self::Playback => "Playback",
            Self::Timecode => "hh:mm:ss.fff",
        }
    }
    pub fn format(self, value: f64, precision: usize) -> String {
        if !value.is_finite() {
            return "—".into();
        }
        match self {
            Self::Playback if value < 0. => "Idle".into(),
            Self::Playback if value > 0.5 => "Playing".into(),
            Self::Playback => "Paused".into(),
            Self::Number => format!("{value:.precision$}", precision = precision.min(9)),
            Self::Timecode => vjay_domain::transport::timecode(value).to_string(),
        }
    }
}

/// Readout sources are scalar outputs of the bound node. Values arrive through
/// ordinary graph wires, so copied and nested controls never reference a peer's internals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ControlDisplay {
    pub format: ValueFormat,
    pub output: Option<usize>,
    pub total_output: Option<usize>,
}
impl ControlDisplay {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timecode_rounds_before_splitting_and_keeps_hours_and_sign() {
        let f = |v| ValueFormat::Timecode.format(v, 3);
        assert_eq!(f(0.0), "00:00:00.000");
        assert_eq!(f(3661.234), "01:01:01.234");
        assert_eq!(f(59.9996), "00:01:00.000");
        assert_eq!(f(3599.9996), "01:00:00.000");
        assert_eq!(f(-0.01), "-00:00:00.010");
        assert_eq!(f(-0.0001), "00:00:00.000");
        assert_eq!(f(360_000.0), "100:00:00.000");
        assert_eq!(f(f64::NAN), "—");
        assert_eq!(f(f64::INFINITY), "—");
        assert_eq!(ValueFormat::Number.format(0.5, 3), "0.500");
    }
}
