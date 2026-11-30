use crate::{
    capabilities::Capabilities,
    execution::{ImageKernel, ShaderSource},
    node::{Node, NodeDescriptor, Parameter},
    port::Port,
    registry::NodeRegistry,
    settings::NodeSettings,
};

struct Ascii;
static DESCRIPTOR: NodeDescriptor = NodeDescriptor {
    type_id: super::builtins::ids::ASCII,
    name: "ASCII Art",
    category: "Effects",
    capabilities: Capabilities::NONE,
    inputs: &[Port::texture("Image")],
    outputs: &[Port::texture("Image")],
    parameters: &[
        Parameter::new("Cell size", 4.0, 96.0, 10.0),
        Parameter::new("Cell aspect", 1.0, 3.0, 1.6),
        Parameter::new("Contrast", 0.0, 4.0, 1.0),
        Parameter::new("Brightness", -1.0, 1.0, 0.0),
        Parameter::new("Color", 0.0, 3.0, 0.0).choices(&["Source", "White", "Green", "Amber"]),
        Parameter::new("Invert glyphs", 0.0, 1.0, 0.0).choices(crate::choices::SWITCH),
        Parameter::new("Background opacity", 0.0, 1.0, 1.0),
        Parameter::new("Mix", 0.0, 1.0, 1.0),
    ],
};
impl Node for Ascii {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &DESCRIPTOR
    }
    fn image(&self, values: &[f32], settings: &NodeSettings, output: usize) -> Option<ImageKernel> {
        let mut kernel = super::builtins::ImageNode {
            descriptor: &DESCRIPTOR,
            selector: 0.0,
        }
        .image(values, settings, output)?;
        kernel.shader = ShaderSource::Registered("vjay.ascii.v1");
        Some(kernel)
    }
}
pub(crate) fn register(registry: &mut NodeRegistry) {
    registry.register(Ascii).expect("valid ASCII node");
}
