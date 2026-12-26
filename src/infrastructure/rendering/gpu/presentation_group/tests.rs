use super::*;
use std::{
    cell::Cell,
    time::{Duration, Instant},
};
use vjay_domain::graph::NodeId;

struct Counter {
    instance: wgpu::Instance,
    encoded: Rc<Cell<usize>>,
}
impl GpuPresentation for Counter {
    fn instance(&self) -> &wgpu::Instance {
        &self.instance
    }
    fn request_adapter(&self) -> PortResult<wgpu::Adapter> {
        Err("unused".into())
    }
    fn initialize(&mut self, _: &wgpu::Device, _: &wgpu::Adapter) -> PortResult<()> {
        Ok(())
    }
    fn prepare(&mut self, _: &wgpu::Device, _: &wgpu::TextureView) -> PortResult<()> {
        Ok(())
    }
    fn set_bounds(&mut self, _: PreviewBounds) {}
    fn encode(&mut self, _: &wgpu::Device, _: &mut wgpu::CommandEncoder) -> PortResult<()> {
        self.encoded.set(self.encoded.get() + 1);
        Ok(())
    }
    fn present(&mut self, _: &wgpu::Queue) {}
}
struct Factory(wgpu::Instance, Rc<Cell<usize>>);
impl super::super::presentation::NodePreviewFactory for Factory {
    fn create(&self) -> PortResult<Box<dyn GpuPresentation>> {
        Ok(Box::new(Counter {
            instance: self.0.clone(),
            encoded: self.1.clone(),
        }))
    }
}

#[test]
#[ignore = "requires a native GPU; verifies independent presentation policies"]
fn live_preview_limits_do_not_throttle_outputs_or_other_preview_roles() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let program = Rc::new(Cell::new(0));
    let nodes = Rc::new(Cell::new(0));
    let outputs = Rc::new(Cell::new(0));
    let mut group = PresentationGroup::new(Box::new(Counter {
        instance: instance.clone(),
        encoded: program.clone(),
    }));
    group.set_node_factory(Box::new(Factory(instance.clone(), nodes.clone())));
    group.initialize(&device, &adapter).unwrap();
    let view = device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default());
    let previews = [
        (NodeId(1), view.clone(), PreviewHost::Project),
        (NodeId(2), view.clone(), PreviewHost::Controls),
    ];
    group.prepare_nodes(&device, &previews).unwrap();
    group
        .set_preview_host(
            PreviewHost::Project,
            Some(Box::new(Factory(instance.clone(), Rc::new(Cell::new(0))))),
        )
        .unwrap();
    assert_eq!(group.nodes.len(), 2);
    group.set_preview_host(PreviewHost::Project, None).unwrap();
    assert_eq!(group.nodes.len(), 2);
    group
        .prepare_outputs(&device, &[(NodeId(3), view.clone())])
        .unwrap();
    let output: Rc<RefCell<dyn GpuPresentation>> = Rc::new(RefCell::new(Counter {
        instance,
        encoded: outputs.clone(),
    }));
    group.register(NodeId(3), &output).unwrap();
    let bounds = PreviewBounds {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
        window_height: 1.0,
        scale: 1.0,
    };
    group.set_node_bounds(NodeId(1), Some(bounds));
    group.set_node_bounds(NodeId(2), Some(bounds));
    group.set_preview_frame_rates(PreviewFrameRates {
        program: Some(15),
        nodes: Some(15),
    });
    // Hold deadlines in the future so assertions never depend on test-machine speed.
    let future = Instant::now() + Duration::from_secs(3600);
    group.program_pacing.updated(future);
    for node in &mut group.nodes {
        node.pacing.updated(future);
    }
    let draw = |group: &mut PresentationGroup| {
        let mut encoder = device.create_command_encoder(&Default::default());
        group.encode_node(0, &device, &mut encoder).unwrap();
        group.encode_node(1, &device, &mut encoder).unwrap();
        group.encode(&device, &mut encoder).unwrap();
        queue.submit([encoder.finish()]);
    };
    draw(&mut group);
    assert_eq!((program.get(), nodes.get(), outputs.get()), (0, 0, 1));
    group.set_preview_frame_rates(PreviewFrameRates {
        program: None,
        nodes: Some(15),
    });
    draw(&mut group);
    assert_eq!((program.get(), nodes.get(), outputs.get()), (1, 0, 2));
    group.set_preview_frame_rates(PreviewFrameRates {
        program: Some(15),
        nodes: None,
    });
    group.program_pacing.updated(future);
    draw(&mut group);
    assert_eq!((program.get(), nodes.get(), outputs.get()), (1, 2, 3));
    group.set_preview_frame_rates(PreviewFrameRates {
        program: None,
        nodes: None,
    });
    draw(&mut group);
    draw(&mut group);
    assert_eq!((program.get(), nodes.get(), outputs.get()), (3, 6, 5));
    group.set_nodes_hidden(PreviewHost::Project, true);
    draw(&mut group);
    assert_eq!((program.get(), nodes.get(), outputs.get()), (4, 7, 6));
    group.set_preview_frame_rates(PreviewFrameRates {
        program: None,
        nodes: Some(30),
    });
    group
        .prepare_nodes(&device, &[(NodeId(4), view, PreviewHost::Project)])
        .unwrap();
    let now = Instant::now();
    group.nodes[0].pacing.updated(now);
    assert!(
        !group.nodes[0].pacing.due(now + Duration::from_millis(1)),
        "new node previews must inherit the current limit"
    );
}
