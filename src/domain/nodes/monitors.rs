use crate::{
    builtins::RoutingNode,
    capabilities::{AudioRecipe, Capabilities, ParameterStateBinding, WidgetKind},
    execution::{ScalarEvaluate, ScalarKernel},
    node::{Node, NodeDescriptor, Parameter},
    port::Port,
    registry::NodeRegistry,
    schema::NodeSchema,
    settings::NodeSettings,
};

static PREVIEW: NodeDescriptor = NodeDescriptor {
    type_id: "VideoPreview",
    name: "Video Preview",
    category: "Controls",
    inputs: &[Port::texture("Image")],
    outputs: &[],
    parameters: &[Parameter::new("Zoom", 1., 4., 1.)],
    capabilities: Capabilities {
        panel_preview: Some(0),
        widget: Some(WidgetKind::VideoPreview),
        ..Capabilities::NONE
    },
};

static BPM: NodeDescriptor = NodeDescriptor {
    type_id: "AudioBpmDetect",
    name: "Audio BPM Detect",
    category: "Audio",
    inputs: &[Port::audio("Audio")],
    outputs: &[
        Port::scalar("BPM"),
        Port::scalar("Beat offset seconds"),
        Port::scalar("Confidence"),
        Port::scalar("Phase"),
    ],
    parameters: &[],
    capabilities: Capabilities {
        audio: Some(AudioRecipe::Monitor { input: 0 }),
        ..Capabilities::NONE
    },
};

static WAVE: NodeDescriptor = NodeDescriptor {
    type_id: "AudioWaveform",
    name: "Audio Waveform",
    category: "Controls",
    inputs: &[Port::audio("Audio")],
    outputs: &[
        Port::scalar("Seek"),
        Port::scalar("Playhead"),
        Port::scalar("Request"),
        Port::scalar("Elapsed seconds"),
        Port::scalar("Duration seconds"),
    ],
    parameters: &[Parameter::new("Seek position", 0., 1., 0.)],
    capabilities: Capabilities {
        widget: Some(WidgetKind::Waveform),
        audio: Some(AudioRecipe::Monitor { input: 0 }),
        parameter_state: Some(ParameterStateBinding {
            parameter: 0,
            output: 1,
        }),
        ..Capabilities::NONE
    },
};

// Analysis and transport are snapshots from the previous tick. A monitor may
// safely feed commands back to its source without a same-frame graph cycle.
struct Monitor(&'static NodeDescriptor, ScalarEvaluate);
impl Node for Monitor {
    fn descriptor(&self) -> &'static NodeDescriptor {
        self.0
    }
    fn schema(&self, _: &NodeSettings) -> NodeSchema {
        let mut schema = NodeSchema::new(self.0);
        for port in &mut schema.outputs {
            port.delayed = true;
        }
        schema
    }
    fn feedback(&self) -> Option<ScalarKernel> {
        Some(ScalarKernel {
            evaluate: self.1,
            tap: None,
            state: vec![],
        })
    }
}

pub(crate) fn register(r: &mut NodeRegistry) {
    r.register(RoutingNode(&PREVIEW)).expect("preview");
    r.register(Monitor(&BPM, |c, _, out| {
        let read = |i| c.host.node_value(c.node, i);
        out[0] = read(0);
        out[1] = read(1);
        out[2] = read(2);
        out[3] = ((read(4) - out[1]) * out[0] / 60.).rem_euclid(1.);
    }))
    .expect("beat analysis");
    r.register(Monitor(&WAVE, |c, _, out| {
        let read = |i| c.host.node_value(c.node, i);
        out.copy_from_slice(&[
            c.parameters[0],
            read(3),
            f32::from(c.host.trigger(c.node)),
            read(4),
            read(5),
        ]);
    }))
    .expect("waveform");
}
