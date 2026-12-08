use crate::{
    capabilities::{Capabilities, WidgetKind},
    execution::ScalarRoute,
    node::{Node, NodeDescriptor},
    port::Port,
    registry::NodeRegistry,
};

struct Null;
static DESCRIPTOR: NodeDescriptor = NodeDescriptor {
    type_id: "Null",
    name: "Null",
    category: "Signals",
    inputs: &[Port::scalar("Value").optional()],
    outputs: &[Port::scalar("Value")],
    parameters: &[],
    capabilities: Capabilities {
        widget: Some(WidgetKind::Meter),
        ..Capabilities::NONE
    },
};
impl Node for Null {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &DESCRIPTOR
    }
    fn scalar_routes(&self) -> &'static [ScalarRoute] {
        &[ScalarRoute {
            input: 0,
            output: 0,
        }]
    }
}
pub(crate) fn register(registry: &mut NodeRegistry) {
    registry.register(Null).expect("valid null node");
}
