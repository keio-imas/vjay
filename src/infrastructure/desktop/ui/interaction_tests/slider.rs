use super::*;
use vjay_application::{control_io::ControlEvent, project::WidgetKind};

#[gpui::test]
fn an_externally_set_slider_remains_draggable_and_starts_at_the_shown_value(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    let (slider, button) = view.update(cx, |this, cx| {
        let old: Vec<_> = this
            .session()
            .project()
            .controls
            .iter()
            .map(|c| c.id)
            .collect();
        for id in old {
            this.session_mut().remove_control(id);
        }
        let id = this.session_mut().add_control(WidgetKind::Slider).unwrap();
        assert_eq!(id, 0);
        let slider = this.session().project().controls[0].node;
        let position = Position { x: 0.0, y: 0.0 };
        let source = this.session_mut().add_node("Constant", position).unwrap();
        let button = this.session_mut().add_node("Button", position).unwrap();
        this.session_mut().set_parameter(source, 0, 0.7).unwrap();
        this.session_mut().set_parameter(slider, 0, 0.2).unwrap();
        for (from, output, input) in [(source, 0, 0), (button, 1, 1)] {
            this.session_mut()
                .connect(Connection {
                    from,
                    output,
                    to: slider,
                    input,
                })
                .unwrap();
        }
        this.session_mut().render_at(0.0).unwrap();
        this.session_mut()
            .input_event(ControlEvent::Trigger(button));
        this.session_mut().render_at(0.0).unwrap();
        assert_eq!(
            this.session()
                .control_value(&this.session().project().controls[0]),
            0.7
        );
        cx.notify();
        (slider, button)
    });
    let from = center(cx, "widget-0");
    let to = from + point(px(20.0), px(0.0));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    view.update(cx, |this, _| {
        this.session_mut().render_at(0.0).unwrap();
        let binding = &this.session().project().controls[0];
        assert!((this.session().control_value(binding) - 0.8).abs() < 1e-5);
        assert!(
            (this
                .session()
                .project()
                .graph
                .node(slider)
                .unwrap()
                .parameters[0]
                - 0.8)
                .abs()
                < 1e-5
        );
        this.session_mut()
            .input_event(ControlEvent::Trigger(button));
        this.session_mut().render_at(0.0).unwrap();
        assert_eq!(
            this.session()
                .control_value(&this.session().project().controls[0]),
            0.7
        );
    });
}
