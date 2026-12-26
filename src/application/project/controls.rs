use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControlBinding {
    #[serde(default, skip_serializing_if = "no_mappings")]
    pub midi: [Option<MidiMapping>; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seek: Option<crate::workspace::SeekOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_value: Option<f32>,
    pub id: u64,
    pub node: NodeId,
    pub parameter: usize,
    pub position: Point,
    pub size: Point,
    #[serde(default)]
    pub widget: WidgetKind,
    #[serde(default)]
    pub target: ControlTarget,
    #[serde(default)]
    pub label: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hide_label: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(default)]
    pub range: Option<[f32; 2]>,
    #[serde(
        default,
        skip_serializing_if = "crate::value_display::ControlDisplay::is_default"
    )]
    pub display: crate::value_display::ControlDisplay,
}
pub use vjay_domain::capabilities::WidgetKind;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlTarget {
    #[default]
    Parameter,
    Output,
    Property(String),
}
impl Default for ControlBinding {
    fn default() -> Self {
        Self {
            midi: Default::default(),
            vertical: None,
            seek: None,
            reset_value: None,
            id: 0,
            node: NodeId(0),
            parameter: 0,
            position: Point { x: 12.0, y: 12.0 },
            size: Point { x: 220.0, y: 110.0 },
            widget: WidgetKind::Slider,
            target: ControlTarget::Parameter,
            label: String::new(),
            hide_label: false,
            color: None,
            range: None,
            display: Default::default(),
        }
    }
}

impl ControlBinding {
    pub fn seek_options(&self) -> crate::workspace::SeekOptions {
        let mut options = self.seek.unwrap_or_default();
        if self.widget == WidgetKind::Waveform && self.seek.is_none() {
            options.mode = crate::workspace::SeekMode::Off;
        }
        options
    }
}

pub fn valid_control(
    control: &ControlBinding,
    node: &NodeRecord,
    factory: &dyn NodeFactory,
) -> bool {
    let Ok(definition) = factory.get(&node.type_id) else {
        return false;
    };
    let descriptor = definition.schema(&node.settings);
    let valid = match &control.target {
        ControlTarget::Property(key) => {
            control.widget == WidgetKind::Label
                && control.parameter == 0
                && control.range.is_none()
                && control.display.is_default()
                && node.settings.properties.contains_key(key)
                && descriptor.properties.iter().any(|p| {
                    p.key == *key
                        && !p.path_picker
                        && !p.font_picker
                        && p.source_picker.is_none()
                        && p.choices.is_empty()
                })
        }
        ControlTarget::Parameter => control.parameter < descriptor.parameters.len(),
        ControlTarget::Output => descriptor.outputs.get(control.parameter).is_some_and(|p| {
            p.signal == vjay_domain::port::SignalType::Scalar
                || (p.signal == vjay_domain::port::SignalType::Text
                    && control.widget == WidgetKind::Label)
        }),
    };
    let range_valid = control.range.is_none_or(|[a, b]| {
        a.is_finite()
            && b.is_finite()
            && a < b
            && a >= -1e6
            && b <= 1e6
            && (control.target == ControlTarget::Output
                || descriptor
                    .parameters
                    .get(control.parameter)
                    .is_some_and(|p| a >= p.min && b <= p.max))
    });
    valid
        && control.seek.is_none_or(|s| s.is_valid())
        && (!matches!(
            control.widget,
            WidgetKind::VideoPreview | WidgetKind::Waveform
        ) || (control.target == ControlTarget::Parameter
            && control.parameter == 0
            && descriptor.capabilities.widget == Some(control.widget)))
        && control.reset_value.is_none_or(f32::is_finite)
        && [control.display.output, control.display.total_output]
            .into_iter()
            .all(|index| {
                index.is_none_or(|i| {
                    descriptor
                        .outputs
                        .get(i)
                        .is_some_and(|p| p.signal == vjay_domain::port::SignalType::Scalar)
                })
            })
        && (control.widget != WidgetKind::Menu
            || (control.target == ControlTarget::Parameter
                && descriptor.parameters[control.parameter].has_choices()))
        && (control.widget != WidgetKind::Files
            || (control.target == ControlTarget::Parameter
                && descriptor.capabilities.asset_selection_parameter == Some(control.parameter)))
        && control.color.is_none_or(|rgb| rgb <= 0xffffff)
        && control.midi.iter().flatten().all(MidiMapping::valid)
        && range_valid
        && control.label.len() <= 256
        && control
            .range
            .is_none_or(|[a, b]| a.is_finite() && b.is_finite() && a < b && a >= -1e6 && b <= 1e6)
        && (control.widget != WidgetKind::XYPad
            || control.parameter + 1
                < if control.target == ControlTarget::Parameter {
                    descriptor.parameters.len()
                } else {
                    descriptor.outputs.len()
                })
}
