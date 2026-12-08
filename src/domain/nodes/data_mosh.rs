use crate::{
    capabilities::Capabilities,
    execution::{HistoryImage, HistorySource, ImageKernel, ShaderSource, TemporalImage},
    node::{Node, NodeDescriptor, Parameter},
    port::Port,
    registry::NodeRegistry,
    settings::NodeSettings,
};
struct DataMosh;
static DESCRIPTOR: NodeDescriptor = NodeDescriptor {
    type_id: "DataMosh",
    name: "Data Mosh",
    category: "Effects",
    inputs: &[Port::texture("Image")],
    outputs: &[Port::texture("Image")],
    parameters: &[
        Parameter::new("Mix", 0.0, 1.0, 1.0),
        Parameter::new("Feedback", 0.0, 1.0, 0.97),
        Parameter::new("Block size", 4.0, 128.0, 16.0),
        Parameter::new("Motion", 0.0, 4.0, 1.0),
        Parameter::new("Threshold", 0.0, 1.0, 0.04),
        Parameter::new("Freeze", 0.0, 1.0, 0.0).choices(crate::choices::SWITCH),
        Parameter::new("Reset", 0.0, 1.0, 0.0).choices(crate::choices::SWITCH),
    ],
    capabilities: Capabilities {
        momentary_parameter: Some(6),
        ..Capabilities::NONE
    },
};
impl Node for DataMosh {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &DESCRIPTOR
    }
    fn image(&self, values: &[f32], settings: &NodeSettings, output: usize) -> Option<ImageKernel> {
        let mut kernel = super::builtins::ImageNode {
            descriptor: &DESCRIPTOR,
            selector: 0.0,
        }
        .image(values, settings, output)?;
        kernel.shader = ShaderSource::Registered("vjay.data-mosh.v1");
        kernel.parameters.resize(12, 0.0);
        kernel.parameter_slots.resize(12, None);
        kernel.temporal = Some(TemporalImage {
            images: vec![
                HistoryImage {
                    binding: 1,
                    source: HistorySource::Input(0),
                },
                HistoryImage {
                    binding: 2,
                    source: HistorySource::Output,
                },
            ],
            ready_parameter: 7,
            delta_parameter: Some(8),
        });
        Some(kernel)
    }
}
pub(crate) fn register(registry: &mut NodeRegistry) {
    registry.register(DataMosh).expect("valid data mosh node");
}
