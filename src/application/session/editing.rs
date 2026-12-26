use super::*;
use vjay_domain::graph::{Graph, GraphError};

impl Session {
    pub fn add_node(
        &mut self,
        type_id: impl Into<vjay_domain::node::NodeTypeId>,
        position: Point,
    ) -> PortResult<NodeId> {
        let type_id = type_id.into();
        let capabilities = self.nodes.get(&type_id)?.descriptor().capabilities;
        self.project.graph.reserve_ids_until(self.next_node_id);
        let composite = self.nodes.get(&type_id)?.composite();
        let boundary = self
            .nodes
            .get(&type_id)?
            .boundary(&self.nodes.get(&type_id)?.default_settings())
            .is_some();
        let id = self
            .project
            .graph
            .add(type_id, self.nodes.as_ref())
            .map_err(|e| e.to_string())?;
        self.next_node_id = id.0.checked_add(1).ok_or("Node IDs exhausted")?;
        if composite {
            self.project.subpatches.push(Subpatch {
                node: id,
                source: None,
                project: Box::new(Project::blank()),
            });
        }
        if boundary {
            let mut settings = self
                .project
                .graph
                .node(id)
                .map_err(|e| e.to_string())?
                .settings
                .clone();
            settings
                .properties
                .insert("port.key".into(), format!("port-{}", id.0));
            self.project
                .graph
                .set_settings(id, settings, self.nodes.as_ref())
                .map_err(|e| e.to_string())?;
        }
        self.project
            .positions
            .push(NodePosition { node: id, position });
        if capabilities.program_output.is_some() && self.project.output.is_none() {
            self.project.output = Some(id);
        }
        if capabilities
            .settings
            .contains(&vjay_domain::capabilities::SettingEditor::Midi)
        {
            self.ensure_midi();
        }
        self.invalidate(true);
        Ok(id)
    }
    pub fn remove_node(&mut self, id: NodeId) -> PortResult<()> {
        self.remove_nodes(&[id])
    }
    pub fn remove_nodes(&mut self, ids: &[NodeId]) -> PortResult<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let ids: std::collections::HashSet<_> = ids.iter().copied().collect();
        self.project
            .graph
            .remove_many(&ids)
            .map_err(|e| e.to_string())?;
        if self.osc_learning.is_some_and(|id| ids.contains(&id)) {
            self.osc_learning = None;
        }
        if self.midi.learning.is_some_and(|id| ids.contains(&id)) {
            self.midi.learning = None;
        }
        if self.project.output.is_some_and(|id| ids.contains(&id)) {
            self.project.output = None;
        }
        self.project.positions.retain(|p| !ids.contains(&p.node));
        self.project.subpatches.retain(|p| !ids.contains(&p.node));
        self.project.controls.retain(|p| {
            if ids.contains(&p.node) {
                self.panel_midi.forget(p.id);
                false
            } else {
                true
            }
        });
        self.sync_taps.retain(|node, _| !ids.contains(node));
        let assets: std::collections::HashSet<_> = self
            .project
            .graph
            .nodes()
            .iter()
            .filter_map(|n| n.asset)
            .collect();
        self.project
            .assets
            .retain(|asset| assets.contains(&asset.id));
        self.invalidate(true);
        Ok(())
    }
    pub fn move_nodes(&mut self, origins: &std::collections::HashMap<NodeId, Point>, delta: Point) {
        if !delta.x.is_finite() || !delta.y.is_finite() {
            return;
        }
        for item in &mut self.project.positions {
            if let Some(origin) = origins.get(&item.node) {
                item.position = Point {
                    x: (origin.x + delta.x).clamp(-1e6, 1e6),
                    y: (origin.y + delta.y).clamp(-1e6, 1e6),
                };
            }
        }
    }
    pub fn connect(&mut self, connection: Connection) -> PortResult<()> {
        self.edit_connections(|graph| graph.connect(connection))
    }
    fn edit_connections(
        &mut self,
        edit: impl FnOnce(&mut Graph) -> Result<(), GraphError>,
    ) -> PortResult<()> {
        if self.ancestors.is_empty() && self.project.subpatches.is_empty() {
            edit(&mut self.project.graph).map_err(|e| e.to_string())?;
        } else {
            let mut candidate = self.project.graph.clone();
            edit(&mut candidate).map_err(|e| e.to_string())?;
            let previous = std::mem::replace(&mut self.project.graph, candidate);
            if let Err(e) = self
                .root_snapshot()
                .and_then(|root| crate::composition::expand(&root, self.nodes.as_ref()))
            {
                self.project.graph = previous;
                return Err(e);
            }
        }
        self.invalidate(true);
        Ok(())
    }
    pub fn disconnect(&mut self, node: NodeId, input: usize) {
        self.project.graph.disconnect(node, input);
        self.invalidate(true);
    }
    pub fn reconnect(&mut self, previous: Connection, next: Connection) -> PortResult<()> {
        self.edit_connections(|graph| graph.reconnect(previous, next))
    }
    pub fn set_workspace(&mut self, layout: crate::workspace::WorkspaceLayout) -> PortResult<()> {
        if !layout.is_valid() {
            return Err("Invalid workspace layout".into());
        }
        self.project.workspace = layout;
        self.mark_modified();
        Ok(())
    }
    pub fn set_extent(&mut self, extent: Extent) -> PortResult<()> {
        Extent::new(extent.width, extent.height)?;
        if self.extent != extent {
            self.extent = extent;
            self.invalidate(true);
        }
        Ok(())
    }
    pub fn move_node(&mut self, node: NodeId, position: Point) {
        self.mark_modified();
        if let Some(p) = self.project.positions.iter_mut().find(|p| p.node == node) {
            p.position = position;
        }
    }
    pub fn pin_control(&mut self, node: NodeId, parameter: usize) -> PortResult<()> {
        let record = self.project.graph.node(node).map_err(|e| e.to_string())?;
        if parameter >= self.schema(node).parameters.len() {
            return Err("Invalid control parameter".into());
        }
        let widget = if self.schema(node).capabilities.momentary_parameter == Some(parameter) {
            WidgetKind::Button
        } else if self.schema(node).parameters[parameter].has_choices() {
            WidgetKind::Menu
        } else if parameter == 0 {
            self.descriptor(&record.type_id)
                .capabilities
                .widget
                .unwrap_or_default()
        } else {
            WidgetKind::Slider
        };
        if widget == WidgetKind::VideoPreview
            && self
                .project
                .controls
                .iter()
                .any(|c| c.node == node && c.widget == widget)
        {
            return Err("Already pinned. Add a second Video Preview to mirror this input.".into());
        }
        self.pin_binding(ControlBinding {
            node,
            parameter,
            widget,
            size: match widget {
                WidgetKind::Waveform => Point { x: 480., y: 136. },
                WidgetKind::VideoPreview => Point { x: 320., y: 206. },
                _ => Point { x: 240., y: 100. },
            },
            display: if widget == WidgetKind::Waveform {
                crate::value_display::ControlDisplay {
                    format: crate::value_display::ValueFormat::Timecode,
                    output: Some(3),
                    total_output: Some(4),
                }
            } else {
                Default::default()
            },
            ..Default::default()
        })
    }

    pub fn pin_property(&mut self, node: NodeId, key: &str) -> PortResult<()> {
        let schema = self.project.graph.schema(node).map_err(|e| e.to_string())?;
        let info = schema
            .properties
            .iter()
            .find(|p| p.key == key)
            .ok_or("Unknown property")?;
        self.pin_binding(ControlBinding {
            node,
            widget: WidgetKind::Label,
            target: ControlTarget::Property(key.to_owned()),
            label: info.label.clone(),
            size: Point { x: 300.0, y: 76.0 },
            ..Default::default()
        })
    }

    fn pin_binding(&mut self, mut binding: ControlBinding) -> PortResult<()> {
        let record = self
            .project
            .graph
            .node(binding.node)
            .map_err(|e| e.to_string())?;
        if !crate::project::valid_control(&binding, record, self.nodes.as_ref()) {
            return Err("Invalid control target".into());
        }
        if self.project.controls.len() >= vjay_domain::graph::MAX_NODES * 3 {
            return Err("Control limit exceeded".into());
        }
        let id = match self.project.controls.iter().map(|c| c.id).max() {
            Some(id) => id
                .checked_add(1)
                .filter(|id| *id != u64::MAX)
                .ok_or("Control IDs exhausted")?,
            None => 0,
        };
        binding.id = id;
        binding.position = Point {
            x: 12.0,
            y: 12.0 + (id % 6) as f32 * 108.0,
        };
        self.mark_modified();
        self.project.controls.push(binding);
        Ok(())
    }
    pub fn update_control_layout(&mut self, id: u64, position: Point, size: Point) {
        self.mark_modified();
        if let Some(control) = self.project.controls.iter_mut().find(|c| c.id == id) {
            control.position = position;
            control.size = size;
        }
    }
    pub fn remove_control(&mut self, id: u64) {
        self.mark_modified();
        self.panel_midi.forget(id);
        self.project.controls.retain(|c| c.id != id);
    }
}
