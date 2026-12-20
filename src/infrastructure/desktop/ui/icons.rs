use super::*;

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Grid,
    GridSnap,
    ItemSnap,
    Lock,
    Unlock,
    Eye,
    EyeOff,
    Fullscreen,
    Restore,
    PopOut,
    Dock,
    Patch,
    Perform,
    Play,
    Pause,
    Start,
    End,
    Output,
    Settings,
    Add,
    Close,
    Reset,
    Headphones,
    Power,
    Pin,
    New,
    Open,
    Save,
    SaveAs,
}

struct Hint(&'static str);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let label = self.0;
        div()
            .debug_selector(move || format!("hint-{label}"))
            .px_2()
            .py_1()
            .text_xs()
            .text_color(rgb(TEXT))
            .bg(rgb(0x101317))
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_sm()
            .shadow_md()
            .child(label)
    }
}

impl Editor {
    pub(super) fn icon(
        &self,
        id: impl Into<SharedString>,
        icon: Icon,
        label: &'static str,
        active: bool,
    ) -> Stateful<Div> {
        let id = id.into();
        div()
            .id(id.clone())
            .debug_selector(move || id.to_string())
            .role(gpui::Role::Button)
            .aria_label(label)
            .size(px(26.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded_sm()
            .when(active, |e| e.bg(rgb(0x263a4b)))
            .hover(|s| s.bg(rgb(if active { 0x304c63 } else { BORDER })))
            .when(self.session().preferences().icon_tooltips, |e| {
                e.tooltip(move |_, cx| cx.new(|_| Hint(label)).into())
                    .tooltip_show_delay(std::time::Duration::from_millis(350))
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let scale = f32::from(bounds.size.height.min(bounds.size.width)) / 20.;
                        if scale <= 0. {
                            return;
                        }
                        let mut pen = Pen(PathBuilder::stroke(px((1.7 * scale).max(0.8))));
                        icon.draw(&mut pen);
                        pen.0.scale(scale);
                        pen.0
                            .translate(bounds.center() - point(px(10. * scale), px(10. * scale)));
                        if let Ok(path) = pen.0.build() {
                            window.paint_path(path, rgb(if active { 0x8ad5ff } else { 0xc3cbd5 }));
                        }
                    },
                )
                .h(relative(0.72))
                .aspect_square()
                .flex_shrink_0(),
            )
    }
}

// All glyphs use the same 20-unit coordinate system and scale with the hit target.
struct Pen(PathBuilder);
impl Pen {
    fn line(&mut self, points: &[(i8, i8)]) {
        for (i, &(x, y)) in points.iter().enumerate() {
            let p = point(px(x as f32), px(y as f32));
            if i == 0 {
                self.0.move_to(p);
            } else {
                self.0.line_to(p);
            }
        }
    }
    fn rect(&mut self, x: i8, y: i8, w: i8, h: i8) {
        self.line(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
        self.0.close();
    }
    fn arc(&mut self, x: f32, y: f32, r: f32, start: f32, end: f32) {
        let at = |angle: f32| point(px(x + r * angle.cos()), px(y + r * angle.sin()));
        let start = start.to_radians();
        let step = (end.to_radians() - start) / 4.;
        self.0.move_to(at(start));
        for i in 0..4 {
            let a = start + step * i as f32;
            let b = a + step;
            let m = (a + b) * 0.5;
            let radius = r / (step * 0.5).cos();
            self.0.curve_to(
                at(b),
                point(px(x + radius * m.cos()), px(y + radius * m.sin())),
            );
        }
    }
}

impl Icon {
    fn draw(self, p: &mut Pen) {
        use Icon::*;
        match self {
            Grid => {
                p.rect(2, 2, 16, 16);
                for n in [7, 13] {
                    p.line(&[(2, n), (18, n)]);
                    p.line(&[(n, 2), (n, 18)]);
                }
            }
            GridSnap => {
                p.line(&[(2, 8), (18, 8)]);
                p.line(&[(8, 2), (8, 18)]);
                p.rect(11, 11, 6, 6);
                p.line(&[(2, 2), (5, 5)]);
                p.line(&[(2, 5), (5, 5), (5, 2)]);
            }
            ItemSnap => {
                p.line(&[(2, 2), (2, 18)]);
                p.rect(5, 3, 12, 5);
                p.rect(5, 12, 8, 5);
            }
            Lock | Unlock => {
                p.rect(4, 9, 12, 9);
                p.line(&[(10, 12), (10, 15)]);
                let x = if matches!(self, Lock) { 10. } else { 14. };
                p.arc(x, 6., 4., 180., 360.);
                p.line(&[(x as i8 - 4, 6), (x as i8 - 4, 9)]);
                if matches!(self, Lock) {
                    p.line(&[(14, 6), (14, 9)]);
                }
            }
            Eye | EyeOff => {
                p.0.move_to(point(px(1.), px(10.)));
                for y in [2., 18.] {
                    let x = if y < 10. { 19. } else { 1. };
                    p.0.cubic_bezier_to(
                        point(px(x), px(10.)),
                        point(px(20. - x), px(y)),
                        point(px(x), px(y)),
                    );
                }
                p.arc(10., 10., 2.5, 0., 360.);
                if matches!(self, EyeOff) {
                    p.line(&[(2, 2), (18, 18)]);
                }
            }
            Fullscreen | Restore => {
                for x in [-1, 1] {
                    for y in [-1, 1] {
                        let (a, b) = if matches!(self, Fullscreen) {
                            (8, 3)
                        } else {
                            (3, 8)
                        };
                        p.line(&[
                            (10 + b * x, 10 + a * y),
                            (10 + a * x, 10 + a * y),
                            (10 + a * x, 10 + b * y),
                        ]);
                    }
                }
            }
            PopOut | Dock => {
                p.line(&[(8, 3), (3, 3), (3, 17), (17, 17), (17, 12)]);
                p.line(&[(9, 11), (18, 2)]);
                if matches!(self, PopOut) {
                    p.line(&[(11, 2), (18, 2), (18, 9)]);
                } else {
                    p.line(&[(9, 4), (9, 11), (16, 11)]);
                }
            }
            Patch => {
                p.rect(2, 2, 6, 5);
                p.rect(12, 13, 6, 5);
                p.line(&[(5, 7), (5, 10), (15, 10), (15, 13)]);
            }
            Perform => {
                for (x, y) in [(2, 2), (12, 2), (2, 12), (12, 12)] {
                    p.rect(x, y, 6, 6);
                }
            }
            Play => p.line(&[(5, 3), (16, 10), (5, 17), (5, 3)]),
            Pause => {
                p.rect(5, 4, 2, 12);
                p.rect(13, 4, 2, 12);
            }
            Start | End => {
                let x = if matches!(self, Start) { 1 } else { -1 };
                p.line(&[(10 - 7 * x, 3), (10 - 7 * x, 17)]);
                p.line(&[
                    (10 + 6 * x, 4),
                    (10 - 3 * x, 10),
                    (10 + 6 * x, 16),
                    (10 + 6 * x, 4),
                ]);
            }
            Output => {
                p.rect(2, 3, 16, 11);
                p.line(&[(10, 14), (10, 17)]);
                p.line(&[(6, 17), (14, 17)]);
            }
            Settings => {
                for (y, x) in [(4, 6), (10, 14), (16, 8)] {
                    p.line(&[(1, y), (x - 2, y)]);
                    p.line(&[(x + 2, y), (19, y)]);
                    p.arc(x as f32, y as f32, 2., 0., 360.);
                }
            }
            Add => {
                p.line(&[(3, 10), (17, 10)]);
                p.line(&[(10, 3), (10, 17)]);
            }
            Close => {
                p.line(&[(4, 4), (16, 16)]);
                p.line(&[(4, 16), (16, 4)]);
            }
            Reset => {
                p.arc(10., 10., 7., 210., 515.);
                p.line(&[(3, 2), (3, 7), (8, 7)]);
            }
            Headphones => {
                p.arc(10., 10., 8., 180., 360.);
                p.rect(2, 10, 4, 7);
                p.rect(14, 10, 4, 7);
            }
            Power => {
                p.arc(10., 11., 7., -57., 237.);
                p.line(&[(10, 1), (10, 10)]);
            }
            Pin => {
                p.line(&[
                    (5, 3),
                    (15, 3),
                    (13, 5),
                    (13, 10),
                    (16, 13),
                    (4, 13),
                    (7, 10),
                    (7, 5),
                    (5, 3),
                ]);
                p.line(&[(10, 13), (10, 19)]);
            }
            New => {
                p.line(&[(4, 2), (12, 2), (16, 6), (16, 18), (4, 18), (4, 2)]);
                p.line(&[(7, 11), (13, 11)]);
                p.line(&[(10, 8), (10, 14)]);
            }
            Open => {
                p.line(&[(2, 16), (2, 4), (8, 4), (10, 6), (16, 6), (16, 9)]);
                p.line(&[(2, 16), (5, 9), (19, 9), (16, 16), (2, 16)]);
            }
            Save | SaveAs => {
                p.line(&[(8, 17), (3, 17), (3, 3), (14, 3), (17, 6), (17, 9)]);
                p.line(&[(6, 3), (6, 8), (13, 8), (13, 3)]);
                if matches!(self, Save) {
                    p.line(&[(17, 9), (17, 17), (8, 17)]);
                    p.rect(7, 12, 6, 5);
                } else {
                    p.line(&[(10, 18), (11, 15), (16, 10), (18, 12), (13, 17), (10, 18)]);
                }
            }
        }
    }
}
