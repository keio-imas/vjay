mod monitors;
use super::*;
use vjay_application::project::{ControlBinding, ControlTarget, WidgetKind};

impl Editor {
    pub(super) fn widget(
        &self,
        c: &ControlBinding,
        label: String,
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        let color = controls::color(c);
        let z = self.control_scale();
        if let ControlTarget::Property(key) = &c.target {
            let node = c.node;
            let control = c.id;
            let key = key.clone();
            let value = self
                .session()
                .project()
                .graph
                .node(node)
                .ok()
                .and_then(|n| n.settings.properties.get(&key))
                .filter(|v| !v.is_empty())
                .cloned()
                .unwrap_or_else(|| "Click to enter…".into());
            return button(SharedString::from(format!("property-{control}")), value)
                .debug_selector(move || format!("property-{control}"))
                .bg(rgb(0x080a0c))
                .text_color(rgb(color))
                .text_xs()
                .truncate()
                .w_full()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_configuration(
                        configuration::Target::Property(node, key.clone()),
                        window,
                        cx,
                    );
                }))
                .into_any_element();
        }
        let value = self.session().control_value(c);
        let range = self.session().control_range(c);
        let ratio = ((value - range[0]) / (range[1] - range[0])).clamp(0.0, 1.0);
        let control_id = c.id;
        let node = c.node;
        let parameter = c.parameter;
        let editable = c.target == ControlTarget::Parameter
            && !self.session().parameter_driven(node, parameter);
        let id = SharedString::from(format!("widget-{}", c.id));
        match c.widget {
            WidgetKind::VideoPreview => self.video_preview(c),
            WidgetKind::Waveform => self.waveform_widget(c, cx),
            WidgetKind::Menu => div()
                .size_full()
                .flex()
                .items_center()
                .text_color(rgb(color))
                .child(self.choice_parameter(node, parameter, value, !editable, cx))
                .into_any_element(),
            WidgetKind::Files => div()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.focus_control(control_id, window, cx);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .flex()
                .flex_col()
                .gap_1()
                .child(self.collection_list(node, parameter, z, (c.size.y - 96.).max(28.), cx))
                .child(
                    button(
                        SharedString::from(format!("control-files-dir-{control_id}")),
                        "Choose file / folder / playlist…",
                    )
                    .text_xs()
                    .text_color(rgb(color))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.choose_property_path(node, "collection.path".into(), cx)
                    })),
                )
                .into_any_element(),
            WidgetKind::Slider | WidgetKind::Meter => {
                let vertical = c.vertical.unwrap_or(c.size.y > c.size.x);
                div()
                    .id(id)
                    .debug_selector(move || format!("widget-{control_id}"))
                    .flex()
                    .flex_col()
                    .size_full()
                    .gap_1()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .rounded(px(3. * z))
                            .border_1()
                            .border_color(rgb(color))
                            .bg(rgb(0x06080a))
                            .p(px(2. * z))
                            .flex()
                            .when(vertical, |e| e.flex_col().justify_end())
                            .child(
                                div()
                                    .rounded(px(1.5 * z))
                                    .bg(rgb(color))
                                    .when(vertical, |e| e.h(relative(ratio)).w_full())
                                    .when(!vertical, |e| e.w(relative(ratio)).h_full()),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT))
                            .truncate()
                            .child(self.session().control_readout(c, 3)),
                    )
                    .when(editable && c.widget == WidgetKind::Slider, |element| {
                        if let Some(target) = self.control_seek(c) {
                            return self.seek_surface(element, target, cx);
                        }
                        element.on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                this.focus_control(control_id, window, cx);
                                this.drag = Some(Drag::Value(parameter_drag::ValueDrag::new(
                                    node,
                                    parameter,
                                    value,
                                    position(event.position),
                                    range,
                                    vertical,
                                )));
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        )
                    })
                    .into_any_element()
            }
            WidgetKind::Number => button(id, self.session().control_readout(c, 4))
                .debug_selector(move || format!("widget-{control_id}"))
                .text_xl()
                .text_color(rgb(color))
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .when(editable, |element| {
                    self.number_drag(
                        element,
                        parameter_drag::ValueDrag::new(
                            node,
                            parameter,
                            value,
                            Position { x: 0.0, y: 0.0 },
                            range,
                            true,
                        ),
                        Some(control_id),
                        cx,
                    )
                })
                .into_any_element(),
            WidgetKind::Label => div()
                .text_lg()
                .text_color(rgb(color))
                .child(
                    (c.target == ControlTarget::Output && c.display.output.is_none())
                        .then(|| self.session().text_value(node, parameter))
                        .flatten()
                        .map_or_else(|| self.session().control_readout(c, 3), str::to_owned),
                )
                .into_any_element(),
            WidgetKind::Toggle | WidgetKind::Button => {
                let momentary = c.widget == WidgetKind::Button;
                // Keep the outgoing press independent from the transport's latched feedback.
                let feedback = c
                    .display
                    .output
                    .filter(|_| momentary)
                    .and_then(|i| self.session().signal_value(node, i));
                let active = feedback.map_or(value > (range[0] + range[1]) * 0.5, |v| v > 0.5);
                let label = if momentary
                    && !c.hide_label
                    && c.display.format == vjay_application::value_display::ValueFormat::Playback
                {
                    format!("{label}  {}", self.session().control_readout(c, 0))
                } else {
                    label
                };
                let ink = if (color >> 16) * 299 + ((color >> 8) & 255) * 587 + (color & 255) * 114
                    > 145000
                {
                    0x05070a
                } else {
                    0xffffff
                };
                div()
                    .id(id)
                    .debug_selector(move || format!("widget-{control_id}"))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .rounded(px(2. * z))
                    .bg(rgb(if active { color } else { 0x101318 }))
                    .text_color(rgb(if active { ink } else { TEXT }))
                    .when(!active && editable, |e| e.hover(|s| s.bg(rgb(0x20262e))))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(label),
                    )
                    .when(editable, |element| {
                        element
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                    this.focus_control(control_id, window, cx);
                                    let latch =
                                        momentary && feedback.is_none() && event.modifiers.shift;
                                    this.pressed_pad = (momentary && !latch).then_some(control_id);
                                    let result = this.session_mut().set_parameter(
                                        node,
                                        parameter,
                                        if (momentary && !latch) || !active {
                                            range[1]
                                        } else {
                                            range[0]
                                        },
                                    );
                                    this.apply(result);
                                    cx.stop_propagation();
                                    cx.notify();
                                }),
                            )
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    if momentary && this.pressed_pad == Some(control_id) {
                                        this.pressed_pad = None;
                                        let result = this
                                            .session_mut()
                                            .set_parameter(node, parameter, range[0]);
                                        this.apply(result);
                                    }
                                    cx.notify();
                                }),
                            )
                            .on_mouse_up_out(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    if momentary && this.pressed_pad == Some(control_id) {
                                        this.pressed_pad = None;
                                        let result = this
                                            .session_mut()
                                            .set_parameter(node, parameter, range[0]);
                                        this.apply(result);
                                    }
                                    cx.notify();
                                }),
                            )
                    })
                    .into_any_element()
            }
            WidgetKind::Knob => div()
                .id(id)
                .debug_selector(move || format!("widget-{control_id}"))
                .size_full()
                .flex()
                .flex_col()
                .gap_1()
                .items_center()
                .justify_center()
                .cursor_ns_resize()
                .child(
                    div()
                        .size(px(48.0 * z))
                        .rounded_full()
                        .bg(rgb(0x080a0c))
                        .child(
                            canvas(
                                move |_, _, _| (),
                                move |bounds, _, window, _| {
                                    let center = bounds.center();
                                    let radius =
                                        f32::from(bounds.size.width.min(bounds.size.height)) * 0.41;
                                    let at = |t: f32| {
                                        let a = (270. * t - 225.).to_radians();
                                        center + point(px(a.cos() * radius), px(a.sin() * radius))
                                    };
                                    for (length, tint) in [(1., BORDER), (ratio, color)] {
                                        if length <= 0. {
                                            continue;
                                        }
                                        let mut arc = PathBuilder::stroke(px(4. * z));
                                        arc.move_to(at(0.));
                                        for i in 1..=40 {
                                            arc.line_to(at(length * i as f32 / 40.));
                                        }
                                        if let Ok(path) = arc.build() {
                                            window.paint_path(path, rgb(tint));
                                        }
                                    }
                                    let mut line = PathBuilder::stroke(px(2. * z));
                                    line.move_to(center);
                                    line.line_to(at(ratio));
                                    if let Ok(path) = line.build() {
                                        window.paint_path(path, rgb(color));
                                    }
                                },
                            )
                            .size_full(),
                        ),
                )
                .child(div().text_xs().child(self.session().control_readout(c, 3)))
                .when(editable, |element| {
                    element.on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                            this.focus_control(control_id, window, cx);
                            this.drag = Some(Drag::Value(parameter_drag::ValueDrag::new(
                                node,
                                parameter,
                                value,
                                position(event.position),
                                range,
                                true,
                            )));
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    )
                })
                .into_any_element(),
            WidgetKind::XYPad => {
                let mut second = c.clone();
                second.parameter += 1;
                second.range = None;
                let y_range = self.session().control_range(&second);
                let y = ((self.session().control_value(&second) - y_range[0])
                    / (y_range[1] - y_range[0]))
                    .clamp(0.0, 1.0);
                let bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
                let hit = bounds.clone();
                div()
                    .id(id)
                    .debug_selector(move || format!("widget-{control_id}"))
                    .size_full()
                    .relative()
                    .bg(rgb(BACKGROUND))
                    .rounded_sm()
                    .overflow_hidden()
                    .cursor_crosshair()
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .border_1()
                            .border_color(rgb(color))
                            .rounded_sm(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(ratio))
                            .top(relative(1. - y))
                            .ml(px(-5. * z))
                            .mt(px(-5. * z))
                            .size(px(10. * z))
                            .rounded_full()
                            .bg(rgb(color)),
                    )
                    .child(
                        canvas(
                            move |actual, _, _| {
                                bounds.set(actual);
                            },
                            move |actual, _, window, _| {
                                let center = actual.origin
                                    + point(
                                        actual.size.width * ratio,
                                        actual.size.height * (1.0 - y),
                                    );
                                let mut lines = PathBuilder::stroke(px(1.0));
                                lines.move_to(point(actual.left(), center.y));
                                lines.line_to(point(actual.right(), center.y));
                                lines.move_to(point(center.x, actual.top()));
                                lines.line_to(point(center.x, actual.bottom()));
                                if let Ok(path) = lines.build() {
                                    window.paint_path(path, rgb(color));
                                }
                            },
                        )
                        .size_full(),
                    )
                    .when(editable, |element| {
                        element.on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                this.focus_control(control_id, window, cx);
                                let b = hit.get();
                                let mut drag = parameter_drag::XYDrag::new(
                                    node,
                                    parameter,
                                    position(event.position),
                                    [value, this.session().control_value(&second)],
                                    [range, y_range],
                                    b,
                                );
                                let [x, y] = drag.begin(event.modifiers);
                                this.drag = Some(Drag::XY(drag));
                                let result = this.session_mut().set_parameter(node, parameter, x);
                                this.apply(result);
                                let result =
                                    this.session_mut().set_parameter(node, parameter + 1, y);
                                this.apply(result);
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        )
                    })
                    .into_any_element()
            }
        }
    }
}
