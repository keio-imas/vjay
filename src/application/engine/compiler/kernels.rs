use super::*;
pub(super) fn validate(operation: &ImageKernel, parameters: usize) -> PortResult<()> {
    if let Some(temporal) = &operation.temporal {
        if temporal.delta_parameter == Some(temporal.ready_parameter) {
            return Err("History uniforms must use distinct reserved slots".into());
        }
        let mut bindings = [false; 8];
        for image in &temporal.images {
            if image.binding >= 8
                || std::mem::replace(&mut bindings[image.binding], true)
                || matches!(image.source, vjay_domain::execution::HistorySource::Input(port) if port >= 8)
            {
                return Err("Invalid image history binding".into());
            }
        }
        for index in std::iter::once(temporal.ready_parameter).chain(temporal.delta_parameter) {
            if index >= operation.parameters.len()
                || operation.parameter_slots.get(index) != Some(&None)
            {
                return Err("History uniforms must use reserved parameter slots".into());
            }
        }
    }
    if !operation.selector.is_finite()
        || operation.parameters.len() > 64
        || operation.parameters.len() != operation.parameter_slots.len()
        || operation.parameters.iter().any(|v| !v.is_finite())
        || operation
            .parameter_slots
            .iter()
            .flatten()
            .any(|&i| i >= parameters)
    {
        return Err("Invalid GPU uniform mapping".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vjay_domain::{
        builtins::registry,
        execution::{HistoryImage, HistorySource},
        node::NodeFactory,
    };

    #[test]
    fn malformed_history_contracts_are_rejected_without_indexing_out_of_bounds() {
        let nodes = registry();
        let node = nodes.get("DataMosh").unwrap();
        let values: Vec<_> = node
            .descriptor()
            .parameters
            .iter()
            .map(|p| p.default)
            .collect();
        let valid = node.image(&values, &node.default_settings(), 0).unwrap();
        assert!(validate(&valid, values.len()).is_ok());
        for invalid in 0..6 {
            let mut kernel = valid.clone();
            let history = kernel.temporal.as_mut().unwrap();
            match invalid {
                0 => history.images[0].binding = usize::MAX,
                1 => history.images.push(HistoryImage {
                    binding: 1,
                    source: HistorySource::Output,
                }),
                2 => history.images[0].source = HistorySource::Input(usize::MAX),
                3 => history.ready_parameter = usize::MAX,
                4 => history.delta_parameter = Some(history.ready_parameter),
                _ => kernel.parameter_slots.clear(),
            }
            assert!(validate(&kernel, values.len()).is_err());
        }
    }
}
