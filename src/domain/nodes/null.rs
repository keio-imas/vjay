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
    macro_rules! link {
        ($name:literal, $port:ident, $label:literal) => {{
            static SCHEMA: NodeDescriptor = NodeDescriptor {
                type_id: concat!("Null", $name),
                name: concat!("Null ", $name),
                category: "Signals",
                inputs: &[Port::$port($label).optional()],
                outputs: &[Port::$port($label)],
                parameters: &[],
                capabilities: Capabilities::NONE,
            };
            registry.register(Link(&SCHEMA)).expect("valid typed link");
        }};
    }
    link!("Image", texture, "Image");
    link!("Audio", audio, "Audio");
    link!("Text", text, "Text");
    link!("File", file, "File");
    registry.register(Null).expect("valid null node");
}

// Transparent links are resolved once when the graph is expanded.
struct Link(&'static NodeDescriptor);
impl Node for Link {
    fn descriptor(&self) -> &'static NodeDescriptor {
        self.0
    }
    fn transparent_link(&self) -> bool {
        true
    }
}
