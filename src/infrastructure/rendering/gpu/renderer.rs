mod drawing;
mod preparation;
use super::presentation::GpuPresentation;
use super::resources::{Resources, create_layout};
use super::video::VideoInputs;
use std::{cell::RefCell, collections::HashMap, path::PathBuf, rc::Rc, sync::Arc};
use vjay_application::media::{MediaAsset, VideoDecoderFactory};
use vjay_application::{compiler::RenderPlan, ports::*};
use vjay_domain::node::AssetId;

pub(super) struct WgpuRenderer {
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    streams: super::streams::Streams,
    output_slots: Vec<(vjay_domain::graph::NodeId, usize)>,
    pub(super) resources: Option<Resources>,
    presentation: Option<Rc<RefCell<dyn GpuPresentation>>>,
    description: String,
    media_factory: Arc<dyn VideoDecoderFactory>,
    assets: HashMap<AssetId, PathBuf>,
    video: Option<VideoInputs>,
    native_video: Option<Box<dyn super::GpuVideoRuntime>>,
    images: super::images::ImageInputs,
    submitted_frames: u64,
    custom: super::programs::ShaderCache,
    pipelines: Vec<wgpu::RenderPipeline>,
    programs: Arc<super::programs::ShaderPrograms>,
}

impl WgpuRenderer {
    pub(super) fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        presentation: Option<Rc<RefCell<dyn GpuPresentation>>>,
        description: String,
        media_factory: Arc<dyn VideoDecoderFactory>,
        programs: Arc<super::programs::ShaderPrograms>,
        image_loaders: super::RendererAdapters,
    ) -> PortResult<Self> {
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let layout = create_layout(&device);
        if let Some(error) = pollster::block_on(validation.pop()) {
            return Err(error.to_string());
        }
        let native_video = image_loaders
            .native_video
            .as_ref()
            .map(|f| f.create(&device, &queue))
            .transpose()?;
        Ok(Self {
            native_video,
            streams: super::streams::Streams::new(image_loaders.video_io.clone()),
            output_slots: Vec::new(),
            device,
            queue,
            programs,
            layout,
            resources: None,
            presentation,
            description,
            media_factory,
            assets: HashMap::new(),
            video: None,
            images: super::images::ImageInputs::new(
                image_loaders.files.clone(),
                image_loaders.generated.clone(),
            ),
            submitted_frames: 0,
            custom: Default::default(),
            pipelines: Vec::new(),
        })
    }
}

impl RenderBackend for WgpuRenderer {
    fn render_metrics(&self) -> vjay_application::ports::telemetry::RenderMetrics {
        let Some(r) = &self.resources else {
            return Default::default();
        };
        let forwarded = r.forwarded.iter().filter(|&&v| v).count();
        vjay_application::ports::telemetry::RenderMetrics {
            submitted_frames: self.submitted_frames,
            image_passes: r.forwarded.len() - forwarded,
            forwarded_sources: forwarded,
            pooled_texture_bytes: (r.textures.len() - forwarded) as u64
                * r.extent.width as u64
                * r.extent.height as u64
                * 4,
        }
    }

    fn wait_idle(&self) -> PortResult<()> {
        let submission = self.queue.submit([]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(submission),
                timeout: Some(std::time::Duration::from_secs(30)),
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    fn media_metrics(&self) -> vjay_application::media::MediaMetrics {
        self.video
            .as_ref()
            .map_or_else(Default::default, |v| v.metrics())
    }
    fn set_vsync(&mut self, enabled: bool) -> PortResult<()> {
        if let Some(p) = &self.presentation {
            p.borrow_mut().set_vsync(enabled);
        }
        Ok(())
    }
    fn set_preview_frame_rates(
        &mut self,
        rates: vjay_application::preferences::PreviewFrameRates,
    ) -> PortResult<()> {
        if let Some(p) = &self.presentation {
            p.borrow_mut().set_preview_frame_rates(rates);
        }
        Ok(())
    }
    fn video_source_info(&self, provider: &str) -> Vec<vjay_application::preferences::VideoSource> {
        self.streams
            .factory
            .factory(provider)
            .map(|f| f.source_info())
            .unwrap_or_default()
    }
    fn video_sources(&self, provider: &str) -> Vec<String> {
        self.streams
            .factory
            .factory(provider)
            .map(|f| f.sources())
            .unwrap_or_default()
    }
    fn capture_output(&mut self, node: vjay_domain::graph::NodeId) -> PortResult<CapturedFrame> {
        let slot = self
            .output_slots
            .iter()
            .find(|(id, _)| *id == node)
            .map(|(_, slot)| *slot)
            .ok_or("Output is not connected")?;
        self.readback_slot(slot)
    }
    fn node_error(&self, node: vjay_domain::graph::NodeId) -> Option<&str> {
        self.streams
            .errors
            .get(&node)
            .or_else(|| self.images.errors.get(&node))
            .or_else(|| self.video.as_ref().and_then(|v| v.errors.get(&node)))
            .map(String::as_str)
    }
    fn media_duration(&self, node: vjay_domain::graph::NodeId) -> Option<f64> {
        self.video.as_ref().and_then(|v| v.duration(node))
    }
    fn media_ready(&self, node: vjay_domain::graph::NodeId) -> bool {
        self.images.ready(node) && self.video.as_ref().is_none_or(|v| v.ready(node))
    }
    fn media_status(&self) -> Option<&str> {
        self.video.as_ref().and_then(|v| v.status())
    }
    fn validate_shader(&self, source: &str) -> PortResult<()> {
        super::glsl::pipeline(&self.device, &self.layout, source).map(|_| ())
    }
    fn set_assets(&mut self, assets: &[MediaAsset]) {
        self.assets = assets
            .iter()
            .map(|asset| (asset.id, asset.path.clone()))
            .collect();
    }
    fn prepare(&mut self, plan: &RenderPlan, extent: Extent) -> PortResult<()> {
        self.prepare_plan(plan, extent)
    }
    fn render(&mut self, plan: &RenderPlan, frame: FrameContext) -> PortResult<()> {
        let result = self.render_frame(plan, frame);
        if result.is_err()
            && let Some(presentation) = &self.presentation
        {
            // A failed pass must not leave an acquired surface behind. Keeping
            // it would make following frames fail or exhaust drawable pools.
            presentation.borrow_mut().abort_frame();
        }
        result
    }
    fn preview(&self) -> Option<PreviewToken> {
        self.presentation.as_ref().map(|_| PreviewToken(0))
    }
    fn capture(&mut self) -> PortResult<CapturedFrame> {
        self.readback()
    }
    fn description(&self) -> &str {
        &self.description
    }
}
