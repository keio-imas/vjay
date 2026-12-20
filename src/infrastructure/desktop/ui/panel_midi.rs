use super::*;
use vjay_application::project::{ControlBinding, MidiMode};

impl Editor {
    pub(super) fn panel_mapping(&self, c: &ControlBinding, axis: usize, cx: &Context<Self>) -> Div {
        let id = c.id;
        let learning = self.session().panel_learning() == Some((id, axis));
        let modifier = learning && self.session().learning_modifier();
        let listening = learning && !modifier;
        let encoder = self.session().schema(c.node).capabilities.encoder_parameter
            == Some(c.parameter + axis);
        let heading = if encoder {
            "Wheel · Relative CC"
        } else if c.midi_axes() == 1 {
            "MIDI"
        } else if axis == 0 {
            "MIDI · X"
        } else {
            "MIDI · Y"
        };
        let mut panel = div()
            .flex()
            .flex_col()
            .gap_1()
            .text_xs()
            .pb_2()
            .border_b_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(heading)
                    .child(
                        button(
                            SharedString::from(format!("learn-control-{axis}")),
                            if listening { "Cancel learn" } else { "Learn" },
                        )
                        .debug_selector(move || format!("learn-control-{axis}"))
                        .when(listening, |e| e.text_color(rgb(ACCENT)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if listening {
                                this.session_mut().cancel_panel_learn();
                            } else {
                                let result = this.session_mut().learn_control(id, axis);
                                this.apply(result);
                            }
                            cx.notify();
                        })),
                    ),
            );
        if listening {
            panel = panel.child(
                div()
                    .text_color(rgb(ACCENT))
                    .child("Move a controller or press a note"),
            );
        }
        let Some(m) = &c.midi[axis] else {
            return panel;
        };
        let change = |key: &str,
                      label: String,
                      active: bool,
                      next: Option<vjay_application::project::MidiMapping>| {
            button(SharedString::from(format!("midi-{axis}-{key}")), label)
                .px_2()
                .text_xs()
                .truncate()
                .when(active, |e| e.bg(rgb(ELEVATED)).text_color(rgb(ACCENT)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let binding = this
                        .session()
                        .project()
                        .controls
                        .iter()
                        .find(|c| c.id == id)
                        .cloned();
                    if let Some(mut c) = binding {
                        c.midi[axis] = next.clone();
                        let result = this.session_mut().configure_control(c);
                        this.apply(result);
                    }
                    cx.notify();
                }))
        };
        let row = || div().flex().flex_wrap().gap_1().items_center();
        let source = m
            .source
            .as_deref()
            .map(|s| {
                self.session()
                    .midi_ports()
                    .iter()
                    .find(|p| p.id == s)
                    .map_or(s, |p| p.name.as_str())
            })
            .unwrap_or("All devices");
        let channel = m.channel.map_or("Any".to_string(), |v| (v + 1).to_string());
        use vjay_application::project::MidiKind;
        let kind = match m.kind {
            MidiKind::Cc => "CC",
            MidiKind::Note => "Note",
            MidiKind::PitchBend => "Bend",
            MidiKind::ChannelPressure => "Pressure",
            MidiKind::PolyPressure => "Poly",
        };
        let [min, max] = m.input;
        panel = panel
            .child(
                div()
                    .truncate()
                    .text_color(rgb(MUTED))
                    .child(source.to_string()),
            )
            .child(
                row()
                    .child(
                        button(
                            SharedString::from(format!("midi-edit-{axis}")),
                            format!("Ch {channel} · {kind} {} · {min}–{max}…", m.number),
                        )
                        .text_xs()
                        .px_2()
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.open_configuration(
                                    configuration::Target::MidiMap(id, axis),
                                    window,
                                    cx,
                                )
                            },
                        )),
                    )
                    .child(change("clear", "Clear".into(), false, None)),
            );
        let mut modes = row();
        use MidiMode::*;
        for (label, mode) in [
            ("Unipolar", Unipolar),
            ("Bipolar", Bipolar),
            ("Gate", Gate),
            ("Toggle", Toggle),
            ("2’s comp", Relative),
            ("Offset 64", Offset),
            ("Sign bit", SignMagnitude),
        ] {
            if m.kind != MidiKind::Cc && matches!(mode, Relative | Offset | SignMagnitude) {
                continue;
            }
            let mut next = m.clone();
            next.mode = mode;
            modes = modes.child(change(label, label.into(), mode == m.mode, Some(next)));
        }
        let mut inverted = m.clone();
        inverted.invert = !m.invert;
        let mut options = row().child(change("invert", "Invert".into(), m.invert, Some(inverted)));
        if matches!(m.mode, Unipolar | Bipolar) {
            let mut next = m.clone();
            next.pickup = !m.pickup;
            options = options.child(change("pickup", "Pickup".into(), m.pickup, Some(next)));
        }
        if m.source.is_some() {
            let mut next = m.clone();
            next.source = None;
            options = options.child(change("omni", "All devices".into(), false, Some(next)));
        }
        panel = panel.child(modes).child(options);
        if matches!(m.mode, Relative | Offset | SignMagnitude) {
            panel = panel.child(
                button(
                    SharedString::from(format!("sensitivity-{axis}")),
                    format!("Sensitivity {}%…", m.sensitivity),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_configuration(
                        configuration::Target::Sensitivity(id, axis),
                        window,
                        cx,
                    );
                })),
            );
        }
        let mut layer = row().child(
            button(
                SharedString::from(format!("modifier-{axis}")),
                if modifier {
                    "Cancel · press a button"
                } else {
                    "Learn modifier"
                },
            )
            .text_xs()
            .px_2()
            .on_click(cx.listener(move |this, _, _, cx| {
                if modifier {
                    this.session_mut().cancel_panel_learn();
                } else {
                    let result = this.session_mut().learn_modifier(id, axis);
                    this.apply(result);
                }
                cx.notify();
            })),
        );
        if let Some(gate) = &m.modifier {
            let mut next = m.clone();
            next.modifier = None;
            layer = layer.child(change("clear-mod", "Clear".into(), false, Some(next)));
            panel = panel.child(format!(
                "Hold Ch {} · {:?} {}",
                gate.channel + 1,
                gate.kind,
                gate.number
            ));
        }
        panel.child(layer)
    }
}
