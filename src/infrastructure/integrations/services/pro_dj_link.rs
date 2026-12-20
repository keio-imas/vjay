use super::{NodeService, ServiceFactory};
use beat::{Beat, Beats, MIXER};
use receiver::{Feed, Receiver};
use std::{sync::Arc, time::Instant};
use vjay_application::{control_io::ControlEvent, ports::PortResult, services::ServiceRequest};
use vjay_domain::graph::NodeId;

mod beat;
mod metadata;
mod receiver;
#[cfg(test)]
mod tests;

pub(super) const SERVICE: &str = "pro-dj-link";

#[derive(Default)]
pub struct ProDjLinkFactory(Receiver, metadata::Hub);
impl ServiceFactory for ProDjLinkFactory {
    fn id(&self) -> &'static str {
        SERVICE
    }
    fn create(&self, _: &ServiceRequest) -> PortResult<Box<dyn NodeService>> {
        Ok(Box::new(Link {
            receiver: self.0.clone(),
            hub: self.1.clone(),
            ..Default::default()
        }))
    }
}

#[derive(Default)]
struct Link {
    receiver: Receiver,
    feed: Option<Feed>,
    hub: metadata::Hub,
    library: Option<metadata::Feed>,
    track: metadata::Track,
    previous: Option<(usize, Arc<metadata::Library>)>,
    source: usize,
    last: Option<Beat>,
    last_poll: Option<Instant>,
    status: Option<Arc<str>>,
}
impl NodeService for Link {
    fn update(&mut self, values: &[f32]) {
        let &[enabled, source, metadata] = values else {
            return;
        };
        self.source = source.round().clamp(0.0, MIXER as f32) as usize;
        if enabled < 0.5 {
            self.feed = None;
            self.last = None;
        } else if self.feed.is_none() {
            self.feed = Some(self.receiver.subscribe());
        }
        if self.feed.is_none() || metadata < 0.5 {
            self.library = None;
        } else if self.library.is_none()
            && self
                .feed
                .as_ref()
                .is_some_and(|f| f.try_lock().is_ok_and(|s| s.is_ok()))
        {
            // Reserve UDP 50001 before the metadata client tries its optional beat socket.
            self.library = Some(self.hub.subscribe());
        }
    }
    fn poll(&mut self, node: NodeId, events: &mut Vec<ControlEvent>) {
        self.poll_at(Instant::now(), node, events);
    }
}

impl Link {
    fn poll_at(&mut self, now: Instant, node: NodeId, events: &mut Vec<ControlEvent>) {
        let mut values = [0.0; 16];
        let mut error = None;
        let beat = if let Some(feed) = &self.feed {
            match feed.try_lock() {
                Ok(snapshot) => match &*snapshot {
                    Ok(beats) => self.select(beats, now),
                    Err(message) => {
                        error = Some(message.clone());
                        None
                    }
                },
                // A packet is arriving. Keep interpolating without blocking the render thread.
                Err(_) => self
                    .last
                    .filter(|b| (self.source == 0 || b.source == self.source) && b.fresh(now)),
            }
        } else {
            None
        };
        let status = if let Some(beat) = beat {
            let hz = beat.bpm / 60.0;
            let elapsed = now.saturating_duration_since(beat.at).as_secs_f32() * hz;
            // Changing sources must not retrigger an old beat from the newly selected player.
            let pulse = elapsed < 0.5
                && match self.last {
                    Some(prev) if prev.source == beat.source => prev.at < beat.at,
                    _ => self.last_poll.is_none_or(|prev| prev < beat.at),
                };
            values[0] = beat.bpm;
            values[1] = hz;
            values[2] = elapsed.fract();
            values[3] = f32::from(pulse);
            values[4] = beat.in_bar as f32;
            values[5] = ((values[4] - 1.0 + elapsed) / 4.0).fract();
            values[6] = f32::from(pulse && beat.in_bar == 1);
            values[7] = if beat.source == MIXER {
                33.0
            } else {
                beat.source as f32
            };
            values[8] = (beat.pitch - 1.0) * 100.0;
            values[9] = 1.0;
            [
                "", "Player 1", "Player 2", "Player 3", "Player 4", "Player 5", "Player 6", "Mixer",
            ][beat.source]
        } else if self.feed.is_none() {
            "Disabled"
        } else {
            error.as_deref().unwrap_or("Waiting for beats on UDP 50001")
        };
        self.last_poll = Some(beat.map_or(now, |b| now.max(b.at)));
        self.last = beat;
        let source = if self.source == 0 {
            beat.map_or(0, |b| b.source)
        } else {
            self.source
        };
        let changed = self.refresh_track(source);
        // NodeValues and NodeText use separate, densely packed output indices.
        values[10] = self.track.player as f32;
        values[11] = f32::from(!self.track.title.is_empty());
        events.push(ControlEvent::NodeValues { node, values });
        if self.status.as_deref() != Some(status) || changed {
            let text: Arc<str> = status.into();
            self.status = Some(text.clone());
            events.push(ControlEvent::NodeText {
                node,
                values: vec![
                    text,
                    self.track.title.clone(),
                    self.track.artist.clone(),
                    self.track.status.clone(),
                ],
            });
        }
    }

    // Keep UTF-8 comparisons and text allocations off the steady frame path.
    fn refresh_track(&mut self, source: usize) -> bool {
        let Some(feed) = &self.library else {
            if self.previous.take().is_none() && !self.track.status.is_empty() {
                return false;
            }
            self.track = metadata::Track {
                status: "Metadata off".into(),
                ..Default::default()
            };
            return true;
        };
        let snapshot = {
            let Ok(current) = feed.try_lock() else {
                return false;
            };
            if self
                .previous
                .as_ref()
                .is_some_and(|(id, last)| *id == source && Arc::ptr_eq(last, &current))
            {
                return false;
            }
            current.clone()
        };
        let next = snapshot.select(source);
        self.previous = Some((source, snapshot));
        if self.track == next {
            return false;
        }
        self.track = next;
        true
    }

    fn select(&self, beats: &Beats, now: Instant) -> Option<Beat> {
        beats.select(self.source, self.last.map_or(0, |b| b.source), now)
    }
}
