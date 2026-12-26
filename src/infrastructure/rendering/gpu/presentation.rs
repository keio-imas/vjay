use vjay_application::compiler::PreviewHost;
use vjay_application::ports::PortResult;

#[derive(Clone, Copy, PartialEq)]
pub struct PreviewBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub window_height: f32,
    pub scale: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewRegion {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
/// Native viewport boundary. No CPU pixel transfer is part of presentation.
pub trait NodePreviewFactory {
    fn create(&self) -> PortResult<Box<dyn GpuPresentation>>;
}

pub trait GpuPresentation {
    /// Release acquired images when encoding fails before presentation.
    fn abort_frame(&mut self) {}
    fn set_vsync(&mut self, _enabled: bool) {}
    fn set_preview_frame_rates(
        &mut self,
        _rates: vjay_application::preferences::PreviewFrameRates,
    ) {
    }
    fn set_preview_regions(&mut self, _regions: &[PreviewRegion]) {}
    fn set_node_regions(
        &mut self,
        node: vjay_domain::graph::NodeId,
        bounds: PreviewBounds,
        regions: &[PreviewRegion],
    ) {
        self.set_node_bounds(node, (!regions.is_empty()).then_some(bounds));
    }
    fn begin_nodes_frame(&mut self, _host: PreviewHost) {}
    fn finish_nodes_frame(&mut self, _host: PreviewHost) {}
    fn prepare_outputs(
        &mut self,
        _device: &wgpu::Device,
        _outputs: &[(vjay_domain::graph::NodeId, wgpu::TextureView)],
    ) -> PortResult<()> {
        Ok(())
    }
    fn prepare_nodes(
        &mut self,
        _device: &wgpu::Device,
        _nodes: &[(vjay_domain::graph::NodeId, wgpu::TextureView, PreviewHost)],
    ) -> PortResult<()> {
        Ok(())
    }
    fn set_node_bounds(
        &mut self,
        _node: vjay_domain::graph::NodeId,
        _bounds: Option<PreviewBounds>,
    ) {
    }
    fn set_nodes_hidden(&mut self, _host: PreviewHost, _hidden: bool) {}
    fn encode_node(
        &mut self,
        _index: usize,
        _device: &wgpu::Device,
        _encoder: &mut wgpu::CommandEncoder,
    ) -> PortResult<()> {
        Ok(())
    }
    fn set_hidden(&mut self, _hidden: bool) {}
    fn instance(&self) -> &wgpu::Instance;
    /// Select a compatible adapter while the native surface is alive.
    /// Native windows may release their surfaces synchronously during destruction.
    fn request_adapter(&self) -> PortResult<wgpu::Adapter>;
    fn initialize(&mut self, device: &wgpu::Device, adapter: &wgpu::Adapter) -> PortResult<()>;
    fn prepare(&mut self, device: &wgpu::Device, image: &wgpu::TextureView) -> PortResult<()>;
    fn set_bounds(&mut self, bounds: PreviewBounds);
    fn encode(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
    ) -> PortResult<()>;
    fn present(&mut self, queue: &wgpu::Queue);
}
