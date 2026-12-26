use super::*;
use crate::control_io::ControlEvent;
use std::sync::Arc;

/// Track metadata in source time. Waveform peaks are uniformly spaced over
/// the whole decoded audio track, independent of playback rate and cue gain.
#[derive(Debug, Default)]
pub struct Analysis {
    pub bpm: f32,
    pub offset: f32,
    pub confidence: f32,
    pub peaks: Box<[u8]>,
    pub seconds: f64,
}

pub(super) struct Path {
    pub node: NodeId,
    pub asset: AssetId,
    pub gains: Vec<ValueRef>,
}
pub(super) struct Monitor {
    pub node: NodeId,
    pub paths: Vec<Path>,
    pub selected: Option<usize>,
}

impl AudioPlan {
    pub fn analysis_assets(&self) -> impl Iterator<Item = AssetId> + '_ {
        self.monitors
            .iter()
            .flat_map(|m| m.paths.iter().map(|p| p.asset))
    }

    pub(crate) fn monitored_source(&self, node: NodeId) -> Option<(NodeId, AssetId)> {
        let m = self.monitors.iter().find(|m| m.node == node)?;
        let source = m.paths.get(m.selected?)?;
        Some((source.node, source.asset))
    }

    pub(crate) fn publish_monitors(
        &mut self,
        signals: &mut SignalEngine,
        timeline: &MediaTimeline,
        audio: &dyn AudioBackend,
    ) {
        for monitor in &mut self.monitors {
            // A track grid follows the loudest open input of a selector/mixer.
            // Do not apply gains downstream of this monitor (e.g. headphone mute).
            let mut best = 0.0;
            monitor.selected = None;
            for (i, path) in monitor.paths.iter().enumerate() {
                let gain = path
                    .gains
                    .iter()
                    .map(|v| v.read(&signals.values))
                    .product::<f32>();
                if gain > best {
                    monitor.selected = Some(i);
                    best = gain;
                }
            }
            let mut values = [0.; 16];
            if let Some(i) = monitor.selected {
                let source = &monitor.paths[i];
                if let Some(info) = audio.analysis(source.asset) {
                    values[..3].copy_from_slice(&[info.bpm, info.offset, info.confidence]);
                }
                if let Some(state) = timeline.state(source.node) {
                    values[3..6].copy_from_slice(&[
                        state.position,
                        state.seconds as f32,
                        state.duration as f32,
                    ]);
                }
            }
            signals.events.push(ControlEvent::NodeValues {
                node: monitor.node,
                values,
            });
        }
    }
}

pub struct Waveform {
    pub analysis: Option<Arc<Analysis>>,
    pub position: Option<crate::session::ClipPosition>,
}
