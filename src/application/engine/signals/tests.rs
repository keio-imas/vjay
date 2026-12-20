use super::*;
use vjay_domain::builtins::ids;
use vjay_domain::graph::Graph;
use vjay_domain::{builtins::registry as builtin_registry, graph::Connection};
fn wire(g: &mut Graph, from: NodeId, output: usize, to: NodeId, input: usize) {
    g.connect(Connection {
        from,
        output,
        to,
        input,
    })
    .unwrap();
}
#[test]
fn external_controls_drive_math_and_gpu_parameters_without_rebuilding() {
    let f = builtin_registry();
    let mut g = Graph::default();
    let key = g.add(ids::KEYBOARD, &f).unwrap();
    let midi = g.add(ids::MIDI, &f).unwrap();
    let osc = g.add(ids::OSC, &f).unwrap();
    let add = g.add(ids::ADD, &f).unwrap();
    let multiply = g.add(ids::MULTIPLY, &f).unwrap();
    let solid = g.add(ids::SOLID, &f).unwrap();
    let output = g.add(ids::OUTPUT, &f).unwrap();
    wire(&mut g, key, 0, add, 0);
    wire(&mut g, midi, 0, add, 1);
    wire(&mut g, add, 0, multiply, 0);
    wire(&mut g, osc, 0, multiply, 1);
    wire(&mut g, multiply, 0, solid, 1);
    wire(&mut g, solid, 0, output, 0);
    let mut engine = SignalEngine::default();
    engine.rebuild(&g, &f).unwrap();
    let mut plan = crate::compiler::compile(&g, output, &f).unwrap();
    engine.bind(&mut plan);
    engine.events.extend([
        ControlEvent::Key {
            key: "space".into(),
            down: true,
        },
        ControlEvent::Midi {
            channel: 0,
            message: MidiMessage::Cc {
                controller: 1,
                value: 127,
            },
        },
        ControlEvent::Osc {
            address: "/vjay".into(),
            value: 0.25,
        },
    ]);
    engine.tick(0.0);
    engine.modulate(&mut plan);
    assert_eq!(engine.output(key, 1), Some(1.0));
    assert_eq!(engine.output(multiply, 0), Some(0.5));
    assert_eq!(plan.steps[0].operation.parameters[1], 0.5);
    engine.tick(0.1);
    assert_eq!(engine.output(key, 1), Some(0.0));
    engine.events.push(ControlEvent::Key {
        key: "space".into(),
        down: false,
    });
    engine.tick(0.2);
    engine.modulate(&mut plan);
    assert_eq!(engine.output(multiply, 0), Some(0.25));
}
#[test]
fn lfo_multi_outputs_and_tempo_state_survive_parameter_rebuilds() {
    let f = builtin_registry();
    let mut g = Graph::default();
    let lfo = g.add(ids::LFO, &f).unwrap();
    let tempo = g.add(ids::TEMPO, &f).unwrap();
    let mut engine = SignalEngine::default();
    engine.rebuild(&g, &f).unwrap();
    engine.tick(0.0);
    engine.tick(0.25);
    assert!((engine.output(lfo, 0).unwrap() - 1.0).abs() < 0.001);
    assert_eq!(engine.output(lfo, 2), Some(0.25));
    engine.events.extend([
        ControlEvent::Tap {
            node: Some(tempo),
            seconds: 10.0,
        },
        ControlEvent::Tap {
            node: Some(tempo),
            seconds: 11.0,
        },
    ]);
    engine.tick(0.25);
    assert_eq!(engine.output(tempo, 2), Some(60.0));
    g.set_parameter(lfo, 1, 0.5, &f).unwrap();
    engine.rebuild(&g, &f).unwrap();
    engine.tick(0.25);
    assert!((engine.output(lfo, 0).unwrap() - 0.5).abs() < 0.001);
    assert_eq!(engine.output(tempo, 2), Some(60.0));
}
#[test]
fn button_short_press_still_emits_one_trigger_and_midi_note_off_clears_gate() {
    let f = builtin_registry();
    let mut g = Graph::default();
    let button = g.add(ids::BUTTON, &f).unwrap();
    let counter = g.add(ids::COUNTER, &f).unwrap();
    let midi = g.add(ids::MIDI, &f).unwrap();
    wire(&mut g, button, 1, counter, 0);
    let mut engine = SignalEngine::default();
    engine.rebuild(&g, &f).unwrap();
    engine.events.push(ControlEvent::Trigger(button));
    engine.events.push(ControlEvent::Midi {
        channel: 0,
        message: MidiMessage::Note {
            note: 60,
            velocity: 100,
        },
    });
    engine.tick(0.0);
    assert_eq!(engine.output(counter, 0), Some(1.0));
    assert_eq!(engine.output(midi, 3), Some(1.0));
    engine.events.push(ControlEvent::Midi {
        channel: 0,
        message: MidiMessage::Note {
            note: 60,
            velocity: 0,
        },
    });
    engine.tick(0.1);
    assert_eq!(engine.output(counter, 0), Some(1.0));
    assert_eq!(engine.output(midi, 3), Some(0.0));
}

#[test]
fn midi_sources_remain_isolated_and_disconnect_clears_held_notes() {
    let f = builtin_registry();
    let mut g = Graph::default();
    let a = g.add(ids::MIDI, &f).unwrap();
    let b = g.add(ids::MIDI, &f).unwrap();
    let all = g.add(ids::MIDI, &f).unwrap();
    for (node, source) in [(a, Some("a")), (b, Some("b")), (all, None)] {
        g.set_parameter(node, 0, 3.0, &f).unwrap();
        g.set_parameter(node, 1, 74.0, &f).unwrap();
        g.set_settings(
            node,
            NodeSettings {
                midi_source: source.map(str::to_owned),
                ..Default::default()
            },
            &f,
        )
        .unwrap();
    }
    let mut signals = SignalEngine::default();
    signals.rebuild(&g, &f).unwrap();
    signals.events.extend([
        ControlEvent::MidiFrom {
            source: "a".into(),
            channel: 2,
            message: MidiMessage::Cc {
                controller: 74,
                value: 64,
            },
        },
        ControlEvent::MidiFrom {
            source: "b".into(),
            channel: 2,
            message: MidiMessage::Cc {
                controller: 74,
                value: 127,
            },
        },
        ControlEvent::MidiFrom {
            source: "a".into(),
            channel: 2,
            message: MidiMessage::Note {
                note: 60,
                velocity: 100,
            },
        },
    ]);
    signals.tick(0.0);
    assert_eq!(signals.output(a, 0), Some(64.0 / 127.0));
    assert_eq!(signals.output(b, 0), Some(1.0));
    assert_eq!(signals.output(a, 3), Some(1.0));
    assert_eq!(signals.output(b, 3), Some(0.0));
    signals.clear_midi();
    signals.tick(0.1);
    assert_eq!(signals.output(a, 3), Some(0.0));
    assert_eq!(signals.output(a, 0), Some(0.0));
    assert_eq!(signals.output(all, 0), Some(0.0));
}

#[test]
fn stale_offsets_have_a_bounded_fallback_instead_of_panicking() {
    let reference = ValueRef {
        constant_slot: None,
        source: Some(6),
        value: 0.25,
        min: 0.0,
        max: 1.0,
        wrap: None,
    };
    assert_eq!(reference.read(&[0.0; 3]), 0.25);
}

#[test]
fn tap_restarts_phase_and_drives_subdivisions_and_strobe() {
    let f = builtin_registry();
    let mut g = Graph::default();
    let tempo = g.add(ids::TEMPO, &f).unwrap();
    let button = g.add("Button", &f).unwrap();
    let phase = g.add("Phase", &f).unwrap();
    let strobe = g.add(ids::STROBE, &f).unwrap();
    g.set_parameter(phase, 1, 2., &f).unwrap();
    wire(&mut g, button, 1, tempo, 0);
    wire(&mut g, tempo, 1, phase, 0);
    wire(&mut g, phase, 0, strobe, 3);
    let mut e = SignalEngine::default();
    e.rebuild(&g, &f).unwrap();
    e.tick(8.);
    e.events.push(ControlEvent::Tap {
        node: Some(tempo),
        seconds: 8.2,
    });
    e.tick(8.2);
    e.events.push(ControlEvent::Trigger(button));
    e.tick(9.2);
    assert_eq!(e.output(tempo, 0), Some(1.));
    assert_eq!(e.output(tempo, 1), Some(0.));
    assert_eq!(e.output(tempo, 2), Some(60.));
    assert_eq!(e.output(tempo, 3), Some(1.));
    e.tick(9.45);
    assert_eq!(e.output(tempo, 0), Some(0.));
    assert_eq!(e.value(strobe, 2), Some(0.5));
    e.update_parameter(tempo, 2, 1.);
    e.events.push(ControlEvent::Trigger(tempo));
    e.tick(9.6);
    assert_eq!(e.output(tempo, 2), Some(120.));
    assert_eq!(e.value(strobe, 2), Some(0.));
}

#[test]
fn menu_outputs_match_after_renaming_and_shortening_the_list() {
    let f = builtin_registry();
    let mut g = Graph::default();
    let menu = g.add("Menu", &f).unwrap();
    let mut e = SignalEngine::default();
    let mut settings = g.node(menu).unwrap().settings.clone();
    settings
        .properties
        .insert("menu.items".into(), "青\n\n 赤 \n白".into());
    g.set_settings(menu, settings.clone(), &f).unwrap();
    e.rebuild(&g, &f).unwrap();
    e.update_parameter(menu, 0, 1.2);
    e.tick(0.);
    assert_eq!(e.output(menu, 0), Some(1.));
    assert_eq!(e.text_output(menu, 1), Some("赤"));
    g.set_parameter(menu, 0, 2., &f).unwrap();
    settings
        .properties
        .insert("menu.items".into(), "A\nB".into());
    g.set_settings(menu, settings, &f).unwrap();
    e.rebuild(&g, &f).unwrap();
    e.tick(1.);
    assert_eq!(e.output(menu, 0), Some(1.));
    assert_eq!(e.text_output(menu, 1), Some("B"));
}

#[test]
fn casts_across_multiple_domains_propagate_in_one_tick() {
    let f = builtin_registry();
    let mut g = Graph::default();
    let display = g.add("NumberToText", &f).unwrap();
    let number = g.add("TextToNumber", &f).unwrap();
    let source = g.add("NumberToText", &f).unwrap();
    let files = g.add("Files", &f).unwrap();
    let names = g.add("FileToText", &f).unwrap();
    let parser = g.add("TextToNumber", &f).unwrap();
    wire(&mut g, source, 0, number, 0);
    wire(&mut g, number, 0, display, 0);
    wire(&mut g, files, 0, names, 0);
    wire(&mut g, names, 1, parser, 0);
    let mut e = SignalEngine::default();
    e.rebuild(&g, &f).unwrap();
    e.events.push(ControlEvent::NodeFile {
        node: files,
        values: vec![Some(std::sync::Arc::from(std::path::Path::new(
            "音源/128.mov",
        )))],
    });
    e.update_parameter(source, 0, 61.25);
    e.update_parameter(source, 1, 2.);
    e.update_parameter(display, 1, 1.);
    e.tick(0.);
    assert_eq!(e.text_output(source, 0), Some("00:01:01.250"));
    assert_eq!(e.text_output(display, 0), Some("61.25"));
    assert_eq!(e.output(number, 1), Some(1.));
    assert_eq!(e.text_output(names, 2), Some("mov"));
    assert_eq!(e.output(parser, 0), Some(128.));
    e.events.push(ControlEvent::NodeFile {
        node: files,
        values: vec![None],
    });
    e.update_parameter(source, 0, -0.5);
    e.update_parameter(parser, 0, 42.);
    e.tick(1.);
    assert_eq!(e.text_output(display, 0), Some("-0.50"));
    assert_eq!(e.output(parser, 0), Some(42.));
    assert_eq!(e.output(parser, 1), Some(0.));
}
