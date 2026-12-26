use super::PreviewHost;
use crate::{
    bindings::{OutputRef, PortBindings},
    ports::PortResult,
};
use vjay_domain::{
    graph::{Graph, NodeId},
    port::SignalType,
};

/// A video input can render its placeholder while a deck has no file. The
/// panel must still monitor the selector's other inputs in that case.
#[derive(Clone, Copy, Default)]
struct Ready {
    project: bool,
    panel: bool,
}

/// Incomplete preview branches must never invalidate a working Program.
pub(super) fn roots(
    graph: &Graph,
    order: &[usize],
    bindings: &PortBindings,
) -> PortResult<Vec<(OutputRef, NodeId, PreviewHost)>> {
    let mut ready = vec![Ready::default(); graph.nodes().len()];
    let mut result = Vec::new();
    for &index in order {
        let node = &graph.nodes()[index];
        let schema = graph.schema(node.id).map_err(|e| e.to_string())?;
        let caps = schema.capabilities;
        let loaded = node.asset.is_some() || !caps.still_image;
        let mut state = Ready {
            panel: loaded,
            project: loaded && (caps.media.is_none() || node.asset.is_some()),
        };
        for (p, port) in schema.inputs.iter().enumerate() {
            if port.signal != SignalType::Texture {
                continue;
            }
            if let Some(source) = bindings.source(index, p) {
                state.project &= ready[source.node].project;
                state.panel &= ready[source.node].panel;
            } else if !port.optional {
                state = Ready::default();
                break;
            }
        }
        ready[index] = state;
        if state.panel
            && let Some(input) = caps.panel_preview
            && let Some(source) = bindings.source(index, input)
        {
            result.push((source, node.id, PreviewHost::Controls));
        }
        if state.project
            && node.settings.preview
            && let Some(port) = schema
                .outputs
                .iter()
                .position(|p| p.signal == SignalType::Texture)
        {
            result.push((
                OutputRef { node: index, port },
                node.id,
                PreviewHost::Project,
            ));
        }
    }
    Ok(result)
}
