use super::*;
use vjay_domain::{
    builtins::{ids, registry},
    execution::ScalarRoute,
    graph::{Connection, Graph},
    node::{Node, NodeDescriptor},
    port::Port,
};

fn wire(graph: &mut Graph, from: NodeId, output: usize, to: NodeId, input: usize) -> Connection {
    let edge = Connection {
        from,
        output,
        to,
        input,
    };
    graph.connect(edge).unwrap();
    edge
}

#[test]
fn null_chains_follow_live_values_and_reconnect_without_changing_downstream_wires() {
    let nodes = registry();
    let mut graph = Graph::default();
    let source = graph.add(ids::CONSTANT, &nodes).unwrap();
    let replacement = graph.add(ids::CONSTANT, &nodes).unwrap();
    let first = graph.add("Null", &nodes).unwrap();
    let last = graph.add("Null", &nodes).unwrap();
    let multiply = graph.add(ids::MULTIPLY, &nodes).unwrap();
    graph.set_parameter(replacement, 0, 0.75, &nodes).unwrap();
    graph.set_parameter(multiply, 1, 2.0, &nodes).unwrap();
    let upstream = wire(&mut graph, source, 0, first, 0);
    let downstream = [
        wire(&mut graph, first, 0, last, 0),
        wire(&mut graph, last, 0, multiply, 0),
    ];
    let mut engine = SignalEngine::default();
    engine.rebuild(&graph, &nodes).unwrap();
    assert!(
        engine
            .steps
            .iter()
            .all(|s| s.node != first && s.node != last)
    );
    let cells = engine.values.len();
    for value in [-0.875, 0.0, 0.125, 42.5] {
        engine.update_parameter(source, 0, value);
        engine.tick(0.0);
        assert_eq!(engine.output(first, 0).unwrap().to_bits(), value.to_bits());
        assert_eq!(engine.output(last, 0).unwrap().to_bits(), value.to_bits());
        assert_eq!(engine.output(multiply, 0), Some(value * 2.0));
    }
    let extra = graph.add("Null", &nodes).unwrap();
    wire(&mut graph, last, 0, extra, 0);
    engine.rebuild(&graph, &nodes).unwrap();
    assert_eq!(
        engine.values.len(),
        cells,
        "connected routes allocate no value cells"
    );
    graph
        .reconnect(
            upstream,
            Connection {
                from: replacement,
                ..upstream
            },
        )
        .unwrap();
    engine.rebuild(&graph, &nodes).unwrap();
    engine.tick(0.1);
    assert_eq!(engine.output(extra, 0), Some(0.75));
    assert_eq!(engine.output(multiply, 0), Some(1.5));
    assert!(downstream.iter().all(|&edge| graph.has_connection(edge)));
    graph.disconnect(first, 0);
    engine.rebuild(&graph, &nodes).unwrap();
    engine.tick(0.2);
    assert_eq!(engine.output(extra, 0), Some(0.0));
    assert_eq!(engine.output(multiply, 0), Some(0.0));
    graph.remove(first).unwrap();
    engine.rebuild(&graph, &nodes).unwrap();
    engine.tick(0.3);
    assert_eq!(engine.output(first, 0), None);
    assert_eq!(engine.output(last, 0), Some(0.0));
}

#[test]
fn null_preserves_large_computed_values_and_single_frame_triggers() {
    let nodes = registry();
    let mut graph = Graph::default();
    let multiply = graph.add(ids::MULTIPLY, &nodes).unwrap();
    graph.set_parameter(multiply, 0, 2500.0, &nodes).unwrap();
    graph.set_parameter(multiply, 1, -2500.0, &nodes).unwrap();
    let value = graph.add("Null", &nodes).unwrap();
    wire(&mut graph, multiply, 0, value, 0);
    let button = graph.add(ids::BUTTON, &nodes).unwrap();
    let pulse = graph.add("Null", &nodes).unwrap();
    let counter = graph.add(ids::COUNTER, &nodes).unwrap();
    wire(&mut graph, button, 1, pulse, 0);
    wire(&mut graph, pulse, 0, counter, 0);
    let mut engine = SignalEngine::default();
    engine.rebuild(&graph, &nodes).unwrap();
    engine.tick(0.0);
    assert_eq!(engine.output(value, 0), Some(-6_250_000.0));
    let start = engine.output(counter, 0).unwrap();
    engine.events.push(ControlEvent::Trigger(button));
    engine.tick(0.1);
    assert_eq!(engine.output(pulse, 0), Some(1.0));
    assert_eq!(engine.output(counter, 0), Some(start + 1.0));
    engine.tick(0.2);
    assert_eq!(engine.output(pulse, 0), Some(0.0));
    assert_eq!(engine.output(counter, 0), Some(start + 1.0));
}

#[test]
fn disconnected_route_chains_share_one_zero_without_a_kernel() {
    let nodes = registry();
    let mut graph = Graph::default();
    let a = graph.add("Null", &nodes).unwrap();
    let b = graph.add("Null", &nodes).unwrap();
    let c = graph.add("Null", &nodes).unwrap();
    wire(&mut graph, b, 0, a, 0); // Insertion order differs from dependency order.
    let mut engine = SignalEngine::default();
    engine.rebuild(&graph, &nodes).unwrap();
    assert!(engine.steps.is_empty());
    assert_eq!(engine.values.len(), 1);
    engine.tick(0.0);
    for node in [a, b, c] {
        assert_eq!(engine.output(node, 0), Some(0.0));
    }
}

struct ExtensionRelay(&'static [ScalarRoute]);
static EXTENSION: NodeDescriptor = NodeDescriptor {
    type_id: "ExampleRelay",
    name: "Extension relay",
    category: "Test",
    inputs: &[
        Port::scalar("Left"),
        Port::scalar("Right"),
        Port::texture("Image").optional(),
    ],
    outputs: &[Port::scalar("Right"), Port::scalar("Left")],
    parameters: &[],
    capabilities: vjay_domain::capabilities::Capabilities::NONE,
};
impl Node for ExtensionRelay {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &EXTENSION
    }
    fn scalar_routes(&self) -> &'static [ScalarRoute] {
        self.0
    }
}

#[test]
fn routing_supports_open_extensions_and_multiple_outputs() {
    let mut nodes = registry();
    nodes
        .register(ExtensionRelay(&[
            ScalarRoute {
                input: 1,
                output: 0,
            },
            ScalarRoute {
                input: 0,
                output: 1,
            },
        ]))
        .unwrap();
    let mut graph = Graph::default();
    let left = graph.add(ids::CONSTANT, &nodes).unwrap();
    let right = graph.add(ids::CONSTANT, &nodes).unwrap();
    let relay = graph.add("ExampleRelay", &nodes).unwrap();
    graph.set_parameter(left, 0, -0.125, &nodes).unwrap();
    graph.set_parameter(right, 0, 0.625, &nodes).unwrap();
    wire(&mut graph, left, 0, relay, 0);
    wire(&mut graph, right, 0, relay, 1);
    let mut engine = SignalEngine::default();
    engine.rebuild(&graph, &nodes).unwrap();
    engine.tick(0.0);
    assert_eq!(engine.output(relay, 0), Some(0.625));
    assert_eq!(engine.output(relay, 1), Some(-0.125));
    assert!(engine.steps.iter().all(|s| s.node != relay));
}

#[test]
fn malformed_extension_routes_fail_without_panicking() {
    for routes in [
        &[ScalarRoute {
            input: usize::MAX,
            output: 0,
        }][..],
        &[ScalarRoute {
            input: 0,
            output: usize::MAX,
        }][..],
        &[ScalarRoute {
            input: 2,
            output: 0,
        }][..],
        &[ScalarRoute {
            input: 0,
            output: 0,
        }][..], // An output is missing.
        &[
            ScalarRoute {
                input: 0,
                output: 0,
            },
            ScalarRoute {
                input: 1,
                output: 0,
            },
        ][..],
    ] {
        let mut nodes = registry();
        nodes.register(ExtensionRelay(routes)).unwrap();
        let mut graph = Graph::default();
        graph.add("ExampleRelay", &nodes).unwrap();
        assert!(SignalEngine::default().rebuild(&graph, &nodes).is_err());
    }
}
