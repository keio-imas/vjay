use crate::{
    capabilities::Capabilities,
    execution::{TextKernel, empty_text},
    node::{Node, NodeDescriptor, Parameter},
    port::Port,
    registry::NodeRegistry,
    schema::{NodeSchema, PropertyInfo},
    settings::NodeSettings,
};
use std::sync::Arc;

struct TextStream;
static DESCRIPTOR: NodeDescriptor = NodeDescriptor {
    type_id: "TextStream",
    name: "Text Stream",
    category: "Controls",
    inputs: &[],
    outputs: &[Port::text("Text")],
    parameters: &[
        Parameter::new("Index", 0.0, 65535.0, 0.0),
        Parameter::new("Out of range", 0.0, 2.0, 0.0).choices(&["Empty", "Clamp", "Wrap"]),
    ],
    capabilities: Capabilities::NONE,
};
impl Node for TextStream {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &DESCRIPTOR
    }
    fn default_settings(&self) -> NodeSettings {
        let mut settings = NodeSettings::default();
        settings
            .properties
            .insert("content.text".into(), "First line\nSecond line".into());
        settings
    }
    fn schema(&self, _: &NodeSettings) -> NodeSchema {
        let mut schema = NodeSchema::new(&DESCRIPTOR);
        schema.properties.push(PropertyInfo {
            key: "content.text".into(),
            label: "Lines (index starts at 0)".into(),
            multiline: true,
            path_picker: false,
            font_picker: false,
            source_picker: None,
            choices: &[],
        });
        schema
    }
    fn text(&self, settings: &NodeSettings) -> Option<TextKernel> {
        // Split on edits only. Blank lines, trailing blank lines and Unicode are
        // preserved; steady selection is one indexed access and an Arc clone.
        let state = settings
            .properties
            .get("content.text")
            .map_or("", String::as_str)
            .split('\n')
            .map(|line| Arc::from(line.strip_suffix('\r').unwrap_or(line)))
            .collect();
        Some(TextKernel {
            state,
            evaluate: |context, lines, output| {
                let index = context.parameters[0].floor() as usize;
                let index = match context.parameters[1].round() as u32 {
                    1 => index.min(lines.len() - 1),
                    2 => index % lines.len(),
                    _ => index,
                };
                output[0] = lines.get(index).cloned().unwrap_or_else(empty_text);
            },
        })
    }
}
pub(crate) fn register(registry: &mut NodeRegistry) {
    registry
        .register(TextStream)
        .expect("valid text stream node");
}
