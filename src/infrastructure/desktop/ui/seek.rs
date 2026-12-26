use super::*;
use vjay_application::{
    project::{ControlBinding, ControlTarget, WidgetKind},
    workspace::{SeekMode, SeekOptions},
};

#[derive(Clone, Copy)]
pub(super) struct SeekTarget {
    node: NodeId,
    binding: Option<(u64, usize)>,
    range: [f32; 2],
    vertical: bool,
    options: SeekOptions,
    fraction: f32,
}
impl SeekTarget {
    pub fn clip(node: NodeId, fraction: f32, options: SeekOptions) -> Self {
        Self {
            node,
            binding: None,
            range: [0., 1.],
            vertical: false,
            options,
            fraction,
        }
    }
    fn axis(self, p: Position) -> f32 {
        if self.vertical { -p.y } else { p.x }
    }
    fn begin(
        mut self,
        point: Position,
        bounds: Bounds<Pixels>,
        fine: bool,
    ) -> Option<(SeekDrag, bool)> {
        if self.options.mode == SeekMode::Off {
            return None;
        }
        let (start, width) = if self.vertical {
            (-f32::from(bounds.bottom()), f32::from(bounds.size.height))
        } else {
            (f32::from(bounds.left()), f32::from(bounds.size.width))
        };
        if width <= 0. {
            return None;
        }
        let last = self.axis(point);
        let jump = self.options.mode == SeekMode::Absolute && !fine;
        if jump {
            self.fraction = ((last - start) / width).clamp(0., 1.);
        }
        Some((
            SeekDrag {
                target: self,
                last,
                width,
            },
            jump,
        ))
    }
}
#[derive(Clone, Copy)]
pub(super) struct SeekDrag {
    target: SeekTarget,
    last: f32,
    width: f32,
}
impl SeekDrag {
    pub fn update(&mut self, pointer: Position, fine: bool) -> bool {
        let pos = self.target.axis(pointer);
        let change = (pos - self.last) / self.width
            * self.target.options.sensitivity()
            * if fine { 0.1 } else { 1. };
        self.last = pos;
        let before = self.target.fraction;
        self.target.fraction = (before + change).clamp(0., 1.);
        self.target.fraction != before
    }
    pub fn send(self, editor: &mut Editor) {
        let SeekTarget {
            node,
            binding,
            range: [lo, hi],
            fraction,
            ..
        } = self.target;
        let value = lo + (hi - lo) * fraction;
        let result = match binding {
            Some((_, parameter)) => editor.session_mut().set_parameter(node, parameter, value),
            None => editor.session_mut().seek_clip(node, value),
        };
        editor.apply(result);
    }
}

impl Editor {
    pub(super) fn control_seek(&self, c: &ControlBinding) -> Option<SeekTarget> {
        if c.target != ControlTarget::Parameter {
            return None;
        }
        let caps = self.session().schema(c.node).capabilities;
        let wave = c.widget == WidgetKind::Waveform;
        let media = caps.media.is_some_and(|m| m.position == c.parameter);
        if !wave
            && !(c.widget == WidgetKind::Slider
                && (media
                    || caps
                        .value_control
                        .is_some_and(|v| v.parameter == c.parameter)))
        {
            return None;
        }
        let range = self.session().control_range(c);
        let current = if wave {
            self.session()
                .waveform(c.node)
                .and_then(|w| w.position)
                .map(|p| p.fraction())
        } else if media {
            self.session().clip_position(c.node).map(|p| p.fraction())
        } else {
            None
        }
        .unwrap_or_else(|| self.session().control_value(c));
        Some(SeekTarget {
            node: c.node,
            binding: Some((c.id, c.parameter)),
            range,
            vertical: !wave && c.vertical.unwrap_or(c.size.y > c.size.x),
            options: c.seek_options(),
            fraction: ((current - range[0]) / (range[1] - range[0])).clamp(0., 1.),
        })
    }
    pub(super) fn seek_surface(
        &self,
        element: Stateful<Div>,
        target: SeekTarget,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        if target.options.mode == SeekMode::Off {
            return element;
        }
        let bounds = std::rc::Rc::new(std::cell::Cell::new(None));
        let paint = bounds.clone();
        element
            .relative()
            .when(!target.vertical, |e| e.cursor_ew_resize())
            .child(
                canvas(move |b, _, _| paint.set(Some(b)), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    // Playback can advance between the last layout pass and the press.
                    // Anchor a relative gesture to the current transport snapshot.
                    let mut target = target;
                    if let Some((id, _)) = target.binding {
                        let Some(current) = this
                            .session()
                            .project()
                            .controls
                            .iter()
                            .find(|c| c.id == id)
                            .and_then(|c| this.control_seek(c))
                        else {
                            return;
                        };
                        target = current;
                    } else if let Some(p) = this.session().clip_position(target.node) {
                        target.fraction = p.fraction();
                    }
                    let Some((drag, jump)) = bounds.get().and_then(|b| {
                        target.begin(position(event.position), b, event.modifiers.shift)
                    }) else {
                        return;
                    };
                    if let Some((id, _)) = target.binding {
                        this.focus_control(id, window, cx);
                    } else {
                        window.focus(&this.focus, cx);
                    }
                    if jump {
                        drag.send(this);
                    }
                    this.drag = Some(Drag::Seek(drag));
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    pub(super) fn seek_options(&self, control: Option<&ControlBinding>, cx: &Context<Self>) -> Div {
        let options = control.map_or(
            self.session().project().workspace.seek,
            ControlBinding::seek_options,
        );
        let id = control.map(|c| c.id);
        let action = |key: &str, label: String, next: Option<SeekOptions>| {
            let key = format!(
                "seek-{key}-{}",
                id.map_or_else(|| "deck".into(), |n| n.to_string())
            );
            button(SharedString::from(key.clone()), label)
                .debug_selector(move || key.clone())
                .px_1()
                .py_0()
                .text_xs()
                .bg(rgb(ELEVATED))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(next) = next {
                        let result = this.session_mut().set_seek_options(id, next);
                        this.apply(result);
                        cx.notify();
                    } else {
                        this.open_configuration(
                            configuration::Target::SeekSensitivity(id, options),
                            window,
                            cx,
                        );
                    }
                }))
        };
        let (name, mode) = match options.mode {
            SeekMode::Absolute => ("Absolute", SeekMode::Relative),
            SeekMode::Relative => ("Relative", SeekMode::Off),
            SeekMode::Off => ("Seek off", SeekMode::Absolute),
        };
        let gain = |v: f32| Some(options.with_sensitivity(v.clamp(0.001, 4.)));
        let v = options.sensitivity();
        div()
            .flex()
            .items_center()
            .gap_1()
            .flex_shrink_0()
            .child(
                action("mode", name.into(), Some(SeekOptions { mode, ..options }))
                    .text_color(rgb(if v > 0. { ACCENT } else { MUTED })),
            )
            .when(v > 0., |e| {
                e.child(action("down", "−".into(), gain(v * 0.5)))
                    .child(action(
                        "gain",
                        format!(
                            "{}×",
                            format!("{v:.3}")
                                .trim_end_matches('0')
                                .trim_end_matches('.')
                        ),
                        None,
                    ))
                    .child(action("up", "+".into(), gain(v * 2.)))
            })
    }
}
