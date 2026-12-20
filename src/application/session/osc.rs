use super::*;
use crate::control_io::ControlEvent;

impl Session {
    pub fn osc_channels(&self) -> impl Iterator<Item = (&str, u8, f32)> {
        self.signals.osc_channels()
    }
    pub fn osc_learning(&self) -> Option<NodeId> {
        self.osc_learning
    }
    pub fn learn_osc(&mut self, node: NodeId) -> PortResult<()> {
        if self.osc_learning == Some(node) {
            self.osc_learning = None;
            return Ok(());
        }
        if self.input_settings.osc_port.is_none() {
            let mut settings = self.input_settings.clone();
            settings.osc_port = Some(9000);
            self.configure_inputs(settings)?;
        }
        self.osc_learning = Some(node);
        Ok(())
    }
    pub fn select_osc(&mut self, node: NodeId, address: String, argument: u8) -> PortResult<()> {
        let record = self.project.graph.node(node).map_err(|e| e.to_string())?;
        if !self
            .schema(node)
            .capabilities
            .settings
            .contains(&vjay_domain::capabilities::SettingEditor::Osc)
            || !address.starts_with('/')
            || argument >= 32
        {
            return Err("Choose an OSC input, address and argument 0–31".into());
        }
        let mut settings = record.settings.clone();
        settings.osc_address = address;
        settings.osc_argument = argument;
        self.set_settings(node, settings)?;
        self.osc_learning = None;
        Ok(())
    }
    pub(super) fn process_osc_learn(&mut self) {
        if let Some(node) = self.osc_learning
            && let Some((address, index, _)) =
                self.signals.events.iter().find_map(ControlEvent::osc)
        {
            if let Err(e) = self.select_osc(node, address.to_owned(), index) {
                self.input_status = e;
            }
            self.osc_learning = None;
        }
    }
}
