use super::*;
use configuration::Target;
use vjay_application::project::{ControlTarget, WidgetKind};

impl Editor {
    pub(super) fn control_inspector(&self, id: u64, cx: &Context<Self>) -> gpui::AnyElement {
        let Some(control) = self
            .session()
            .project()
            .controls
            .iter()
            .find(|c| c.id == id)
        else {
            return div().into_any_element();
        };
        let panel = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!("Control {}", id + 1)),
            )
            .child(
                button(
                    "control-label",
                    if control.label.is_empty() {
                        "Set label…".to_string()
                    } else {
                        control.label.clone()
                    },
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_configuration(Target::ControlLabel(id), window, cx)
                })),
            );
        let panel = panel
            .child(self.control_appearance(control, cx))
            .children((0..control.midi_axes()).map(|axis| self.panel_mapping(control, axis, cx)));
        let descriptor = self.session().schema(control.node);
        let panel = panel.when(self.control_seek(control).is_some(), |e| {
            e.child(div().text_xs().text_color(rgb(MUTED)).child("Mouse seek"))
                .child(self.seek_options(Some(control), cx))
        });
        if matches!(
            control.widget,
            WidgetKind::Waveform | WidgetKind::VideoPreview
        ) {
            return panel
                .child(format!("{} #{}", descriptor.name, control.node.0))
                .into_any_element();
        }
        if let ControlTarget::Property(key) = &control.target {
            let label = descriptor
                .properties
                .iter()
                .find(|p| &p.key == key)
                .map_or(key.as_str(), |p| p.label.as_str());
            return panel
                .child(format!(
                    "{} #{} · {}",
                    descriptor.name, control.node.0, label
                ))
                .child(self.change_binding(id, cx))
                .into_any_element();
        }
        let name = match control.target {
            ControlTarget::Parameter => descriptor
                .parameters
                .get(control.parameter)
                .map(|p| p.name.as_str()),
            ControlTarget::Property(_) => None,
            ControlTarget::Output => descriptor
                .outputs
                .get(control.parameter)
                .map(|p| p.name.as_str()),
        }
        .unwrap_or("Unavailable");
        let panel = panel
            .child(
                div()
                    .id("current-control-binding")
                    .debug_selector(|| "current-control-binding".into())
                    .p_2()
                    .bg(rgb(BACKGROUND))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(format!("{} #{}", descriptor.name, control.node.0))
                    .child(div().text_color(rgb(ACCENT)).child(name.to_owned()))
                    .when(control.widget == WidgetKind::XYPad, |e| {
                        e.child(
                            descriptor
                                .parameters
                                .get(control.parameter + 1)
                                .map(|p| p.name.clone())
                                .unwrap_or_default(),
                        )
                    }),
            )
            .child(self.change_binding(id, cx));
        let panel = if control.widget == WidgetKind::Menu
            && let Some(key) = descriptor.parameters[control.parameter].items_property
        {
            let node = control.node;
            panel.child(
                button("menu-edit-items", "Edit menu items…").on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.open_configuration(Target::Property(node, key.into()), window, cx)
                    },
                )),
            )
        } else {
            panel
        };
        let mut panel = panel;
        if control.widget == WidgetKind::Slider {
            let mut row = div().flex().flex_wrap().gap_1();
            for (label, direction) in [
                ("Auto", None),
                ("Horizontal", Some(false)),
                ("Vertical", Some(true)),
            ] {
                let mut next = control.clone();
                next.vertical = direction;
                row = row.child(
                    button(label, label)
                        .text_xs()
                        .px_2()
                        .when(control.vertical == direction, |e| {
                            e.bg(rgb(ELEVATED)).text_color(rgb(ACCENT))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let result = this.session_mut().configure_control(next.clone());
                            this.apply(result);
                            cx.notify();
                        })),
                );
            }
            panel = panel.child(row);
        }
        if control.target == ControlTarget::Parameter
            && matches!(
                control.widget,
                WidgetKind::Slider | WidgetKind::Number | WidgetKind::Knob | WidgetKind::Menu
            )
        {
            let mut next = control.clone();
            let label = if let Some(v) = control.reset_value {
                next.reset_value = None;
                format!("Remove reset ({v})")
            } else {
                next.reset_value = Some(self.session().control_value(control));
                "Set current value as reset".into()
            };
            panel = panel.child(button("set-reset", label).on_click(cx.listener(
                move |this, _, _, cx| {
                    let result = this.session_mut().configure_control(next.clone());
                    this.apply(result);
                    cx.notify();
                },
            )));
        }
        let panel = panel
            .child(
                button("control-range", "Edit value range…").on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.open_configuration(Target::ControlRange(id), window, cx)
                    },
                )),
            )
            .child(div().text_xs().text_color(rgb(MUTED)).child("Widget"))
            .child(
                div().flex().flex_wrap().gap_1().children(
                    WidgetKind::ALL
                        .into_iter()
                        .filter(|w| !matches!(w, WidgetKind::VideoPreview | WidgetKind::Waveform))
                        .map(|widget| {
                            let mut binding = control.clone();
                            binding.widget = widget;
                            button(
                                SharedString::from(format!("style-{:?}", widget)),
                                widget.name(),
                            )
                            .text_xs()
                            .px_2()
                            .when(control.widget == widget, |e| {
                                e.bg(rgb(ELEVATED)).text_color(rgb(ACCENT))
                            })
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    let result =
                                        this.session_mut().configure_control(binding.clone());
                                    this.apply(result);
                                    cx.notify();
                                },
                            ))
                        }),
                ),
            );
        panel
            .when(
                matches!(
                    control.widget,
                    WidgetKind::Slider
                        | WidgetKind::Meter
                        | WidgetKind::Number
                        | WidgetKind::Button
                        | WidgetKind::Knob
                        | WidgetKind::Label
                ),
                |panel| panel.child(self.control_display_settings(control, cx)),
            )
            .into_any_element()
    }
    fn change_binding(&self, id: u64, cx: &Context<Self>) -> impl IntoElement {
        button("change-control-binding", "Change target…")
            .debug_selector(|| "change-control-binding".into())
            .on_click(
                cx.listener(move |this, _, window, cx| this.open_binding_picker(id, window, cx)),
            )
    }
}
