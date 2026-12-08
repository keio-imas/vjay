use super::*;
use crate::control_io::ControlEvent;
use vjay_domain::graph::Connection;

#[test]
fn triggered_slider_updates_its_control_and_manual_edits_take_over_without_repreparing() {
    let (mut session, counts, _) = fixture(Project::demo(&builtin_registry()).unwrap().document());
    let id = session.add_control(WidgetKind::Slider).unwrap();
    let binding = session
        .project()
        .controls
        .iter()
        .find(|c| c.id == id)
        .unwrap()
        .clone();
    let slider = binding.node;
    assert_eq!(
        session
            .project()
            .graph
            .node(slider)
            .unwrap()
            .type_id
            .as_ref(),
        ids::SLIDER
    );
    let position = Point { x: 0.0, y: 0.0 };
    let source = session.add_node(ids::CONSTANT, position).unwrap();
    let button = session.add_node(ids::BUTTON, position).unwrap();
    session.set_parameter(source, 0, 0.8).unwrap();
    session.set_parameter(slider, 0, 0.2).unwrap();
    for (from, output, input) in [(source, 0, 0), (button, 1, 1)] {
        session
            .connect(Connection {
                from,
                output,
                to: slider,
                input,
            })
            .unwrap();
    }
    session.render_at(0.0).unwrap();
    let prepares = counts.borrow().prepares;
    assert!(
        !session.parameter_driven(slider, 0),
        "Set value must keep the widget editable"
    );
    assert_eq!(session.control_value(&binding), 0.2);
    session.input_event(ControlEvent::Trigger(button));
    session.render_at(0.0).unwrap(); // Paused/repeated time also works.
    assert_eq!(session.control_value(&binding), 0.8);
    session.set_parameter(source, 0, 0.9).unwrap();
    session.render_at(0.0).unwrap();
    assert_eq!(
        session.control_value(&binding),
        0.8,
        "source changes need a trigger"
    );
    session.set_parameter(slider, 0, 0.2).unwrap(); // Same stored parameter, different live value.
    session.render_at(0.0).unwrap();
    assert_eq!(session.control_value(&binding), 0.2);
    session.input_event(ControlEvent::Trigger(button));
    session.set_parameter(slider, 0, 0.4).unwrap();
    session.render_at(0.0).unwrap();
    assert_eq!(
        session.control_value(&binding),
        0.4,
        "manual edit wins simultaneous commands"
    );
    session.render_at(0.0).unwrap();
    session.input_event(ControlEvent::Trigger(button));
    session.render_at(0.0).unwrap();
    assert_eq!(session.control_value(&binding), 0.9);
    assert_eq!(counts.borrow().prepares, prepares);
    let unused = session.add_node("Null", position).unwrap();
    session.render_at(0.1).unwrap();
    assert_eq!(
        session.control_value(&binding),
        0.9,
        "graph rebuild retains the held state"
    );
    session.remove_nodes(&[unused]).unwrap();
    session.render_at(0.2).unwrap();
    let after_edit = counts.borrow().prepares;
    session.set_parameter(slider, 0, 0.6).unwrap();
    session.render_at(0.3).unwrap();
    assert_eq!(session.control_value(&binding), 0.6);
    assert_eq!(counts.borrow().prepares, after_edit);
}

#[test]
fn slider_samples_on_edges_clamps_external_values_and_ignores_missing_values() {
    let (mut session, _, _) = fixture(Project::demo(&builtin_registry()).unwrap().document());
    let id = session.add_control(WidgetKind::Slider).unwrap();
    let binding = session
        .project()
        .controls
        .iter()
        .find(|c| c.id == id)
        .unwrap()
        .clone();
    let slider = binding.node;
    let position = Point { x: 0.0, y: 0.0 };
    let source = session.add_node(ids::CONSTANT, position).unwrap();
    let gate = session.add_node(ids::CONSTANT, position).unwrap();
    session
        .connect(Connection {
            from: source,
            output: 0,
            to: slider,
            input: 0,
        })
        .unwrap();
    session
        .connect(Connection {
            from: gate,
            output: 0,
            to: slider,
            input: 1,
        })
        .unwrap();
    session.set_parameter(source, 0, 5.0).unwrap();
    session.set_parameter(gate, 0, 1.0).unwrap();
    session.render_at(0.0).unwrap();
    assert_eq!(
        session.control_value(&binding),
        1.0,
        "first-frame gate must be accepted"
    );
    session.set_parameter(source, 0, 0.25).unwrap();
    session.render_at(0.1).unwrap();
    assert_eq!(
        session.control_value(&binding),
        1.0,
        "a held gate only samples once"
    );
    session.set_parameter(slider, 0, 0.5).unwrap();
    session.render_at(0.2).unwrap();
    assert_eq!(session.control_value(&binding), 0.5);
    session.set_parameter(gate, 0, 0.0).unwrap();
    session.render_at(0.3).unwrap();
    session.set_parameter(gate, 0, 1.0).unwrap();
    session.render_at(0.4).unwrap();
    assert_eq!(session.control_value(&binding), 0.25);
    session.disconnect(slider, 0);
    session.set_parameter(gate, 0, 0.0).unwrap();
    session.render_at(0.5).unwrap();
    session.set_parameter(gate, 0, 1.0).unwrap();
    session.render_at(0.6).unwrap();
    assert_eq!(session.control_value(&binding), 0.25);
}
