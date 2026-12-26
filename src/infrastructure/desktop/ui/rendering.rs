use super::*;

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let floating = View::detached(window, cx);
        let single = floating.or(self.solo());
        let show_patch = single.map_or(
            !self.perform && !self.detached.contains(&View::Project),
            |v| v == View::Project,
        );
        let show_controls = !self.detached.contains(&View::Controls);
        let Some(session) = self.session.as_mut() else {
            return div()
                .size_full()
                .p_8()
                .bg(rgb(0x0e1016))
                .text_color(rgb(0xfca5a5))
                .child(format!("VJAY initialization failed: {}", self.message))
                .into_any_element();
        };
        let mut layout = session.project().workspace;
        let width = f32::from(window.viewport_size().width);
        let height = f32::from(window.viewport_size().height);
        layout.library_width = layout
            .library_width
            .min((width - 640.0).clamp(120.0, 600.0));
        layout.inspector_width = layout
            .inspector_width
            .min((width - layout.library_width - 420.0).clamp(220.0, 650.0));
        layout.top_height = layout.top_height.min((height - 260.0).clamp(140.0, 1400.0));
        let main_width = (width - layout.library_width - layout.inspector_width - 18.0).max(1.0);
        let minimum_ratio = (200.0 / main_width).clamp(0.2, 0.5);
        layout.preview_ratio = layout
            .preview_ratio
            .clamp(minimum_ratio, 1.0 - minimum_ratio);
        if single == Some(View::Controls) || (single.is_none() && show_controls) {
            self.control_fit = 1.;
            self.control_offset = Default::default();
            if let Some([w, h]) = layout.control_canvas {
                if single.is_some() {
                    let available = (height - 30.).max(1.);
                    self.control_fit = ((width - 1.) / w).min(available / h).max(0.01);
                    self.control_offset = point(
                        px((width - 1. - self.control_fit * w) * 0.5),
                        px((available - self.control_fit * h) * 0.5),
                    );
                } else {
                    self.control_fit =
                        ((main_width * (1. - layout.preview_ratio) - 8.) / w).clamp(0.25, 1.);
                }
            }
        }
        if single.is_none()
            && layout != session.project().workspace
            && let Err(error) = session.set_workspace(layout)
        {
            self.message = error;
        }
        let status = self
            .render_error
            .as_deref()
            .or(session.audio_error.as_deref())
            .or((!self.message.is_empty()).then_some(self.message.as_str()))
            .or(session.media_status())
            .unwrap_or("")
            .to_owned();
        use vjay_application::compiler::PreviewHost;
        let owns = |view| {
            if self.detached.contains(&view) {
                floating == Some(view)
            } else {
                floating.is_none()
            }
        };
        let hosts = [
            (PreviewHost::Project, owns(View::Project), show_patch),
            (
                PreviewHost::Controls,
                owns(View::Controls),
                single.is_none_or(|v| v == View::Controls),
            ),
        ];
        if let Some(preview) = &self.preview {
            let obscured = self.settings.is_some()
                || self.configuration.is_some()
                || self.insert_menu.is_some()
                || self.patch_menu.is_some()
                || self.category_menu
                || self.control_menu
                || self.palette.is_some()
                || self.parameter_menu.is_some()
                || self.binding_picker.is_some()
                || self.font_picker.is_some();
            let mut group = preview.borrow_mut();
            for (host, owned, show) in hosts {
                if owned {
                    group.set_nodes_hidden(host, !show || obscured);
                    group.begin_nodes_frame(host);
                }
            }
        }
        if floating.is_none()
            && let Some(preview) = &self.preview
        {
            preview.borrow_mut().set_hidden(
                single.is_some_and(|v| v != View::Program)
                    || self.settings.is_some()
                    || self.configuration.is_some()
                    || self.palette.is_some()
                    || self.binding_picker.is_some()
                    || self.font_picker.is_some()
                    || session.plan().is_some_and(|p| !p.program_active),
            );
        }
        let node_previews = self.preview.clone();
        div()
            .id("studio")
            .relative()
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .text_sm()
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_key_down(cx.listener(Self::key_down))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.palette.is_some() || this.insert_menu.is_some() {
                    this.key_down(event, window, cx);
                }
            }))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _, _| {
                this.session_mut()
                    .input_event(vjay_application::control_io::ControlEvent::Key {
                        key: event.keystroke.key.to_lowercase(),
                        down: false,
                    })
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.focus, cx);
                    if this.insert_menu.take().is_some() || this.patch_menu.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.finish_gesture();
                    this.cable = None;
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.finish_gesture();
                    this.cable = None;
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|this, _, _, cx| {
                    this.finish_gesture();
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Middle,
                cx.listener(|this, _, _, cx| {
                    this.finish_gesture();
                    cx.notify();
                }),
            )
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    this.import_video(path.clone(), None);
                    cx.notify();
                }
            }))
            .map(|root| match single {
                Some(View::Program) => root.child(self.preview_element(cx)),
                Some(View::Controls) => root.child(self.deck(cx)),
                Some(View::Nodes) => root.child(self.library(cx)),
                Some(View::Project) => root.child(self.patch(cx)),
                None => root
                    .child(self.toolbar(cx))
                    .child(self.input_sources(cx))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .when(!self.detached.contains(&View::Nodes), |e| {
                                e.child(self.library(cx)).child(self.splitter(
                                    "library-divider",
                                    Panel::Library,
                                    cx,
                                ))
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex()
                                            .h(px(layout
                                                .top_height
                                                .min(
                                                    f32::from(window.viewport_size().height)
                                                        - 260.0,
                                                )
                                                .max(140.0)))
                                            .border_b_1()
                                            .border_color(rgb(BORDER))
                                            .when(!show_patch, |element| element.flex_1())
                                            .child(self.preview_element(cx))
                                            .when(show_controls, |e| {
                                                e.child(self.splitter(
                                                    "preview-divider",
                                                    Panel::Preview,
                                                    cx,
                                                ))
                                                .child(self.deck(cx))
                                            }),
                                    )
                                    .when(show_patch, |element| {
                                        element
                                            .child(self.splitter("patch-divider", Panel::Top, cx))
                                            .child(self.patch(cx))
                                    }),
                            )
                            .child(self.splitter("inspector-divider", Panel::Inspector, cx))
                            .child(self.inspector(cx)),
                    )
                    .child(self.status_bar(status, cx)),
            })
            .when(self.detached.is_empty() || window.is_window_active(), |e| {
                e.when(floating.is_none() && self.settings.is_none(), |e| {
                    e.children(self.dependency_warning(cx))
                })
                .children(self.insert_popup(cx, width, height))
                .children(self.patch_popup(cx, width, height))
                .children(self.palette_popup(cx, width, height))
                .children(self.parameter_popup(cx, width, height))
                .children(self.binding_popup(cx, width, height))
                .children(self.font_popup(cx, width, height))
                .children(self.configuration_popup(cx, width, height))
                .children(self.settings_popup(cx, width, height))
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, _, _| {
                        if let Some(p) = &node_previews {
                            for (host, owned, _) in hosts {
                                if owned {
                                    p.borrow_mut().finish_nodes_frame(host);
                                }
                            }
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }
}
