use super::*;
use crate::control_io::MidiMessage;

#[derive(Default)]
pub(super) struct PanelMidi {
    pub learning: Option<(u64, usize)>,
    routes: Vec<Route>,
    indexed: Option<usize>,
    batch: u64,
}
struct Route {
    key: (MidiKind, u8),
    index: usize,
    axis: usize,
    state: MidiState,
    pending: Option<(u64, f32)>,
}
impl PanelMidi {
    fn index(&mut self, controls: &[ControlBinding]) {
        if self.indexed == Some(controls.len()) {
            return;
        }
        self.routes.clear();
        for (index, c) in controls.iter().enumerate() {
            for (axis, mapping) in c.midi.iter().take(c.midi_axes()).enumerate() {
                if let Some(m) = mapping {
                    self.routes.push(Route {
                        key: (m.kind, m.number),
                        index,
                        axis,
                        state: Default::default(),
                        pending: None,
                    });
                }
            }
        }
        self.routes
            .sort_unstable_by_key(|r| (r.key, r.index, r.axis));
        self.indexed = Some(controls.len());
    }

    pub fn forget(&mut self, id: u64) {
        self.indexed = None;
        if self.learning.is_some_and(|(target, _)| target == id) {
            self.learning = None;
        }
    }
}

impl Session {
    pub fn panel_learning(&self) -> Option<(u64, usize)> {
        self.panel_midi.learning
    }
    pub fn cancel_panel_learn(&mut self) {
        self.panel_midi.learning = None;
    }
    pub fn learn_control(&mut self, id: u64, axis: usize) -> PortResult<()> {
        if !self
            .project
            .controls
            .iter()
            .any(|c| c.id == id && axis < c.midi_axes())
        {
            return Err("Select an editable control".into());
        }
        if !self.input_settings.midi {
            self.refresh_midi_inputs()?;
        }
        self.panel_midi.learning = Some((id, axis));
        Ok(())
    }

    fn capture_control(&mut self, source: Option<String>, channel: u8, message: MidiMessage) {
        let (kind, number, value) = MidiMapping::parts(message);
        if kind == MidiKind::Note && value == 0 {
            return;
        }
        let Some((id, axis)) = self.panel_midi.learning else {
            return;
        };
        let Some(c) = self
            .project
            .controls
            .iter_mut()
            .find(|c| c.id == id && axis < c.midi_axes())
        else {
            return;
        };
        let wheel = self
            .project
            .graph
            .schema(c.node)
            .is_ok_and(|s| s.capabilities.encoder_parameter == Some(c.parameter + axis));
        // Touch-sensitive platters can send a Note just before their first CC.
        if wheel && kind != MidiKind::Cc {
            return;
        }
        let mode = match c.widget {
            _ if wheel => MidiMode::Relative,
            WidgetKind::Toggle => MidiMode::Toggle,
            WidgetKind::Button => MidiMode::Gate,
            _ if kind == MidiKind::PitchBend => MidiMode::Bipolar,
            _ => MidiMode::Unipolar,
        };
        let mapping = MidiMapping {
            source,
            channel: Some(channel),
            kind,
            number,
            mode,
            invert: false,
            pickup: false,
            input: [0, kind.max_value()],
        };
        if mapping.valid() {
            c.midi[axis] = Some(mapping);
            self.panel_midi.forget(id);
            self.mark_modified();
        }
    }

    pub(super) fn process_panel_midi(&mut self) {
        // Only inspect bindings for incoming MIDI. Keep events available for MIDI In.
        self.panel_midi.batch = self.panel_midi.batch.wrapping_add(1);
        let batch = self.panel_midi.batch;
        for i in 0..self.signals.events.len() {
            let Some((source, ch, msg)) = self.signals.events[i].midi() else {
                continue;
            };
            if self.panel_midi.learning.is_some() {
                self.capture_control(source.map(str::to_owned), ch, msg);
            }
            let (kind, number, raw) = MidiMapping::parts(msg);
            self.panel_midi.index(&self.project.controls);
            let key = (kind, number);
            let first = self.panel_midi.routes.partition_point(|r| r.key < key);
            for k in first..self.panel_midi.routes.len() {
                let route = &self.panel_midi.routes[k];
                if route.key != key {
                    break;
                }
                let axis = route.axis;
                let c = &self.project.controls[route.index];
                let Some(map) = &c.midi[axis] else {
                    continue;
                };
                if map.channel.is_some_and(|v| v != ch) {
                    continue;
                }
                if let Some(id) = &map.source
                    && self.signals.events[i].midi().and_then(|e| e.0) != Some(id.as_str())
                {
                    continue;
                }
                let node = c.node;
                let parameter = c.parameter + axis;
                if self.parameter_driven(node, parameter) {
                    continue;
                }
                if let Some(delta) = map.detents(raw) {
                    if self.schema(node).capabilities.encoder_parameter == Some(parameter) {
                        if delta != 0 {
                            self.signals
                                .events
                                .push(crate::control_io::ControlEvent::Turn(node, delta));
                        }
                        continue;
                    }
                    if c.widget == WidgetKind::Menu {
                        let [lo, hi] = self.control_range(c);
                        let value = (self.control_value(c).round() + delta as f32).clamp(lo, hi);
                        if let Err(e) = self.set_parameter(node, parameter, value) {
                            self.input_status = e;
                        }
                        continue;
                    }
                }
                let range = if axis == 0 {
                    self.control_range(c)
                } else {
                    let p = &self.schema(node).parameters[parameter];
                    c.range.unwrap_or([p.min, p.max])
                };
                let Ok(record) = self.project.graph.node(node) else {
                    continue;
                };
                let current = if axis == 0 && map.mode != MidiMode::Toggle {
                    self.control_value(c)
                } else {
                    record.parameters[parameter]
                };
                let route = &mut self.panel_midi.routes[k];
                // Multiple detents can arrive between render ticks.
                let current = route
                    .pending
                    .filter(|(frame, _)| *frame == batch)
                    .map_or(current, |(_, v)| v);
                if let Some(value) = route.state.apply(map, raw, current, range) {
                    let value = if c.widget == WidgetKind::Menu {
                        value.round()
                    } else {
                        value
                    };
                    route.pending = Some((batch, value));
                    if let Err(e) = self.set_parameter(node, parameter, value) {
                        self.input_status = e;
                    }
                }
            }
        }
    }
}
