use super::*;

const STEP: f32 = 8.;
const RADIUS: f32 = 5.;

pub(super) fn tools(editor: &Editor, cx: &Context<Editor>) -> [Stateful<Div>; 3] {
    let layout = editor.session().project().workspace;
    [
        ("control-grid", Icon::Grid, "Show grid", layout.control_grid),
        (
            "control-grid-snap",
            Icon::GridSnap,
            "Snap to grid",
            layout.control_grid_snap,
        ),
        (
            "control-item-snap",
            Icon::ItemSnap,
            "Snap to items",
            layout.control_item_snap,
        ),
    ]
    .map(|(id, icon, label, on)| {
        editor
            .icon(id, icon, label, on)
            .on_click(cx.listener(move |this, _, _, cx| {
                let mut layout = this.session().project().workspace;
                let setting = match icon {
                    Icon::Grid => &mut layout.control_grid,
                    Icon::GridSnap => &mut layout.control_grid_snap,
                    Icon::ItemSnap => &mut layout.control_item_snap,
                    _ => unreachable!(),
                };
                *setting = !*setting;
                let result = this.session_mut().set_workspace(layout);
                this.apply(result);
                cx.notify();
            }))
    })
}

pub(super) fn background(editor: &Editor) -> gpui::AnyElement {
    let offset = editor.control_offset + editor.control_pan;
    let mut step = STEP * editor.control_scale();
    // At low zoom show only major lines. The snap interval stays in canvas units.
    while step < 6. {
        step *= 4.;
    }
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            for vertical in [true, false] {
                let (start, end) = if vertical {
                    (offset.x, bounds.size.width)
                } else {
                    (offset.y, bounds.size.height)
                };
                let mut at = f32::from(start).rem_euclid(step * 4.) - 4. * step;
                let mut i = 0;
                while at < f32::from(end) {
                    if at >= 0. {
                        let (delta, extent) = if vertical {
                            (
                                point(px(at.round()), px(0.)),
                                size(px(1.), bounds.size.height),
                            )
                        } else {
                            (
                                point(px(0.), px(at.round())),
                                size(bounds.size.width, px(1.)),
                            )
                        };
                        let color = if i % 4 == 0 { 0x242b34 } else { 0x14191f };
                        window.paint_quad(gpui::fill(
                            Bounds::new(bounds.origin + delta, extent),
                            rgb(color),
                        ));
                    }
                    at += step;
                    i += 1;
                }
            }
        },
    )
    .absolute()
    .size_full()
    .into_any_element()
}

impl Editor {
    pub(in crate::desktop::ui) fn layout_control(
        &mut self,
        id: u64,
        raw: Position,
        resize: bool,
        bypass: bool,
    ) {
        let project = self.session().project();
        let layout = project.workspace;
        let Some(c) = project.controls.iter().find(|c| c.id == id) else {
            return;
        };
        let origin = c.position;
        let size = c.size;
        let radius = RADIUS / self.control_scale();
        let mut axes = if resize {
            [
                Axis::resize(origin.x, raw.x, 80., 1200.),
                Axis::resize(origin.y, raw.y, 30., 900.),
            ]
        } else {
            [Axis::moving(raw.x, size.x), Axis::moving(raw.y, size.y)]
        };
        if !bypass && layout.control_item_snap {
            for other in project.controls.iter().filter(|other| other.id != id) {
                axes[0].align(other.position.x, other.size.x, radius);
                axes[1].align(other.position.y, other.size.y, radius);
            }
        }
        let [x, y] = axes.map(|axis| axis.resolve(!bypass && layout.control_grid_snap));
        let next = Position { x, y };
        if resize {
            self.session_mut().update_control_layout(id, origin, next);
        } else {
            self.session_mut().update_control_layout(id, next, size);
        }
    }
}

// Compute each axis independently from the original drag, without accumulating
// rounding error. During resize only the trailing edge moves.
struct Axis {
    edge: f32,
    span: Option<f32>,
    origin: f32,
    min: f32,
    max: f32,
    best: Option<f32>,
}
impl Axis {
    fn moving(start: f32, length: f32) -> Self {
        Self {
            edge: start.max(0.),
            span: Some(length),
            origin: 0.,
            min: 0.,
            max: f32::INFINITY,
            best: None,
        }
    }
    fn resize(origin: f32, length: f32, min: f32, max: f32) -> Self {
        Self {
            edge: origin + length.clamp(min, max),
            span: None,
            origin,
            min: origin + min,
            max: origin + max,
            best: None,
        }
    }
    fn align(&mut self, start: f32, length: f32, radius: f32) {
        let end = start + length;
        self.consider(start, radius);
        self.consider(end, radius);
        if let Some(span) = self.span {
            self.consider(start - span, radius);
            self.consider(end - span, radius);
            self.consider(start + (length - span) * 0.5, radius);
        }
    }
    fn consider(&mut self, target: f32, radius: f32) {
        let distance = (target - self.edge).abs();
        if (self.min..=self.max).contains(&target)
            && distance <= radius
            && self.best.is_none_or(|v| distance < (v - self.edge).abs())
        {
            self.best = Some(target);
        }
    }
    fn resolve(&self, grid: bool) -> f32 {
        self.best.unwrap_or_else(|| {
            if grid {
                ((self.edge / STEP).round() * STEP).clamp(self.min, self.max)
            } else {
                self.edge
            }
        }) - self.origin
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_rounds_canvas_position_and_trailing_edge() {
        assert_eq!(Axis::moving(21., 80.).resolve(true), 24.);
        assert_eq!(Axis::resize(11., 90., 80., 1200.).resolve(true), 93.);
        assert_eq!(Axis::resize(11., 90., 80., 1200.).resolve(false), 90.);
    }
    #[test]
    fn closest_item_wins_over_grid_and_respects_screen_radius() {
        let mut axis = Axis::moving(92., 100.);
        axis.align(95., 80., 5.);
        axis.align(81., 120., 5.);
        assert_eq!(axis.resolve(true), 91.);
        let mut edge = Axis::resize(11., 90., 80., 1200.);
        edge.align(105., 80., 2.5);
        assert_eq!(edge.resolve(false), 90.);
        edge.align(105., 80., 5.);
        assert_eq!(edge.resolve(true), 94.);
    }
}
