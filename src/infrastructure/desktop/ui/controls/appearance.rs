use super::*;

const COLORS: [u32; 8] = [
    0x00d7fa, 0x448aff, 0xb28aff, 0xff3294, 0xff615c, 0xffa022, 0xadf52c, 0x26e3aa,
];

pub(in crate::desktop::ui) fn color(control: &ControlBinding) -> u32 {
    control.color.unwrap_or(match control.widget {
        WidgetKind::Button => COLORS[0],
        WidgetKind::Toggle => COLORS[6],
        WidgetKind::Knob | WidgetKind::Number => COLORS[5],
        WidgetKind::Meter => COLORS[7],
        WidgetKind::XYPad => COLORS[2],
        WidgetKind::Slider => COLORS[3],
        _ => COLORS[0],
    })
}

impl Editor {
    pub(in crate::desktop::ui) fn control_appearance(
        &self,
        c: &ControlBinding,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = c.id;
        let mut label = c.clone();
        label.hide_label = !label.hide_label;
        let current = color(c);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .py_2()
            .border_y_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        self.icon(
                            "toggle-label",
                            if c.hide_label {
                                Icon::EyeOff
                            } else {
                                Icon::Eye
                            },
                            if c.hide_label {
                                "Show label"
                            } else {
                                "Hide label"
                            },
                            !c.hide_label,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let result = this.session_mut().configure_control(label.clone());
                            this.apply(result);
                            cx.notify();
                        })),
                    )
                    .child(
                        button("custom-color", format!("#{current:06X}"))
                            .text_xs()
                            .px_1()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_configuration(
                                    configuration::Target::ControlColor(id),
                                    window,
                                    cx,
                                )
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .flex_wrap()
                    .children(COLORS.into_iter().enumerate().map(|(index, color)| {
                        let mut next = c.clone();
                        next.color = Some(color);
                        div()
                            .id(("control-color", index))
                            .debug_selector(move || format!("control-color-{index}"))
                            .size(px(19.))
                            .p(px(2.))
                            .border_1()
                            .rounded_sm()
                            .cursor_pointer()
                            .border_color(rgb(if current == color { TEXT } else { SURFACE }))
                            .hover(|s| s.border_color(rgb(MUTED)))
                            .child(div().size_full().rounded_sm().bg(rgb(color)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let result = this.session_mut().configure_control(next.clone());
                                this.apply(result);
                                cx.notify();
                            }))
                    })),
            )
    }
}
