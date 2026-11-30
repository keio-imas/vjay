use std::time::{Duration, Instant};
use vjay_application::ports::PortResult;

/// Keep a real runtime error readable across successful frames. Repeated faults
/// refresh its lifetime, while unchanged errors are logged only once.
#[derive(Default)]
pub(super) struct RenderError {
    message: Option<String>,
    until: Option<Instant>,
}
impl RenderError {
    pub fn observe(&mut self, result: PortResult<()>, now: Instant) {
        match result {
            Err(message) => {
                if self.message.as_ref() != Some(&message) {
                    eprintln!("VJAY render error: {message}");
                    self.message = Some(message);
                }
                self.until = Some(now + Duration::from_secs(5));
            }
            Ok(()) if self.until.is_some_and(|until| now >= until) => self.clear(),
            Ok(()) => (),
        }
    }
    pub fn as_deref(&self) -> Option<&str> {
        self.message.as_deref()
    }
    pub fn clear(&mut self) {
        self.message = None;
        self.until = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_frame_errors_remain_readable_and_repeated_faults_extend_visibility() {
        let start = Instant::now();
        let mut error = RenderError::default();
        error.observe(Err("Transient failure".into()), start);
        error.observe(Ok(()), start + Duration::from_millis(16));
        assert_eq!(error.as_deref(), Some("Transient failure"));
        error.observe(
            Err("Transient failure".into()),
            start + Duration::from_secs(4),
        );
        error.observe(Ok(()), start + Duration::from_secs(6));
        assert!(error.as_deref().is_some());
        error.observe(Ok(()), start + Duration::from_secs(10));
        assert!(error.as_deref().is_none());
    }
}
