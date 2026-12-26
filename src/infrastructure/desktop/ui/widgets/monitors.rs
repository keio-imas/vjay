use super::*;
use crate::gpu::presentation::{PreviewBounds, PreviewRegion};
use vjay_application::audio::Analysis;

impl Editor {
    pub(super) fn video_preview(&self, c: &ControlBinding) -> gpui::AnyElement {
        let node = c.node;
        let preview = self.preview.clone();
        let extent = self.session().extent();
        let aspect = extent.width as f32 / extent.height as f32;
        let zoom = self.session().control_value(c).clamp(1., 4.);
        let z = self.control_scale();
        let origin = c.position;
        let card = c.size;
        let covers = self
            .session()
            .project()
            .controls
            .iter()
            .rev()
            .take_while(|other| other.id != c.id)
            .filter(|other| {
                let p = other.position;
                p.x < origin.x + card.x
                    && p.y < origin.y + card.y
                    && p.x + other.size.x > origin.x
                    && p.y + other.size.y > origin.y
            })
            .map(|other| (other.position, other.size))
            .collect::<Vec<_>>();
        let active = self
            .session()
            .plan()
            .is_some_and(|p| p.previews.iter().any(|s| s.node == node));
        div()
            .size_full()
            .bg(rgb(0x050609))
            .flex()
            .justify_center()
            .items_center()
            .when(!active, |e| {
                e.child(div().text_xs().text_color(rgb(MUTED)).child("No image"))
            })
            .when(active, |e| {
                e.child(
                    canvas(
                        |_, _, _| (),
                        move |b, _, w, _| {
                            let Some(preview) = &preview else { return };
                            let area = b.intersect(&w.content_mask().bounds);
                            let viewport = PreviewRegion {
                                x: area.left().into(),
                                y: area.top().into(),
                                width: area.size.width.into(),
                                height: area.size.height.into(),
                            };
                            let width = f32::from(b.size.width)
                                .min(f32::from(b.size.height) * aspect)
                                * zoom;
                            let height = width / aspect;
                            if width < 1. || height < 1. {
                                return;
                            }
                            let center = f32::from(b.center().x);
                            let rect = PreviewRegion {
                                x: center - width * 0.5,
                                y: f32::from(b.center().y) - height * 0.5,
                                width,
                                height,
                            };
                            // The card body is horizontally centered with 0.25 rem bottom padding.
                            let left = center - card.x * z * 0.5;
                            let top = f32::from(b.bottom() + w.rem_size() * 0.25) + 1. - card.y * z;
                            let visible = node_previews::regions::visible(
                                rect,
                                viewport,
                                covers.iter().map(|(p, s)| PreviewRegion {
                                    x: left + (p.x - origin.x) * z - 1.,
                                    y: top + (p.y - origin.y) * z - 1.,
                                    width: s.x * z + 2.,
                                    height: s.y * z + 2.,
                                }),
                            );
                            preview.borrow_mut().set_node_regions(
                                node,
                                PreviewBounds {
                                    x: rect.x,
                                    y: rect.y,
                                    width,
                                    height,
                                    window_height: w.viewport_size().height.into(),
                                    scale: w.scale_factor(),
                                },
                                &visible,
                            );
                        },
                    )
                    .size_full(),
                )
            })
            .into_any_element()
    }

    pub(super) fn waveform_widget(
        &self,
        c: &ControlBinding,
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        let id = c.id;
        let color = controls::color(c);
        let wave = self.session().waveform(c.node);
        let playhead = wave.as_ref().and_then(|w| w.position);
        let info = wave.and_then(|w| w.analysis);
        let label = match (&info, playhead) {
            (_, None) => "No track".to_string(),
            (None, _) => "Analyzing…".into(),
            (Some(a), _) if a.peaks.is_empty() => "No waveform".into(),
            (Some(a), _) if a.bpm > 0. => format!("{:.1} BPM", a.bpm),
            _ => "BPM —".into(),
        };
        let bar = div()
            .id(SharedString::from(format!("waveform-{id}")))
            .debug_selector(move || format!("waveform-{id}"))
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .bg(rgb(0x05090e))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        let Some(p) = playhead else { return };
                        let width = f32::from(b.size.width);
                        let height = f32::from(b.size.height);
                        if width < 2. || height < 2. {
                            return;
                        }
                        let cursor = width * p.fraction();
                        let mut rect = |x, y, dx, dy, tint| {
                            w.paint_quad(gpui::fill(
                                Bounds::new(b.origin + point(px(x), px(y)), size(px(dx), px(dy))),
                                rgb(tint),
                            ));
                        };
                        rect(0., 0., cursor, height, 0x182331);
                        rect(0., height / 2., width, 1., 0x344152);
                        if let Some(data) = &info
                            && data.seconds > 0.
                        {
                            let span = p.end - p.start;
                            if data.bpm > 0. && span > 0. {
                                let beat = 60. / f64::from(data.bpm);
                                let spacing = beat / span * f64::from(width);
                                let skip = (10. / spacing).ceil().max(1.);
                                let base = f64::from(data.offset) - p.start;
                                let step = beat * skip;
                                let mut at = base.rem_euclid(step);
                                while at < span {
                                    rect((at / span) as f32 * width, 0., 1., height, 0x324051);
                                    at += step;
                                }
                            }
                            let count = ((width / 2.).ceil() as usize).clamp(1, 1600);
                            let pitch = width / count as f32;
                            for column in 0..count {
                                let from = p.start + span * column as f64 / count as f64;
                                let amplitude = peak(data, from, from + span / count as f64);
                                if amplitude == 0. {
                                    continue;
                                }
                                let h = (height * amplitude).max(1.);
                                let x = column as f32 * pitch;
                                rect(
                                    x,
                                    (height - h) / 2.,
                                    pitch.min(2.),
                                    h,
                                    if x < cursor { 0x66788b } else { color },
                                );
                            }
                        }
                        rect(cursor.min(width - 2.), 0., 2., height, 0xffffff);
                    },
                )
                .size_full(),
            );
        let bar = if playhead.is_some()
            && !self.session().parameter_driven(c.node, c.parameter)
            && let Some(target) = self.control_seek(c)
        {
            self.seek_surface(bar, target, cx)
        } else {
            bar
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(bar)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .text_xs()
                    .child(
                        div()
                            .truncate()
                            .text_color(rgb(TEXT))
                            .child(self.session().control_readout(c, 3)),
                    )
                    .child(div().truncate().text_color(rgb(color)).child(label))
                    .child(self.seek_options(Some(c), cx)),
            )
            .into_any_element()
    }
}

fn peak(data: &Analysis, start: f64, end: f64) -> f32 {
    let scale = data.peaks.len() as f64 / data.seconds;
    let first = (start * scale) as usize;
    let stop = ((end * scale).ceil() as usize).min(data.peaks.len());
    let high = data.peaks.get(first..stop).and_then(|s| s.iter().max());
    f32::from(high.copied().unwrap_or(0)) / 255.
}
