use crate::{
    capabilities::Capabilities,
    execution::TextKernel,
    node::{Node, NodeDescriptor},
    port::Port,
    registry::NodeRegistry,
    schema::{NodeSchema, PropertyInfo},
    settings::NodeSettings,
};
struct TextValue;
static D: NodeDescriptor = NodeDescriptor {
    type_id: "TextValue",
    name: "Text Value",
    category: "Controls",
    inputs: &[],
    outputs: &[Port::text("Text")],
    parameters: &[],
    capabilities: Capabilities::NONE,
};
impl Node for TextValue {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &D
    }
    fn default_settings(&self) -> NodeSettings {
        let mut s = NodeSettings::default();
        s.properties.insert("content.text".into(), "Text".into());
        s
    }
    fn schema(&self, _: &NodeSettings) -> NodeSchema {
        let mut s = NodeSchema::new(&D);
        s.properties.push(PropertyInfo {
            key: "content.text".into(),
            label: "Text".into(),
            multiline: true,
            path_picker: false,
            font_picker: false,
            source_picker: None,
            choices: &[],
        });
        s
    }
    fn text(&self, s: &NodeSettings) -> Option<TextKernel> {
        Some(TextKernel {
            state: vec![std::sync::Arc::from(
                s.properties.get("content.text").map_or("", String::as_str),
            )],
            evaluate: |_, state, out| out[0] = state[0].clone(),
        })
    }
}
pub(crate) fn register(r: &mut NodeRegistry) {
    r.register(Menu).expect("valid menu");
    r.register(TextValue).expect("valid text value node");
}

struct Menu;
static MENU: NodeDescriptor = NodeDescriptor {
    type_id: "Menu",
    name: "Menu",
    category: "Controls",
    inputs: &[],
    outputs: &[Port::scalar("Index"), Port::text("Text")],
    parameters: &[crate::node::Parameter::new("Index", 0., 127., 0.)],
    capabilities: Capabilities {
        widget: Some(crate::capabilities::WidgetKind::Menu),
        ..Capabilities::NONE
    },
};
impl Node for Menu {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &MENU
    }
    fn default_settings(&self) -> NodeSettings {
        let mut s = NodeSettings::default();
        s.properties
            .insert("menu.items".into(), "First\nSecond\nThird".into());
        s
    }
    fn validate_settings(&self, s: &NodeSettings) -> bool {
        s.properties.get("menu.items").is_some_and(|v| {
            (1..=128).contains(&v.lines().filter(|l| !l.trim().is_empty()).count())
        })
    }
    fn schema(&self, s: &NodeSettings) -> NodeSchema {
        let mut schema = NodeSchema::new(&MENU);
        schema.properties.push(PropertyInfo {
            key: "menu.items".into(),
            label: "Items (one per line)".into(),
            multiline: true,
            path_picker: false,
            font_picker: false,
            source_picker: None,
            choices: &[],
        });
        let p = &mut schema.parameters[0];
        p.items_property = Some("menu.items");
        if let Some(items) = s.properties.get("menu.items") {
            p.items = items
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(String::from)
                .collect();
            p.range.max = p.items.len().saturating_sub(1) as f32;
        }
        schema
    }
    fn text(&self, settings: &NodeSettings) -> Option<TextKernel> {
        let mut schema = self.schema(settings);
        Some(TextKernel {
            state: schema.parameters[0]
                .items
                .drain(..)
                .map(std::sync::Arc::from)
                .collect(),
            evaluate: |c, items, out| {
                if let Some(item) = items.get(c.parameters[0].round() as usize) {
                    out[0] = item.clone();
                }
            },
        })
    }
    fn scalar(&self) -> Option<crate::execution::ScalarKernel> {
        Some(crate::execution::ScalarKernel {
            state: vec![],
            tap: None,
            evaluate: |c, _, o| o[0] = c.parameters[0].round(),
        })
    }
}
