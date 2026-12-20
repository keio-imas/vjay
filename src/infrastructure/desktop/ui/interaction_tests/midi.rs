use super::*;
use vjay_application::control_io::*;
use vjay_domain::builtins::ids;

pub(super) struct Inputs {
    enabled: bool,
    ports: Vec<MidiPort>,
}
impl Default for Inputs {
    fn default() -> Self {
        Self {
            enabled: false,
            ports: vec![MidiPort {
                id: "controller-a".into(),
                name: "Controller A".into(),
                error: None,
                virtual_input: false,
            }],
        }
    }
}
impl ControlIo for Inputs {
    fn configure(&mut self, settings: &InputSettings) -> PortResult<String> {
        self.enabled = settings.midi;
        Ok("MIDI: Controller A".into())
    }
    fn poll(&mut self, _: &mut Vec<ControlEvent>) -> PortResult<()> {
        Ok(())
    }
    fn midi_ports(&self) -> &[MidiPort] {
        if self.enabled { &self.ports } else { &[] }
    }
}
#[gpui::test]
fn midi_node_starts_receiving_and_learns_from_inspector(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    let node = view.update(cx, |editor, cx| {
        let node = editor
            .session_mut()
            .add_node(ids::MIDI, Position { x: 40.0, y: 40.0 })
            .unwrap();
        editor.selection.only(node);
        cx.notify();
        node
    });
    assert!(cx.read(|cx| view.read(cx).session().input_settings.midi));
    let learn = center(cx, "midi-learn");
    cx.simulate_click(learn, Modifiers::none());
    view.update(cx, |editor, _| {
        assert_eq!(editor.session().midi_activity().learning, Some(node));
        editor.session_mut().input_event(ControlEvent::MidiFrom {
            source: "controller-a".into(),
            channel: 2,
            message: MidiMessage::Cc {
                controller: 74,
                value: 96,
            },
        });
        editor.session_mut().render_at(0.0).unwrap();
        let session = editor.session();
        let record = session.project().graph.node(node).unwrap();
        assert_eq!(record.parameters[0], 3.0);
        assert_eq!(record.parameters[1], 74.0);
        assert_eq!(record.settings.midi_source.as_deref(), Some("controller-a"));
        assert!((session.signal_value(node, 0).unwrap() - 96.0 / 127.0).abs() < 1e-6);
        assert!(session.midi_activity().learning.is_none());
        assert_eq!(session.midi_activity().received, 1);
    });
}

#[gpui::test]
fn panel_learns_without_node_and_restores_device_filter(cx: &mut TestAppContext) {
    use vjay_application::project::WidgetKind;
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.), px(940.)));
    let id = view.update(cx, |e, cx| {
        let id = e.session_mut().add_control(WidgetKind::Slider).unwrap();
        e.selected_control = Some(id);
        cx.notify();
        id
    });
    let at = center(cx, "learn-control-0");
    cx.simulate_click(at, Modifiers::none());
    view.update(cx, |e, _| {
        let s = e.session_mut();
        assert_eq!(s.panel_learning(), Some((id, 0)));
        assert!(s.midi_activity().learning.is_none());
        let event = |device: &str, value| ControlEvent::MidiFrom {
            source: device.into(),
            channel: 3,
            message: MidiMessage::Cc {
                controller: 7,
                value,
            },
        };
        s.input_event(event("controller-a", 127));
        s.render_at(0.).unwrap();
        let c = s
            .project()
            .controls
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .clone();
        assert_eq!(s.control_value(&c), 1.);
        assert_eq!(c.midi[0].as_ref().unwrap().channel, Some(3));
        let doc = s.project().document();
        s.restore(doc).unwrap();
        assert_eq!(
            s.project()
                .controls
                .iter()
                .find(|c| c.id == id)
                .unwrap()
                .midi,
            c.midi
        );
        s.input_event(event("controller-b", 0));
        s.render_at(0.1).unwrap();
        assert_eq!(s.control_value(&c), 1.);
        s.input_event(event("controller-a", 0));
        s.render_at(0.2).unwrap();
        assert_eq!(s.control_value(&c), 0.);
        let mut c = c;
        c.midi[0].as_mut().unwrap().mode = vjay_application::project::MidiMode::Relative;
        s.configure_control(c.clone()).unwrap();
        for _ in 0..3 {
            s.input_event(event("controller-a", 1));
        }
        s.render_at(0.3).unwrap();
        assert!((s.control_value(&c) - 3. / 127.).abs() < 1e-6);
        s.remove_control(id);
        s.input_event(event("controller-a", 1));
        s.render_at(0.4).unwrap();
        assert!((s.control_value(&c) - 3. / 127.).abs() < 1e-6);
    });
}

#[gpui::test]
fn osc_learning_and_argument_selection(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.), px(940.)));
    let node = view.update(cx, |e, cx| {
        let n = e
            .session_mut()
            .add_node(ids::OSC, Position { x: 20., y: 40. })
            .unwrap();
        e.selection.only(n);
        cx.notify();
        n
    });
    let at = center(cx, "learn-osc");
    cx.simulate_click(at, Modifiers::none());
    view.update(cx, |e, _| {
        let s = e.session_mut();
        assert_eq!(s.osc_learning(), Some(node));
        s.input_event(ControlEvent::Osc {
            address: "/xy".into(),
            value: 0.25,
        });
        s.input_event(ControlEvent::OscArgument {
            address: "/xy".into(),
            argument: 1,
            value: 0.75,
        });
        s.render_at(0.).unwrap();
        assert_eq!(s.signal_value(node, 0), Some(0.25));
        assert_eq!(s.signal_value(node, 1), Some(1.));
        assert_eq!(s.osc_channels().count(), 2);
        s.select_osc(node, "/xy".into(), 1).unwrap();
        s.render_at(0.1).unwrap();
        assert_eq!(s.signal_value(node, 0), Some(0.75));
        assert_eq!(s.signal_value(node, 1), Some(0.));
    });
}

#[gpui::test]
fn held_modifier_redirects_only_the_matching_encoder(cx: &mut TestAppContext) {
    use vjay_application::project::{MidiMode, WidgetKind};
    let (view, cx) = cx.add_window_view(editor);
    view.update(cx, |e, _| {
        let s = e.session_mut();
        let event = |message| ControlEvent::MidiFrom {
            source: "controller-a".into(),
            channel: 2,
            message,
        };
        let turn = |value| {
            event(MidiMessage::Cc {
                controller: 20,
                value,
            })
        };
        let hold = |velocity| event(MidiMessage::Note { note: 3, velocity });
        let mut bind = |sensitivity| {
            let id = s.add_control(WidgetKind::Slider).unwrap();
            s.learn_control(id, 0).unwrap();
            s.input_event(turn(0));
            s.render_at(0.).unwrap();
            let mut c = s
                .project()
                .controls
                .iter()
                .find(|c| c.id == id)
                .unwrap()
                .clone();
            let m = c.midi[0].as_mut().unwrap();
            m.mode = MidiMode::Relative;
            m.sensitivity = sensitivity;
            s.configure_control(c.clone()).unwrap();
            c
        };
        let a = bind(50);
        let b = bind(200);
        s.learn_modifier(b.id, 0).unwrap();
        s.input_event(hold(127));
        s.render_at(0.).unwrap();
        let data = serde_json::to_string(&s.project().document()).unwrap();
        s.restore(serde_json::from_str(&data).unwrap()).unwrap();
        s.input_settings.midi = true;
        for msg in [turn(2), hold(127), turn(3), hold(0), turn(2)] {
            s.input_event(msg);
        }
        s.render_at(0.1).unwrap();
        assert!((s.control_value(&a) - 2. / 127.).abs() < 1e-6);
        assert!((s.control_value(&b) - 6. / 127.).abs() < 1e-6);
    });
}
