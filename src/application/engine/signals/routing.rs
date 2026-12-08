use crate::{
    bindings::{OutputRef, PortBindings},
    ports::PortResult,
};
use vjay_domain::{graph::Graph, node::NodeFactory, port::SignalType};

/// Collapse scalar routes once, before parameter and consumer registrations.
/// Connected routes share their producer's cell; no copy kernel is scheduled.
pub(super) fn slots(
    graph: &Graph,
    factory: &dyn NodeFactory,
    bindings: &PortBindings,
) -> PortResult<(Vec<Option<usize>>, usize)> {
    let mut routes = vec![None; bindings.output_count()];
    let mut slots = vec![None; bindings.output_count()];
    let mut count = 0;
    for (index, record) in graph.nodes().iter().enumerate() {
        let node = factory.get(&record.type_id)?;
        let schema = graph.schema(record.id).map_err(|e| e.to_string())?;
        let declared = node.scalar_routes();
        for route in declared {
            if schema
                .inputs
                .get(route.input)
                .is_none_or(|p| p.signal != SignalType::Scalar)
                || schema
                    .outputs
                    .get(route.output)
                    .is_none_or(|p| p.signal != SignalType::Scalar || p.delayed)
            {
                return Err(
                    "Scalar routes require scalar inputs and immediate scalar outputs".into(),
                );
            }
            let output = bindings.output(OutputRef {
                node: index,
                port: route.output,
            });
            if routes[output].replace(route.input).is_some() {
                return Err("Scalar route output is declared more than once".into());
            }
        }
        for (port, descriptor) in schema.outputs.iter().enumerate() {
            if descriptor.signal != SignalType::Scalar {
                continue;
            }
            let output = bindings.output(OutputRef { node: index, port });
            if routes[output].is_none() {
                if !declared.is_empty() {
                    return Err("Routing-only nodes must route every scalar output".into());
                }
                slots[output] = Some(count);
                count += 1;
            }
        }
    }
    let mut zero = None;
    for index in graph.topological_order().map_err(|e| e.to_string())? {
        let schema = graph
            .schema(graph.nodes()[index].id)
            .map_err(|e| e.to_string())?;
        for port in 0..schema.outputs.len() {
            let output = bindings.output(OutputRef { node: index, port });
            let Some(input) = routes[output] else {
                continue;
            };
            let slot = if let Some(source) = bindings.source(index, input) {
                slots[bindings.output(source)].ok_or("Unresolved scalar route dependency")?
            } else {
                *zero.get_or_insert_with(|| {
                    let slot = count;
                    count += 1;
                    slot
                })
            };
            slots[output] = Some(slot);
        }
    }
    Ok((slots, count))
}
