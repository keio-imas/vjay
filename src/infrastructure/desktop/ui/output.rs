use super::*;
use crate::gpu::presentation::PreviewBounds;

enum Placement {
    Configured,
    Detached(Option<gpui::DisplayId>),
}

pub(super) struct OutputView {
    preview: SharedPreview,
    _editor: Entity<Editor>,
    extent: std::rc::Rc<std::cell::Cell<vjay_application::ports::Extent>>,
}
impl Editor {
    pub(super) fn open_output(&mut self, cx: &mut Context<Self>) {
        let source = self
            .selection
            .primary()
            .filter(|id| self.session().window_output(*id))
            .or(self
                .session()
                .root_output()
                .filter(|id| self.session().window_output(*id)));
        let Some(source) = source else {
            self.message = "Add an Output node first".into();
            return;
        };
        self.open_output_node(source, cx);
    }
    pub(super) fn open_output_node(&mut self, source: NodeId, cx: &mut Context<Self>) {
        self.show_output_node(source, Placement::Configured, cx);
    }
    pub(super) fn detach_output_node(
        &mut self,
        source: NodeId,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let display = window.display(cx).map(|display| display.id());
        self.show_output_node(source, Placement::Detached(display), cx);
    }
    fn show_output_node(&mut self, source: NodeId, placement: Placement, cx: &mut Context<Self>) {
        if let Some((_, handle)) = self.output_windows.iter().find(|(id, _)| *id == source)
            && handle
                .update(cx, |_, window, _| {
                    if matches!(placement, Placement::Detached(_)) && window.is_fullscreen() {
                        window.toggle_fullscreen();
                    }
                    window.activate_window();
                })
                .is_ok()
        {
            return;
        }
        self.output_windows.retain(|(id, _)| *id != source);
        let Some(factory) = self.outputs.clone() else {
            self.message = "Output windows are not available on this platform".into();
            cx.notify();
            return;
        };
        let editor = cx.entity();
        let extent = self.output_extent.clone();
        let (display_id, fullscreen) = match placement {
            Placement::Detached(display) => (display, false),
            Placement::Configured => {
                let settings = &self.session().preferences().video;
                let display = cx
                    .displays()
                    .into_iter()
                    .find(|d| d.uuid().is_ok_and(|id| id.to_string() == settings.display));
                (display.map(|d| d.id()), settings.fullscreen)
            }
        };
        let bounds = Bounds::centered(display_id, size(px(960.0), px(540.0)), cx);
        let opened = cx.open_window(
            WindowOptions {
                window_bounds: Some(if fullscreen {
                    WindowBounds::Fullscreen(bounds)
                } else {
                    WindowBounds::Windowed(bounds)
                }),
                display_id,
                titlebar: Some(TitlebarOptions {
                    title: Some(format!("VJAY · Output #{}", source.0).into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let preview = factory.create(window, source);
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                cx.new(|_| OutputRoot {
                    focus,
                    view: preview.map(|preview| OutputView {
                        preview,
                        _editor: editor,
                        extent,
                    }),
                })
            },
        );
        match opened {
            Ok(handle) => self.output_windows.push((source, handle)),
            Err(error) => self.message = error.to_string(),
        }
        cx.notify();
    }
}
pub(super) struct OutputRoot {
    focus: FocusHandle,
    view: PortResult<OutputView>,
}
impl Render for OutputRoot {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(|event, window, cx| {
                keyboard::handle_fullscreen(event, window, cx);
            })
            .when(!window.is_fullscreen(), |root| {
                root.window_control_area(gpui::WindowControlArea::Drag)
            });
        let view = match &self.view {
            Ok(view) => view,
            Err(error) => return root.p_4().child(error.clone()).into_any_element(),
        };
        let preview = view.preview.clone();
        let extent = view.extent.get();
        window.request_animation_frame();
        root.bg(rgb(0x000000))
            .child(
                canvas(
                    move |_, _, _| (),
                    move |bounds, _, window, _| {
                        let available_w: f32 = bounds.size.width.into();
                        let available_h: f32 = bounds.size.height.into();
                        let ratio = extent.width as f32 / extent.height as f32;
                        let width = available_w.min(available_h * ratio);
                        let height = width / ratio;
                        preview.borrow_mut().set_bounds(PreviewBounds {
                            x: f32::from(bounds.origin.x) + (available_w - width) * 0.5,
                            y: f32::from(bounds.origin.y) + (available_h - height) * 0.5,
                            width,
                            height,
                            window_height: window.viewport_size().height.into(),
                            scale: window.scale_factor(),
                        });
                    },
                )
                .size_full(),
            )
            .into_any_element()
    }
}
