use super::*;
use vjay_application::project::{ControlBinding, WidgetKind};

mod parameter;
mod zoom;

impl Editor {
    pub(super) fn focus_control(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.selection.clear();
        self.selected_control = Some(id);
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
                    .child(
                        button("add-control", "+ Add")
                            .px_1()
                            .text_xs()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.control_menu = !this.control_menu;
                                cx.notify();
                            })),
                    ),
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
                layout.control_zoom,
                cx.weak_entity(),
                div()
                    .text_sm()
                    .id("performance-canvas")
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
        let z = self.session().project().workspace.control_zoom;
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
        div()
            .id(SharedString::from(format!("control-{id}")))
            .absolute()
            .left(px(origin.x * z) + self.control_pan.x)
            .top(px(origin.y * z) + self.control_pan.y)
            .w(px(size.x * z))
            .h(px(size.y * z))
            .flex()
            .flex_col()
            .bg(rgb(SURFACE))
            .border_1()
            .border_color(rgb(if self.selected_control == Some(id) {
                ACCENT
            } else {
                BORDER
            }))
            .rounded_sm()
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.focus_control(id, window, cx);
                    cx.stop_propagation();
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(24.0 * z))
                    .flex_shrink_0()
                    .px_2()
                    .gap_1()
                    .child(
                        div()
                            .id(SharedString::from(format!("move-{id}")))
                            .debug_selector(move || format!("move-{id}"))
                            .flex_1()
                            .text_xs()
                            .cursor_move()
                            .child(title)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                                    window.focus(&this.focus, cx);
                                    this.selected_control = Some(id);
                                    this.selection.clear();
                                    this.drag =
                                        Some(Drag::Control(id, origin, position(event.position)));
                                    cx.stop_propagation();
                                    cx.notify();
                                }),
                            ),
                    )
                    .child(
                        button(SharedString::from(format!("unpin-{id}")), "×")
                            .px_1()
                            .text_xs()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.session_mut().remove_control(id);
                                this.selected_control = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .p_2()
                    .flex_1()
                    .min_h_0()
                    .child(self.widget(control, cx)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("resize-{id}")))
                    .absolute()
                    .bottom_0()
                    .right_0()
                    .size(px(12.0 * z))
                    .bg(rgb(BORDER))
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
            .into_any_element()
    }
}
