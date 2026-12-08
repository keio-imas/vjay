use crate::{
    capabilities::{Capabilities, ParameterStateBinding, WidgetKind},
    execution::ScalarKernel,
    node::{Node, NodeDescriptor, Parameter},
    port::Port,
    registry::NodeRegistry,
};

struct Slider;
static DESCRIPTOR: NodeDescriptor = NodeDescriptor {
    type_id: "Slider",
    name: "Slider",
    category: "Controls",
    inputs: &[
        Port::scalar("Set value").optional(),
        Port::scalar("Set trigger").optional(),
    ],
    outputs: &[Port::scalar("Value")],
    parameters: &[
        Parameter::new("Value", -1e6, 1e6, 0.0),
        Parameter::new("Minimum", -1e6, 1e6, 0.0),
        Parameter::new("Maximum", -1e6, 1e6, 1.0),
    ],
    capabilities: Capabilities {
        widget: Some(WidgetKind::Slider),
        range_parameters: Some([1, 2]),
        parameter_state: Some(ParameterStateBinding {
            parameter: 0,
            output: 0,
        }),
        ..Capabilities::NONE
    },
};
impl Node for Slider {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &DESCRIPTOR
    }
    fn port_version(&self) -> u32 {
        1
    }
    fn migrate_input_port(&self, input: usize, from: u32) -> usize {
        if from == 0 {
            input.saturating_add(2)
        } else {
            input
        }
    }
    fn scalar(&self) -> Option<ScalarKernel> {
        Some(ScalarKernel {
            // Held value, previous manual parameter, previous gate, initialized.
            state: vec![0.0; 4],
            tap: None,
            evaluate: |context, state, output| {
                let manual = context.parameters[0] as f64;
                let initialized = state[3] != 0.0;
                if !initialized {
                    state[0] = manual;
                }
                let edited =
                    context.host.trigger(context.node) || initialized && manual != state[1];
                let gate = context.inputs[1].unwrap_or(0.0) > 0.5;
                if edited {
                    // A manual edit wins if both commands arrive in one frame.
                    state[0] = manual;
                } else if gate
                    && state[2] <= 0.5
                    && let Some(value) = context.inputs[0]
                {
                    let a = context.parameters[1];
                    let b = context.parameters[2];
                    state[0] = value.clamp(a.min(b), a.max(b)) as f64;
                }
                state[1] = manual;
                state[2] = f64::from(gate);
                state[3] = 1.0;
                output[0] = state[0] as f32;
            },
        })
    }
}
pub(crate) fn register(registry: &mut NodeRegistry) {
    registry.register(Slider).expect("valid slider node");
}
