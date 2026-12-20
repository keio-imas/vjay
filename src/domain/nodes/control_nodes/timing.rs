use crate::builtins::{SignalNode, ids, scalar};
use crate::{
    capabilities::*,
    node::{NodeDescriptor, Parameter as P},
    port::Port,
    registry::NodeRegistry,
};
static LFO: NodeDescriptor = NodeDescriptor {
    type_id: ids::LFO,
    category: "Signals",
    capabilities: Capabilities::NONE,
    name: "LFO",
    inputs: &[Port::scalar("Phase").optional()],
    outputs: &[
        Port::scalar("Sine"),
        Port::scalar("Triangle"),
        Port::scalar("Saw"),
        Port::scalar("Square"),
    ],
    parameters: &[
        P::new("Frequency", -40.0, 40.0, 1.0),
        P::new("Amplitude", -1000.0, 1000.0, 1.0),
        P::new("Offset", -1000.0, 1000.0, 0.0),
        P::new("Phase", 0.0, 1.0, 0.0),
    ],
};

static TEMPO: NodeDescriptor = NodeDescriptor {
    type_id: ids::TEMPO,
    category: "Signals",
    capabilities: Capabilities {
        tap: true,
        momentary_parameter: Some(3),
        ..Capabilities::NONE
    },
    name: "Tap tempo",
    inputs: &[Port::scalar("Tap").optional()],
    outputs: &[
        Port::scalar("Beat"),
        Port::scalar("Phase"),
        Port::scalar("BPM"),
        Port::scalar("Frequency (Hz)"),
    ],
    parameters: &[
        P::new("BPM", 20.0, 300.0, 120.0),
        P::new("Division", 1.0, 16.0, 1.0),
        P::new("BPM source", 0., 1., 0.).choices(&["Tap", "Manual"]),
        P::new("Reset phase", 0., 1., 0.),
    ],
};

pub(super) fn register(registry: &mut NodeRegistry) {
    registry
        .register(SignalNode {
            descriptor: &LFO,
            evaluate: scalar::lfo,
            cells: 1,
            tap: None,
        })
        .expect("valid built-in definition");
    registry.register(Tempo).expect("valid tempo");
    registry
        .register(SignalNode {
            descriptor: &PHASE,
            cells: 3,
            tap: None,
            evaluate: |c, s, o| {
                let p = c.parameters;
                let reset = c.inputs[1].unwrap_or_default() > 0.;
                let edge = reset && s[2] == 0.;
                s[2] = f64::from(reset);
                if let Some(source) = c.inputs[0] {
                    if edge {
                        s[1] = source as f64;
                    }
                    s[0] = (source as f64 - s[1]).rem_euclid(1.);
                } else {
                    s[0] = if edge {
                        0.
                    } else {
                        (s[0] + c.delta * p[0] as f64).rem_euclid(1.)
                    };
                }
                let phase = (s[0] as f32 * p[1].round() + p[2]).rem_euclid(1.);
                o.copy_from_slice(&[phase, f32::from(phase < p[3])]);
            },
        })
        .expect("valid phase");
}
struct Tempo;
impl crate::node::Node for Tempo {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &TEMPO
    }
    fn migrate_parameters(&self, v: &mut Vec<f32>) {
        if v.len() == 2 {
            v.extend([0., 0.]);
        }
    }
    fn scalar(&self) -> Option<crate::execution::ScalarKernel> {
        Some(crate::execution::ScalarKernel {
            state: vec![0.; scalar::TAP_CELLS + 3],
            tap: Some(scalar::tap),
            evaluate: scalar::tempo,
        })
    }
}
static PHASE: NodeDescriptor = NodeDescriptor {
    type_id: "Phase",
    name: "Phase",
    category: "Timing",
    capabilities: Capabilities::NONE,
    inputs: &[
        Port::scalar("Phase").optional(),
        Port::scalar("Reset").optional(),
    ],
    outputs: &[Port::scalar("Phase"), Port::scalar("Pulse")],
    parameters: &[
        P::new("Frequency (Hz)", 0., 40., 1.),
        P::new("Multiplier", 1., 16., 1.),
        P::new("Offset", -1., 1., 0.),
        P::new("Duty", 0., 1., 0.5),
    ],
};
