use crate::{
    builtins::SignalNode,
    capabilities::{Capabilities, RateBinding},
    node::{NodeDescriptor, Parameter as P},
    port::Port,
    registry::NodeRegistry,
};
static D: NodeDescriptor = NodeDescriptor {
    type_id: "DeckRate",
    name: "Deck Rate",
    category: "Timing",
    inputs: &[
        Port::scalar("Nudge backward").optional(),
        Port::scalar("Nudge forward").optional(),
    ],
    outputs: &[Port::scalar("Speed")],
    parameters: &[
        P::new("Sync mode", 0.0, 1.0, 0.0).choices(&["By ear", "BPM ratio"]),
        P::new("Playback rate %", 0.0, 400.0, 100.0),
        P::new("Pitch range %", 0.01, 100.0, 16.0),
        P::new("Clip BPM", 20.0, 999.0, 120.0),
        P::new("DJ BPM", 20.0, 999.0, 120.0),
        P::new("Fine rate %", -20.0, 20.0, 0.0),
        P::new("Nudge step %", 0.0, 20.0, 2.0),
    ],
    capabilities: Capabilities {
        rate: Some(RateBinding {
            nudge: Some(6),
            mode: 0,
            rate: 1,
            range: 2,
            clip_bpm: 3,
            dj_bpm: 4,
            trim: 5,
            speed_output: 0,
        }),
        ..Capabilities::NONE
    },
};
pub(crate) fn register(r: &mut NodeRegistry) {
    r.register(SignalNode {
        descriptor: &JOG,
        cells: 2,
        tap: None,
        evaluate: jog,
    })
    .expect("valid jog wheel");
    r.register(ClipBeat).expect("valid clip clock");
    r.register(SignalNode {
        descriptor: &D,
        cells: 0,
        tap: None,
        evaluate: |c, _, o| {
            let p = c.parameters;
            let rate = if p[0] < 0.5 {
                p[1] * 0.01
            } else {
                p[4] / p[3] * (1.0 + p[5] * 0.01)
            };
            let nudge = (c.inputs[1].unwrap_or(0.0) - c.inputs[0].unwrap_or(0.0)) * p[6] * 0.01;
            o[0] = rate * (1.0 + nudge).max(0.0);
        },
    })
    .expect("valid deck rate");
}

struct ClipBeat;
impl crate::node::Node for ClipBeat {
    fn port_version(&self) -> u32 {
        1
    }
    fn migrate_input_port(&self, input: usize, from: u32) -> usize {
        if from == 0 && input >= 4 {
            input.saturating_add(2)
        } else {
            input
        }
    }
    fn descriptor(&self) -> &'static NodeDescriptor {
        &BEAT
    }
    fn migrate_parameters(&self, v: &mut Vec<f32>) {
        if v.len() == 2 {
            v.push(0.);
        }
    }
    fn scalar(&self) -> Option<crate::execution::ScalarKernel> {
        Some(crate::execution::ScalarKernel {
            state: vec![0.; 2 * crate::builtins::scalar::TAP_CELLS + 2],
            tap: None,
            evaluate: crate::builtins::scalar::clip_beat,
        })
    }
}
static BEAT: NodeDescriptor = NodeDescriptor {
    type_id: "ClipBeat",
    name: "Clip Beat",
    category: "Timing",
    capabilities: Capabilities::NONE,
    inputs: &[
        Port::scalar("Elapsed seconds"),
        Port::scalar("Tap").optional(),
        Port::scalar("DJ phase").optional(),
        Port::scalar("Align").optional(),
        Port::scalar("Detected BPM").optional(),
        Port::scalar("Beat offset seconds").optional(),
    ],
    outputs: &[
        Port::scalar("BPM"),
        Port::scalar("Phase"),
        Port::scalar("Jog seconds"),
    ],
    parameters: &[
        P::new("BPM", 20., 300., 120.),
        P::new("BPM source", 0., 2., 0.).choices(&["Tap", "Manual", "Auto"]),
        P::new("Clock bank", 0., 1., 0.).choices(&["1", "2"]),
    ],
};

static JOG: NodeDescriptor = NodeDescriptor {
    type_id: "JogWheel",
    name: "Jog Wheel",
    category: "Timing",
    inputs: &[
        Port::scalar("−100 ms").optional(),
        Port::scalar("−10 ms").optional(),
        Port::scalar("+10 ms").optional(),
        Port::scalar("+100 ms").optional(),
        Port::scalar("Jog seconds").optional(),
        Port::scalar("Steps").optional(),
    ],
    outputs: &[Port::scalar("Jog seconds")],
    parameters: &[P::new("ms per step", 0.001, 100., 5.)],
    capabilities: Capabilities {
        encoder_parameter: Some(0),
        ..Capabilities::NONE
    },
};
fn jog(c: &crate::execution::ScalarContext<'_>, s: &mut [f64], out: &mut [f32]) {
    let [back, minus, plus, forward, seconds, steps] =
        std::array::from_fn(|i| c.inputs[i].unwrap_or_default());
    let turns = steps + c.host.detents(c.node);
    let delta = seconds
        + ((forward - back) * 100. + (plus - minus) * 10. + turns * c.parameters[0]) * 0.001;
    // Media commands are edge-triggered. Re-arm identical consecutive impulses
    // for one tick and carry the displacement into the next evaluation.
    let total = (s[0] as f32 + delta).clamp(-7200., 7200.);
    if total != 0. && total == s[1] as f32 {
        s[0] = total as f64;
        out[0] = 0.;
    } else {
        s[0] = 0.;
        out[0] = total;
    }
    s[1] = out[0] as f64;
}
