use std::time::{Duration, Instant};

/// Check before calling the native surface adapter. No extra limiter is applied
/// to independent outputs, or to previews configured to follow the render rate.
#[derive(Default)]
pub(super) struct PreviewPacer {
    period: Option<Duration>,
    next: Option<Instant>,
}
impl PreviewPacer {
    pub fn new(fps: Option<u32>) -> Self {
        Self {
            period: fps.map(|fps| Duration::from_secs_f64(1.0 / fps.max(1) as f64)),
            next: None,
        }
    }
    pub fn set_limit(&mut self, fps: Option<u32>) {
        let next = Self::new(fps);
        if self.period != next.period {
            *self = next;
        }
    }
    pub fn due(&self, now: Instant) -> bool {
        self.next.is_none_or(|next| now >= next)
    }
    pub fn updated(&mut self, now: Instant) {
        if let Some(period) = self.period {
            // Small timer jitter must not turn a 60 Hz preview into 40 Hz on a
            // 120 Hz graph. Keep fixed deadlines and discard missed periods.
            let next = self.next.map_or(now + period, |deadline| deadline + period);
            self.next = Some(if next > now { next } else { now + period });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_cadence_is_separate_from_graph_ticks_and_outputs() {
        let start = Instant::now();
        let mut preview = PreviewPacer::new(Some(30));
        let mut output = PreviewPacer::default();
        let mut previews = 0;
        for frame in 0..120 {
            let now = start + Duration::from_secs_f64(frame as f64 / 120.0);
            if preview.due(now) {
                preview.updated(now);
                previews += 1;
            }
            assert!(output.due(now));
            output.updated(now);
        }
        assert!((29..=31).contains(&previews), "{previews}");
        let resumed = start + Duration::from_secs(10);
        assert!(preview.due(resumed));
        preview.updated(resumed);
        assert!(!preview.due(resumed + Duration::from_millis(1)));
    }
    #[test]
    fn live_limits_reset_deadlines_and_follow_has_no_extra_cap() {
        let start = Instant::now();
        let mut preview = PreviewPacer::new(Some(30));
        preview.updated(start);
        assert!(!preview.due(start + Duration::from_millis(1)));
        preview.set_limit(Some(30));
        assert!(!preview.due(start + Duration::from_millis(1)));
        preview.set_limit(None);
        for tick in 0..240 {
            let now = start + Duration::from_secs_f64(tick as f64 / 240.0);
            assert!(preview.due(now));
            preview.updated(now);
        }
        preview.set_limit(Some(120));
        assert!(preview.due(start));
        preview.updated(start);
        assert!(!preview.due(start + Duration::from_millis(1)));
        assert!(preview.due(start + Duration::from_millis(9)));
    }
}
