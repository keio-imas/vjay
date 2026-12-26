//! Optional built-in definitions. Consumers depend on NodeFactory, not these IDs.
use crate::{execution::*, node::*, registry::NodeRegistry, settings::NodeSettings};
pub mod ids;
mod images;
pub(crate) use crate::nodes::fragment::FragmentNode;
pub(crate) mod scalar;

pub fn registry() -> NodeRegistry {
    let mut registry = NodeRegistry::default();
    crate::nodes::monitors::register(&mut registry);
    crate::nodes::cast::register(&mut registry);
    crate::composition::register(&mut registry);
    crate::nodes::seek_control::register(&mut registry);
    crate::nodes::deck_rate::register(&mut registry);
    crate::nodes::media_device::register(&mut registry);
    images::register(&mut registry);
    crate::nodes::sources::register(&mut registry);
    crate::nodes::spatial::register(&mut registry);
    crate::nodes::effects::register(&mut registry);
    crate::nodes::ascii::register(&mut registry);
    crate::nodes::data_mosh::register(&mut registry);
    crate::nodes::extra_nodes::register(&mut registry);
    crate::nodes::control_nodes::register(&mut registry);
    crate::nodes::slider::register(&mut registry);
    crate::nodes::visual_nodes::register(&mut registry);
    crate::nodes::math_nodes::register(&mut registry);
    crate::nodes::annotations::register(&mut registry);
    crate::nodes::noise::register(&mut registry);
    crate::nodes::null::register(&mut registry);
    crate::nodes::spatial3d::register(&mut registry);
    crate::nodes::lip_sync::register(&mut registry);
    crate::nodes::text_value::register(&mut registry);
    crate::nodes::text_stream::register(&mut registry);
    crate::nodes::text_node::register(&mut registry);
    crate::nodes::web_video::register(&mut registry);
    crate::nodes::video_io_nodes::register(&mut registry);
    crate::nodes::file_nodes::register(&mut registry);
    crate::nodes::loadable_video::register(&mut registry);
    registry
}
pub(crate) struct ImageNode {
    pub(crate) descriptor: &'static NodeDescriptor,
    pub(crate) selector: f32,
}
impl Node for ImageNode {
    fn descriptor(&self) -> &'static NodeDescriptor {
        self.descriptor
    }
    fn image(&self, values: &[f32], _: &NodeSettings, output: usize) -> Option<ImageKernel> {
        let mut parameters = vec![0.0; values.len().max(4)];
        let mut parameter_slots = vec![None; parameters.len()];
        for (index, &value) in values.iter().enumerate() {
            parameters[index] = value;
            parameter_slots[index] = Some(index);
        }
        // This particular shared shader emits an RGBA component per output.
        if self.descriptor.type_id == ids::RGB_SPLIT {
            parameters[0] = output as f32;
        }
        Some(ImageKernel {
            temporal: None,
            external_passthrough: matches!(self.selector, 3.0 | 20.0),
            shader: ShaderSource::Registered("vjay.images.v1"),
            selector: self.selector,
            parameters,
            parameter_slots,
            prepared: None,
            stream: None,
            media: self.descriptor.capabilities.media,
        })
    }
}
pub(crate) struct RoutingNode(pub(crate) &'static NodeDescriptor);
impl Node for RoutingNode {
    fn descriptor(&self) -> &'static NodeDescriptor {
        self.0
    }
}
pub(crate) struct SignalNode {
    pub(crate) descriptor: &'static NodeDescriptor,
    pub(crate) evaluate: ScalarEvaluate,
    pub(crate) cells: usize,
    pub(crate) tap: Option<ScalarTap>,
}
impl Node for SignalNode {
    fn descriptor(&self) -> &'static NodeDescriptor {
        self.descriptor
    }
    fn scalar(&self) -> Option<ScalarKernel> {
        Some(ScalarKernel {
            evaluate: self.evaluate,
            state: vec![0.0; self.cells],
            tap: self.tap,
        })
    }
}

// Preserve the time-driven behavior of projects saved before phase controls.
pub(crate) struct PhasedImage {
    pub image: ImageNode,
    pub legacy_count: usize,
}
impl Node for PhasedImage {
    fn descriptor(&self) -> &'static NodeDescriptor {
        self.image.descriptor
    }
    fn migrate_parameters(&self, values: &mut Vec<f32>) {
        if values.len() == self.legacy_count {
            values.extend(
                self.descriptor().parameters[self.legacy_count..]
                    .iter()
                    .map(|p| p.default),
            );
        }
    }
    fn image(&self, v: &[f32], s: &NodeSettings, output: usize) -> Option<ImageKernel> {
        self.image.image(v, s, output)
    }
}
