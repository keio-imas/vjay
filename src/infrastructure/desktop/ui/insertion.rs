use super::*;
use vjay_domain::graph::Connection;

pub(super) struct InsertMenu {
    pub edge: Connection,
    pub screen: Position,
    pub graph: Position,
    pub search: Entity<text_field::TextField>,
    pub selected: usize,
}
impl Editor {
    pub(super) fn open_insert(
        &mut self,
        pointer: Position,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(point) = self.world_pointer(pointer) else {
            return;
        };
        let positions: std::collections::HashMap<_, _> = self
            .session()
            .project()
            .positions
            .iter()
            .map(|p| (p.node, p.position))
            .collect();
        let edge = self
            .session()
            .project()
            .graph
            .connections()
            .filter_map(|edge| {
                let a = positions.get(&edge.from)?;
                let b = positions.get(&edge.to)?;
                let from = Position {
                    x: a.x + patch::NODE_WIDTH,
                    y: a.y + patch::port_y(edge.output),
                };
                let to = Position {
                    x: b.x,
                    y: b.y + patch::port_y(edge.input),
                };
                let distance = wire_distance(point, from, to);
                (distance < 9.0 / self.zoom).then_some((distance, edge))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, edge)| edge);
        self.patch_menu = None;
        if edge.is_none() {
            self.open_patch_menu(pointer);
        }
        self.palette = None;
        self.insert_menu = edge.map(|edge| {
            let search = cx.new(|cx| text_field::TextField::new(String::new(), false, cx));
            cx.observe(&search, |this, _, cx| {
                if let Some(menu) = this.insert_menu.as_mut() {
                    menu.selected = 0;
                }
                cx.notify();
            })
            .detach();
            InsertMenu {
                edge,
                screen: pointer,
                graph: point,
                search,
                selected: 0,
            }
        });
        // The context menu is opened during mouse-down. Focus it after the
        // event's remaining handlers have finished focusing the canvas.
        cx.defer_in(window, |this, window, cx| {
            if let Some(menu) = &this.insert_menu {
                window.focus(&menu.search.read(cx).focus.clone(), cx);
            }
        });
    }
    fn insert_matches(
        &self,
        cx: &Context<Self>,
    ) -> Vec<&'static vjay_domain::node::NodeDescriptor> {
        let Some(menu) = &self.insert_menu else {
            return Vec::new();
        };
        node_search::matching(
            self.session()
                .catalog()
                .iter()
                .copied()
                .filter(|d| self.session().can_insert(menu.edge, d.type_id)),
            &menu.search.read(cx).text,
        )
    }
    fn insert_add(&mut self, kind: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = &self.insert_menu else {
            return;
        };
        let (edge, position) = (menu.edge, menu.graph);
        let result = self.session_mut().insert_node(edge, kind, position);
        if let Ok(id) = &result {
            self.selection.only(*id);
            self.selected_control = None;
        }
        self.apply(result);
        self.insert_menu = None;
        window.focus(&self.focus, cx);
        cx.notify();
    }
    pub(super) fn insert_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(menu) = &self.insert_menu else {
            return false;
        };
        let entries = self.insert_matches(cx);
        match event.keystroke.key.as_str() {
            "enter" => {
                if let Some(node) = entries.get(menu.selected) {
                    self.insert_add(node.type_id, window, cx);
                }
            }
            "up" | "down" => {
                let menu = self.insert_menu.as_mut().unwrap();
                menu.selected = if event.keystroke.key == "up" {
                    menu.selected.saturating_sub(1)
                } else {
                    (menu.selected + 1).min(entries.len().saturating_sub(1))
                };
                cx.notify();
            }
            "tab" => {
                self.insert_menu = None;
                window.focus(&self.focus, cx);
                cx.notify();
            }
            _ => return false,
        }
        cx.stop_propagation();
        true
    }
    pub(super) fn insert_popup(
        &self,
        cx: &Context<Self>,
        width: f32,
        height: f32,
    ) -> Option<gpui::AnyElement> {
        let menu = self.insert_menu.as_ref()?;
        let edge = menu.edge;
        let matches = self.insert_matches(cx);
        let entries = matches.iter().enumerate().map(|(index, descriptor)| {
            let type_id = descriptor.type_id;
            button(
                SharedString::from(format!("insert-{type_id}")),
                descriptor.name,
            )
            .debug_selector(move || format!("insert-{type_id}"))
            .text_sm()
            .flex_shrink_0()
            .when(index == menu.selected, |e| {
                e.bg(rgb(SURFACE)).text_color(rgb(ACCENT))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.insert_add(type_id, window, cx);
            }))
        });
        Some(
            div()
                .id("insert-menu")
                .debug_selector(|| "insert-menu".into())
                .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                    this.insert_menu = None;
                    window.focus(&this.focus, cx);
                    cx.notify();
                }))
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .absolute()
                .left(px(menu.screen.x.min(width - 260.0).max(0.0)))
                .top(px(menu.screen.y.min(height - 380.0).max(0.0)))
                .w(px(250.0))
                .h(px(360.0))
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .bg(rgb(ELEVATED))
                .border_1()
                .border_color(rgb(BORDER))
                .shadow_lg()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child("Insert into connection"),
                )
                .child(menu.search.clone())
                .child(
                    div()
                        .id("insert-results")
                        .debug_selector(|| "insert-results".into())
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .children(entries)
                        .when(matches.is_empty(), |e| {
                            e.child(div().text_xs().child("No compatible nodes match"))
                        }),
                )
                .child(
                    button("disconnect-wire", "Disconnect")
                        .debug_selector(|| "disconnect-wire".into())
                        .text_color(rgb(0xe79791))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.session_mut().disconnect(edge.to, edge.input);
                            this.insert_menu = None;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }
}
pub(super) fn wire_distance(point: Position, a: Position, b: Position) -> f32 {
    let bend = cables::wire_bend(a.x, b.x);
    let mut previous = a;
    let mut best = f32::MAX;
    for step in 1..=32 {
        let t = step as f32 / 32.0;
        let u = 1.0 - t;
        let next = Position {
            x: u * u * u * a.x
                + 3.0 * u * u * t * (a.x + bend)
                + 3.0 * u * t * t * (b.x - bend)
                + t * t * t * b.x,
            y: u * u * u * a.y + 3.0 * u * u * t * a.y + 3.0 * u * t * t * b.y + t * t * t * b.y,
        };
        let dx = next.x - previous.x;
        let dy = next.y - previous.y;
        let fraction = (((point.x - previous.x) * dx + (point.y - previous.y) * dy)
            / (dx * dx + dy * dy).max(1e-6))
        .clamp(0.0, 1.0);
        best = best.min(
            ((point.x - previous.x - fraction * dx).powi(2)
                + (point.y - previous.y - fraction * dy).powi(2))
            .sqrt(),
        );
        previous = next;
    }
    best
}
