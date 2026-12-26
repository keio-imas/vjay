use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum View {
    Program,
    Controls,
    Nodes,
    Project,
}

impl View {
    fn title(self) -> &'static str {
        match self {
            Self::Program => "Program",
            Self::Controls => "Control Panel",
            Self::Nodes => "Nodes",
            Self::Project => "Project",
        }
    }
    pub(super) fn detached(window: &Window, cx: &gpui::App) -> Option<Self> {
        window
            .root::<PanelWindow>()
            .flatten()
            .map(|root| root.read(cx).view)
    }
}

// All windows render the same editor entity and share one session and frame clock.
struct PanelWindow {
    editor: Entity<Editor>,
    view: View,
}
impl Render for PanelWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.editor.clone()
    }
}

impl Editor {
    pub(super) fn view_actions(&self, view: View, cx: &Context<Self>) -> impl IntoElement {
        let floating = self.detached.contains(&view);
        let expanded = self.expanded.contains(&view);
        let pop = format!("pop-{view:?}");
        let full = format!("full-{view:?}");
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .text_color(rgb(MUTED))
            .child(
                self.icon(
                    pop,
                    if floating { Icon::Dock } else { Icon::PopOut },
                    if floating {
                        "Dock panel"
                    } else if view == View::Program {
                        "Open Program in a movable window (F11 for fullscreen)"
                    } else {
                        "Open in separate window"
                    },
                    false,
                )
                .size(px(22.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if floating {
                        window.remove_window();
                    } else {
                        if expanded {
                            this.collapse_panel(view);
                        }
                        this.pop_view(view, window, cx);
                    }
                })),
            )
            .child(
                self.icon(
                    full,
                    if expanded {
                        Icon::Restore
                    } else {
                        Icon::Fullscreen
                    },
                    if expanded {
                        "Restore panel"
                    } else {
                        "Expand panel in window"
                    },
                    expanded,
                )
                .size(px(22.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.cancel_gesture();
                    if expanded {
                        this.collapse_panel(view);
                    } else {
                        this.expanded.push(view);
                        this.revealed_header = None;
                    }
                    window.focus(&this.focus, cx);
                    cx.notify();
                })),
            )
    }

    // A panel has one host at a time. Several detached panels can expand
    // independently while the studio shows at most one expanded panel.
    pub(super) fn solo(&self) -> Option<View> {
        self.expanded
            .iter()
            .copied()
            .find(|v| !self.detached.contains(v))
    }
    pub(super) fn expanded_in(&self, window: &Window, cx: &gpui::App) -> Option<View> {
        match View::detached(window, cx) {
            Some(v) => self.expanded.contains(&v).then_some(v),
            None => self.solo(),
        }
    }
    pub(super) fn collapse_panel(&mut self, view: View) {
        self.expanded.retain(|v| *v != view);
        if self.revealed_header == Some(view) {
            self.revealed_header = None;
        }
    }
    pub(super) fn panel_header_hidden(&self, view: View) -> bool {
        self.expanded.contains(&view) && self.revealed_header != Some(view)
    }
    pub(super) fn reveal_panel_header(
        &mut self,
        y: Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.expanded.is_empty() || self.control_menu || self.category_menu {
            return;
        }
        let header = self.expanded_in(window, cx).filter(|view| {
            let limit = if self.revealed_header == Some(*view) {
                32.
            } else {
                3.
            };
            y >= px(0.) && y <= px(limit)
        });
        if self.revealed_header != header {
            self.revealed_header = header;
            cx.notify();
        }
    }
    fn pop_view(&mut self, view: View, window: &Window, cx: &mut Context<Self>) {
        if view == View::Program {
            if let Some(node) = self.session().root_output() {
                self.detach_output_node(node, window, cx);
            } else {
                self.message = "Add an Output node first".into();
                cx.notify();
            }
            return;
        }
        if self.detached.contains(&view) {
            return;
        }
        self.cancel_gesture();
        self.detached.push(view);
        cx.notify();
        let editor = cx.entity();
        // Opening a window can synchronously render its root. Release the editor borrow first.
        cx.defer(move |cx| {
            let (w, h) = match view {
                View::Nodes => (340., 720.),
                View::Project => (1120., 760.),
                _ => (760., 860.),
            };
            let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
            let result = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some(format!("VJAY · {}", view.title()).into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    if let Some(host) = preview_host(view)
                        && let Some(factory) = editor.read(cx).outputs.clone()
                        && let Err(error) = factory.preview_window(host, Some(window))
                    {
                        editor.update(cx, |this, cx| {
                            this.message = error;
                            cx.notify();
                        });
                        window.remove_window();
                    }
                    window.focus(&editor.read(cx).focus.clone(), cx);
                    cx.new(|cx: &mut Context<PanelWindow>| {
                        cx.on_release(|root, cx| {
                            let view = root.view;
                            let editor = root.editor.clone();
                            cx.defer(move |cx| {
                                editor.update(cx, |this, cx| {
                                    if let Some(host) = preview_host(view)
                                        && let Some(factory) = &this.outputs
                                        && let Err(error) = factory.preview_window(host, None)
                                    {
                                        this.message = error;
                                    }
                                    this.collapse_panel(view);
                                    this.detached.retain(|v| *v != view);
                                    this.cancel_gesture();
                                    cx.notify();
                                })
                            });
                        })
                        .detach();
                        PanelWindow {
                            editor: editor.clone(),
                            view,
                        }
                    })
                },
            );
            if let Err(error) = result {
                editor.update(cx, |this, cx| {
                    this.detached.retain(|v| *v != view);
                    this.message = error.to_string();
                    cx.notify();
                });
            }
        });
    }
}

fn preview_host(view: View) -> Option<vjay_application::compiler::PreviewHost> {
    use vjay_application::compiler::PreviewHost;
    match view {
        View::Project => Some(PreviewHost::Project),
        View::Controls => Some(PreviewHost::Controls),
        _ => None,
    }
}
