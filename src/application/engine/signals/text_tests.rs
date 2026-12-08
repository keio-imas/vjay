use super::*;
use vjay_domain::graph::Graph;
use vjay_domain::{
    builtins::{ids, registry},
    graph::Connection,
};
#[test]
fn text_inputs_keep_fallback_and_connected_empty_distinct_and_only_invalidate_on_change() {
    let f = registry();
    let mut g = Graph::default();
    let value = g.add("TextValue", &f).unwrap();
    let text = g.add("Text", &f).unwrap();
    let output = g.add(ids::OUTPUT, &f).unwrap();
    g.connect(Connection {
        from: text,
        output: 0,
        to: output,
        input: 0,
    })
    .unwrap();
    let mut s = SignalEngine::default();
    s.rebuild(&g, &f).unwrap();
    s.tick(0.0);
    assert_eq!(s.text_output(text, 1), Some("VJAY"));
    g.connect(Connection {
        from: value,
        output: 0,
        to: text,
        input: 0,
    })
    .unwrap();
    let mut settings = g.node(value).unwrap().settings.clone();
    settings
        .properties
        .insert("content.text".into(), "曲名 / Album".into());
    g.set_settings(value, settings.clone(), &f).unwrap();
    s.rebuild(&g, &f).unwrap();
    let mut plan = crate::compiler::compile(&g, output, &f).unwrap();
    s.bind(&mut plan);
    s.tick(0.1);
    s.modulate(&mut plan);
    let step = plan.steps.iter().find(|p| p.node == text).unwrap();
    assert_eq!(
        step.operation.prepared.as_ref().unwrap().properties["content.text"],
        "曲名 / Album"
    );
    let revision = step.prepared_revision;
    for i in 2..20 {
        s.tick(i as f64 / 10.0);
        s.modulate(&mut plan);
    }
    assert_eq!(plan.steps[0].prepared_revision, revision);
    settings
        .properties
        .insert("content.text".into(), String::new());
    g.set_settings(value, settings, &f).unwrap();
    s.rebuild(&g, &f).unwrap();
    s.bind(&mut plan);
    s.tick(2.0);
    s.modulate(&mut plan);
    assert_eq!(s.text_output(text, 1), Some(""));
    assert!(plan.steps[0].prepared_revision > revision);
    assert_eq!(
        plan.steps[0]
            .operation
            .prepared
            .as_ref()
            .unwrap()
            .properties["content.text"],
        ""
    );
    g.disconnect(text, 0);
    s.rebuild(&g, &f).unwrap();
    s.tick(2.1);
    assert_eq!(s.text_output(text, 1), Some("VJAY"));
}

#[test]
fn text_stream_selects_lines_from_live_scalar_input_in_the_same_tick() {
    let nodes = registry();
    let mut graph = Graph::default();
    let index = graph.add(ids::CONSTANT, &nodes).unwrap();
    let stream = graph.add("TextStream", &nodes).unwrap();
    let text = graph.add("Text", &nodes).unwrap();
    let output = graph.add(ids::OUTPUT, &nodes).unwrap();
    let mut settings = graph.node(stream).unwrap().settings.clone();
    settings
        .properties
        .insert("content.text".into(), " 一行目 \r\n\n三行目\n".into());
    graph.set_settings(stream, settings, &nodes).unwrap();
    for (from, to) in [(index, stream), (stream, text), (text, output)] {
        graph
            .connect(Connection {
                from,
                to,
                input: 0,
                output: 0,
            })
            .unwrap();
    }
    let mut signals = SignalEngine::default();
    signals.rebuild(&graph, &nodes).unwrap();
    let mut plan = crate::compiler::compile(&graph, output, &nodes).unwrap();
    signals.bind(&mut plan);
    for (value, expected) in [
        (0.0, " 一行目 "),
        (1.0, ""),
        (2.9, "三行目"),
        (3.0, ""),
        (99.0, ""),
    ] {
        assert!(signals.update_parameter(index, 0, value));
        signals.tick(value as f64);
        signals.modulate(&mut plan);
        assert_eq!(signals.text_output(stream, 0), Some(expected));
        assert_eq!(signals.text_output(text, 1), Some(expected));
        let step = plan.steps.iter().find(|s| s.node == text).unwrap();
        assert_eq!(
            step.operation.prepared.as_ref().unwrap().properties["content.text"],
            expected
        );
        let revision = step.prepared_revision;
        signals.tick(value as f64 + 0.01);
        signals.modulate(&mut plan);
        assert_eq!(
            plan.steps
                .iter()
                .find(|s| s.node == text)
                .unwrap()
                .prepared_revision,
            revision
        );
    }
    signals.update_parameter(stream, 1, 2.0); // Wrap: 6 % 4 = 2.
    signals.update_parameter(index, 0, 6.0);
    signals.tick(100.0);
    assert_eq!(signals.text_output(stream, 0), Some("三行目"));
    signals.update_parameter(stream, 1, 1.0); // Clamp to the trailing blank line.
    signals.tick(101.0);
    assert_eq!(signals.text_output(stream, 0), Some(""));
    let mut settings = graph.node(stream).unwrap().settings.clone();
    settings
        .properties
        .insert("content.text".into(), "A\nB".into());
    graph.set_settings(stream, settings, &nodes).unwrap();
    graph.set_parameter(stream, 1, 1.0, &nodes).unwrap();
    graph.set_parameter(index, 0, 99.0, &nodes).unwrap();
    // Project round trips preserve the editable lyrics and ordinary connections.
    let mut project = crate::project::Project::empty(&nodes).unwrap();
    project.graph = graph;
    project.output = Some(output);
    project.positions = project
        .graph
        .nodes()
        .iter()
        .map(|n| crate::project::NodePosition {
            node: n.id,
            position: crate::project::Point {
                x: n.id.0 as f32 * 100.0,
                y: 0.0,
            },
        })
        .collect();
    let saved = serde_json::to_string(&project.document()).unwrap();
    let document: crate::project::ProjectDocument = serde_json::from_str(&saved).unwrap();
    let project = crate::project::Project::restore(document, &nodes).unwrap();
    let graph = project.graph;
    signals.rebuild(&graph, &nodes).unwrap();
    signals.tick(102.0);
    assert_eq!(signals.text_output(stream, 0), Some("B"));
}

#[test]
fn text_stream_accepts_lyrics_longer_than_a_single_property_line() {
    let nodes = registry();
    let mut graph = Graph::default();
    let stream = graph.add("TextStream", &nodes).unwrap();
    let mut settings = graph.node(stream).unwrap().settings.clone();
    settings
        .properties
        .insert("content.text".into(), "Lyric line\n".repeat(1000));
    graph
        .set_settings(stream, settings.clone(), &nodes)
        .unwrap();
    settings
        .properties
        .insert("content.text".into(), "x".repeat(256 * 1024 + 1));
    assert!(graph.set_settings(stream, settings, &nodes).is_err());
    let mut signals = SignalEngine::default();
    signals.rebuild(&graph, &nodes).unwrap();
    signals.update_parameter(stream, 0, 999.0);
    signals.tick(0.0);
    assert_eq!(signals.text_output(stream, 0), Some("Lyric line"));
    signals.update_parameter(stream, 0, 1000.0);
    signals.tick(1.0);
    assert_eq!(signals.text_output(stream, 0), Some(""));
}
