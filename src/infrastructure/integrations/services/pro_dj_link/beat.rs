use std::time::{Duration, Instant};

pub(super) const MIXER: usize = 7;
pub(super) const SOURCES: usize = MIXER + 1;

#[derive(Clone, Copy, Debug)]
pub(super) struct Beat {
    pub at: Instant,
    pub source: usize,
    pub bpm: f32,
    pub pitch: f32,
    pub in_bar: u8,
}

impl Beat {
    // https://djl-analysis.deepsymmetry.org/djl-analysis/beats.html
    pub fn parse(bytes: &[u8], at: Instant) -> Option<Self> {
        if bytes.len() != 0x60
            || !bytes.starts_with(b"Qspt1WmJOL\x28")
            || bytes[0x1f..0x21] != [1, 0]
            || bytes[0x22..0x24] != [0, 0x3c]
        {
            return None;
        }
        let source = match bytes[0x21] {
            id @ 1..=6 => id as usize,
            0x21 => MIXER,
            _ => return None,
        };
        let pitch = u32::from_be_bytes(bytes[0x54..0x58].try_into().ok()?) as f32 / 1048576.0;
        let tempo = u16::from_be_bytes([bytes[0x5a], bytes[0x5b]]);
        let in_bar = bytes[0x5c];
        if matches!(tempo, 0 | u16::MAX)
            || pitch <= 0.0
            || pitch > 2.0
            || !(1..=4).contains(&in_bar)
        {
            return None;
        }
        Some(Self {
            at,
            source,
            bpm: tempo as f32 * pitch / 100.0,
            pitch,
            in_bar,
        })
    }

    pub fn fresh(self, now: Instant) -> bool {
        now.saturating_duration_since(self.at).as_secs_f32() < (150.0 / self.bpm).clamp(0.75, 5.0)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Beats([Option<Beat>; SOURCES]);
impl Beats {
    pub fn record(&mut self, beat: Beat) {
        let slot = &mut self.0[beat.source];
        if slot.is_some_and(|last| {
            beat.at.saturating_duration_since(last.at) < Duration::from_millis(25)
        }) {
            return;
        }
        *slot = Some(beat);
    }

    pub fn select(&self, source: usize, previous: usize, now: Instant) -> Option<Beat> {
        let live = |i: usize| self.0.get(i).copied().flatten().filter(|b| b.fresh(now));
        if source != 0 {
            return live(source);
        }
        // Never alternate between two CDJs just because their beats interleave.
        live(MIXER)
            .or_else(|| live(previous))
            .or_else(|| (1..MIXER).find_map(live))
    }
}
