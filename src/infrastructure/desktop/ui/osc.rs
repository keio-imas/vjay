use super::*;
use configuration::Target;

impl Editor {
    pub(super) fn osc_inspector(&self, id: NodeId, cx: &Context<Self>) -> Div {
        let session = self.session();
        let settings = &session
            .project()
            .graph
            .node(id)
            .expect("selected node")
            .settings;
        let address = &settings.osc_address;
        let arg = settings.osc_argument;
        let input = &session.input_settings;
        let listening = session.osc_learning() == Some(id);
        let filter = self.osc_filter.as_ref();
        let query = filter.map_or("", |f| f.read(cx).text.trim());
        const PAGE: usize = 16;
        let mut channels = session
            .osc_channels()
            .filter(|(name, _, _)| name.contains(query))
            .skip(self.osc_page * PAGE)
            .peekable();
        let empty = channels.peek().is_none();
        let rows = channels
            .by_ref()
            .take(PAGE)
            .enumerate()
            .map(|(i, (name, index, v))| {
                let selected = name == address && index == arg;
                let name = name.to_owned();
                div()
                    .id(("osc-channel", i))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .gap_1()
                    .px_1()
                    .py_1()
                    .text_xs()
                    .w_full()
                    .hover(|e| e.bg(rgb(ELEVATED)))
                    .child(div().min_w_0().flex_1().truncate().child(name.clone()))
                    .child(div().flex_shrink_0().child(format!("[{index}]   {v:.3}")))
                    .when(selected, |e| e.text_color(rgb(ACCENT)).bg(rgb(ELEVATED)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let result = this.session_mut().select_osc(id, name.clone(), index);
                        this.apply(result);
                        cx.notify();
                    }))
            })
            .collect::<Vec<_>>();
        let more = channels.next().is_some();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .text_xs()
            .child(
                button(
                    "osc-endpoint",
                    format!(
                        "UDP {}:{} · {}",
                        input.osc_host,
                        input.osc_port.unwrap_or(9000),
                        if input.osc_port.is_some() {
                            "On"
                        } else {
                            "Off"
                        }
                    ),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_configuration(Target::OscEndpoint, window, cx)
                })),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(
                        button("edit-osc", address.clone())
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_configuration(Target::Osc(id), window, cx)
                            })),
                    )
                    .child(
                        button("edit-argument", format!("Arg {arg}")).on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.open_configuration(Target::OscArgument(id), window, cx)
                            },
                        )),
                    ),
            )
            .child(
                button(
                    "learn-osc",
                    if listening {
                        "Waiting for OSC · Cancel"
                    } else if input.osc_port.is_none() {
                        "Start OSC & learn"
                    } else {
                        "Learn next message"
                    },
                )
                .debug_selector(|| "learn-osc".into())
                .when(listening, |e| e.text_color(rgb(ACCENT)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let result = this.session_mut().learn_osc(id);
                    this.apply(result);
                    cx.notify();
                })),
            )
            .child(
                div()
                    .mt_2()
                    .text_color(rgb(MUTED))
                    .child("Filter incoming addresses"),
            )
            .children(filter.cloned())
            .child(
                div()
                    .id("osc-list")
                    .max_h(px(180.))
                    .overflow_y_scroll()
                    .when(empty, |e| {
                        e.child(if query.is_empty() {
                            "No messages received"
                        } else {
                            "No matching addresses"
                        })
                    })
                    .children(rows),
            )
            .when(more || self.osc_page > 0, |e| {
                e.child(
                    div()
                        .flex()
                        .justify_between()
                        .when(self.osc_page > 0, |e| {
                            e.child(button("osc-prev", "Previous").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.osc_page = this.osc_page.saturating_sub(1);
                                    cx.notify();
                                },
                            )))
                        })
                        .when(more, |e| {
                            e.child(button("osc-next", "Next").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.osc_page += 1;
                                    cx.notify();
                                },
                            )))
                        }),
                )
            })
    }
}
