use super::*;
use vjay_application::project::{ControlBinding, WidgetKind};

mod appearance;
mod grid;
mod parameter;
mod zoom;
pub(super) use appearance::color;

impl Editor {
    pub(super) fn control_scale(&self) -> f32 {
        self.control_fit * self.session().project().workspace.control_zoom
    }
    pub(super) fn focus_control(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.selection.clear();
        self.selected_control = (!self.controls_locked).then_some(id);
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn deck(&self, cx: &Context<Self>) -> gpui::AnyElement {
        let layout = self.session().project().workspace;
        let cards = self
            .session()
            .project()
            .controls
            .iter()
            .map(|control| self.control_card(control, cx))
            .collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .relative()
            .flex_1()
            .min_w_0()
            .border_l_1()
            .border_color(rgb(BORDER))
            .overflow_hidden()
            .child(
                div()
                    .h(px(30.0))
                    .flex_shrink_0()
                    .px_1()
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::MEDIUM)
                            .min_w_0()
                            .truncate()
                            .child("Control Panel"),
                    )
                    .child(
                        button(
                            "controls-reset",
                            format!("{:.0}%", layout.control_zoom * 100.0),
                        )
                        .debug_selector(|| "controls-reset".into())
                        .text_xs()
                        .px_1()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.control_pan = Default::default();
                            this.set_control_zoom(1.0);
                            cx.notify();
                        })),
                    )
                    .when(!self.controls_locked, |e| {
                        e.children(grid::tools(self, cx)).child(
                            self.icon("add-control", Icon::Add, "Add control", self.control_menu)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.control_menu = !this.control_menu;
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        self.icon(
                            "lock-controls",
                            if self.controls_locked {
                                Icon::Lock
                            } else {
                                Icon::Unlock
                            },
                            if self.controls_locked {
                                "Unlock controls"
                            } else {
                                "Lock controls"
                            },
                            self.controls_locked,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.controls_locked = !this.controls_locked;
                            this.cancel_gesture();
                            this.selected_control = None;
                            this.control_menu = false;
                            cx.notify();
                        })),
                    )
                    .child(self.view_actions(View::Controls, cx))
                    .when(self.panel_header_hidden(View::Controls), |e| e.hidden()),
            )
            .when(self.control_menu, |element| {
                element.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .p_2()
                        .bg(rgb(SURFACE))
                        .children(WidgetKind::ALL.into_iter().map(|widget| {
                            button(
                                SharedString::from(format!("add-{:?}", widget)),
                                widget.name(),
                            )
                            .text_xs()
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    match this.session_mut().add_control(widget) {
                                        Ok(id) => {
                                            if let Some(node) = this
                                                .session()
                                                .project()
                                                .controls
                                                .iter()
                                                .find(|c| c.id == id)
                                                .map(|c| c.node)
                                            {
                                                this.center_new_node(node);
                                            }
                                            this.selected_control = Some(id);
                                            this.selection.clear();
                                        }
                                        Err(error) => this.message = error,
                                    }
                                    this.control_menu = false;
                                    cx.notify();
                                },
                            ))
                        })),
                )
            })
            .child(zoom::Zoomed(
                self.control_scale(),
                cx.weak_entity(),
                div()
                    .text_sm()
                    .id("performance-canvas")
                    .debug_selector(|| "performance-canvas".into())
                    .bg(rgb(0x090b0e))
                    .relative()
                    .w_full()
                    .overflow_hidden()
                    .on_mouse_down(
                        MouseButton::Middle,
                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                            this.finish_gesture();
                            this.drag = Some(Drag::ControlPan(this.control_pan, event.position));
                            window.focus(&this.focus, cx);
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    )
                    .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                        this.control_pan += event.delta.pixel_delta(px(20.0));
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .flex_1()
                    .min_h_0()
                    .when(layout.control_grid && !self.controls_locked, |e| {
                        e.child(grid::background(self))
                    })
                    .when(cards.is_empty(), |element| {
                        element.child(
                            div()
                                .p_5()
                                .text_xs()
                                .text_color(rgb(MUTED))
                                .child("Add a control or pin a node parameter."),
                        )
                    })
                    .children(cards)
                    .into_any_element(),
            ))
            .into_any_element()
    }
    fn control_card(&self, control: &ControlBinding, cx: &Context<Self>) -> gpui::AnyElement {
        let z = self.control_scale();
        let id = control.id;
        let origin = control.position;
        let size = control.size;
        let node = self
            .session()
            .project()
            .graph
            .node(control.node)
            .expect("validated binding");
        let title = if control.label.is_empty() {
            format!(
                "{} · {}",
                self.session().schema(node.id).name,
                control.widget.name()
            )
        } else {
            control.label.clone()
        };
        let pad = matches!(control.widget, WidgetKind::Button | WidgetKind::Toggle);
        let color = color(control);
        let selected = !self.controls_locked && self.selected_control == Some(id);
        let label = if control.hide_label {
            String::new()
        } else {
            title
        };
        let header = !pad && !label.is_empty();
        let reset = control.reset_value.filter(|_| {
            control.target == vjay_application::project::ControlTarget::Parameter
                && !self
                    .session()
                    .parameter_driven(control.node, control.parameter)
        });
        let compact = !header && !self.controls_locked;
        div()
            .id(SharedString::from(format!("control-{id}")))
            .absolute()
            .left(px(origin.x * z) + self.control_pan.x + self.control_offset.x)
            .top(px(origin.y * z) + self.control_pan.y + self.control_offset.y)
            .w(px(size.x * z))
            .h(px(size.y * z))
            .flex()
            .flex_col()
            .bg(rgb(0x101318))
            .border_1()
            .border_color(rgb(if selected {
                TEXT
            } else if pad {
                color
            } else {
                0x30353c
            }))
            .rounded(px(4.0 * z))
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.focus_control(id, window, cx);
                    cx.stop_propagation();
                }),
            )
            .when(header || compact, |e| {
                e.child(
                    div()
                        .id(SharedString::from(format!("move-{id}")))
                        .debug_selector(move || format!("move-{id}"))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .h(px(if header { 22.0 } else { 10.0 } * z))
                        .px_1()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TEXT))
                        .when(header, |e| {
                            e.child(
                                div()
                                    .truncate()
                                    .debug_selector(move || format!("label-{id}"))
                                    .child(label.clone()),
                            )
                        })
                        .when_some(reset.filter(|_| header), |e, value| {
                            let node = control.node;
                            let parameter = control.parameter;
                            let [low, high] = self.session().control_range(control);
                            e.child(
                                self.icon(
                                    format!("reset-{id}"),
                                    icons::Icon::Reset,
                                    "Reset value",
                                    false,
                                )
                                .size(px(21. * z))
                                .ml_1()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        let result = this.session_mut().set_parameter(
                                            node,
                                            parameter,
                                            value.clamp(low, high),
                                        );
                                        this.apply(result);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }),
                                ),
                            )
                        })
                        .when(compact, |e| {
                            e.child(
                                div()
                                    .w(px(18. * z))
                                    .h(px(2. * z))
                                    .rounded_full()
                                    .bg(rgb(BORDER)),
                            )
                        })
                        .when(!self.controls_locked, |e| {
                            e.cursor_move()
                                .hover(|s| s.bg(rgb(ELEVATED)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                        this.focus_control(id, window, cx);
                                        this.drag = Some(Drag::Control(
                                            id,
                                            origin,
                                            position(event.position),
                                        ));
                                        cx.stop_propagation();
                                    }),
                                )
                        }),
                )
            })
            .child(
                div()
                    .when(!pad, |e| e.px_2().pb_1().when(!header, |e| e.pt_1()))
                    .flex_1()
                    .min_h_0()
                    .child(self.widget(control, label, cx)),
            )
            .when(selected, |e| {
                e.child(
                    self.icon(format!("unpin-{id}"), Icon::Close, "Remove control", false)
                        .size(px(18. * z))
                        .absolute()
                        .top_0()
                        .right_0()
                        .bg(rgb(ELEVATED))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.session_mut().remove_control(id);
                            this.selected_control = None;
                            cx.notify();
                        })),
                )
            })
            .when(!self.controls_locked, |e| {
                e.child(
                    div()
                        .id(SharedString::from(format!("resize-{id}")))
                        .debug_selector(move || format!("resize-{id}"))
                        .absolute()
                        .bottom_0()
                        .right_0()
                        .size(px(12.0 * z))
                        .child(
                            div()
                                .absolute()
                                .bottom(px(3. * z))
                                .right(px(3. * z))
                                .size(px(5. * z))
                                .border_b_1()
                                .border_r_1()
                                .border_color(rgb(MUTED)),
                        )
                        .cursor_nwse_resize()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                window.focus(&this.focus, cx);
                                this.selection.clear();
                                this.selected_control = Some(id);
                                this.drag = Some(Drag::Resize(id, size, position(event.position)));
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        ),
                )
            })
            .into_any_element()
    }
}
