use std::{cell::RefCell, rc::Rc, sync::Arc};
use vjay_application::{compiler::compile_with_previews, media::FrameDelivery, ports::*};
use vjay_domain::{builtins::registry, graph::Connection};
use vjay_infrastructure::{
    gpu::{
        WgpuRuntimeFactory,
        presentation::{GpuPresentation, PreviewBounds},
    },
    media::FfmpegDecoderFactory,
};

#[derive(Default)]
struct State {
    fail: bool,
    acquired: bool,
    aborted: usize,
    presented: usize,
}
struct Presentation {
    instance: wgpu::Instance,
    state: Rc<RefCell<State>>,
}
impl GpuPresentation for Presentation {
    fn instance(&self) -> &wgpu::Instance {
        &self.instance
    }
    fn request_adapter(&self) -> PortResult<wgpu::Adapter> {
        pollster::block_on(
            self.instance
                .request_adapter(&wgpu::RequestAdapterOptions::default()),
        )
        .map_err(|e| e.to_string())
    }
    fn initialize(&mut self, _: &wgpu::Device, _: &wgpu::Adapter) -> PortResult<()> {
        Ok(())
    }
    fn prepare(&mut self, _: &wgpu::Device, _: &wgpu::TextureView) -> PortResult<()> {
        Ok(())
    }
    fn set_bounds(&mut self, _: PreviewBounds) {}
    fn encode(&mut self, _: &wgpu::Device, _: &mut wgpu::CommandEncoder) -> PortResult<()> {
        let mut state = self.state.borrow_mut();
        assert!(
            !state.acquired,
            "an abandoned surface leaked into the following frame"
        );
        state.acquired = true;
        if state.fail {
            state.fail = false;
            return Err("Injected presentation failure".into());
        }
        Ok(())
    }
    fn present(&mut self, _: &wgpu::Queue) {
        let mut state = self.state.borrow_mut();
        assert!(state.acquired);
        state.acquired = false;
        state.presented += 1;
    }
    fn abort_frame(&mut self) {
        let mut state = self.state.borrow_mut();
        state.acquired = false;
        state.aborted += 1;
    }
}

#[test]
#[ignore = "requires a native GPU; injects a failure after drawable acquisition"]
fn an_aborted_frame_releases_presentations_and_next_frame_recovers() {
    let state = Rc::new(RefCell::new(State::default()));
    let presentation = Rc::new(RefCell::new(Presentation {
        instance: wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle()),
        state: state.clone(),
    }));
    let runtime = WgpuRuntimeFactory::for_desktop(
        presentation,
        Arc::new(FfmpegDecoderFactory::new("ffmpeg".into(), "ffprobe".into())),
        vjay_infrastructure::gpu::programs::builtin_programs(),
    )
    .unwrap();
    let mut renderer = runtime.create_renderer().unwrap();
    let nodes = registry();
    let mut graph = vjay_domain::graph::Graph::default();
    let image = graph.add("Solid", &nodes).unwrap();
    let out = graph.add("Output", &nodes).unwrap();
    graph
        .connect(Connection {
            from: image,
            to: out,
            input: 0,
            output: 0,
        })
        .unwrap();
    let plan = compile_with_previews(&graph, Some(out), &nodes).unwrap();
    let extent = Extent::new(65, 37).unwrap();
    renderer.prepare(&plan, extent).unwrap();
    let frame = FrameContext {
        seconds: 0.0,
        timeline_seconds: 0.0,
        extent,
        delivery: FrameDelivery::Exact,
    };
    renderer.render(&plan, frame).unwrap();
    state.borrow_mut().fail = true;
    assert_eq!(
        renderer.render(&plan, frame).unwrap_err(),
        "Injected presentation failure"
    );
    assert!(!state.borrow().acquired);
    assert_eq!(state.borrow().aborted, 1);
    renderer.render(&plan, frame).unwrap();
    assert_eq!(state.borrow().presented, 2);
    assert_eq!(renderer.render_metrics().submitted_frames, 2);
}
