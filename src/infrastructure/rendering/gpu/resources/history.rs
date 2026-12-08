use std::ops::Range;
use vjay_application::{compiler::RenderPlan, ports::Extent};
use vjay_domain::execution::{HistorySource, TemporalImage};

struct Image {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    source: Option<usize>,
}
struct Frame {
    images: Range<usize>,
    ready: bool,
    seconds: Option<f64>,
}
pub(crate) struct Histories {
    images: Vec<Image>,
    bindings: Vec<[Option<usize>; 8]>,
    frames: Vec<Frame>,
}
impl Histories {
    pub fn new(device: &wgpu::Device, plan: &RenderPlan, extent: Extent) -> Self {
        let mut result = Self {
            images: Vec::new(),
            bindings: vec![[None; 8]; plan.steps.len()],
            frames: Vec::new(),
        };
        for (index, step) in plan.steps.iter().enumerate() {
            let start = result.images.len();
            if let Some(temporal) = &step.operation.temporal {
                for image in &temporal.images {
                    let texture = device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("persistent image history"),
                        size: wgpu::Extent3d {
                            width: extent.width,
                            height: extent.height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                    });
                    let view = texture.create_view(&Default::default());
                    let source = match image.source {
                        HistorySource::Input(port) => step.inputs[port],
                        HistorySource::Output => Some(step.target),
                    };
                    result.bindings[index][image.binding] = Some(result.images.len());
                    result.images.push(Image {
                        texture,
                        view,
                        source,
                    });
                }
            }
            result.frames.push(Frame {
                images: start..result.images.len(),
                ready: false,
                seconds: None,
            });
        }
        result
    }
    pub fn view(&self, step: usize, port: usize) -> Option<&wgpu::TextureView> {
        self.bindings[step][port].map(|i| &self.images[i].view)
    }
    pub fn uniforms(
        &self,
        index: usize,
        description: Option<&TemporalImage>,
        seconds: f64,
        parameters: &mut [u8],
    ) {
        let Some(description) = description else {
            return;
        };
        let frame = &self.frames[index];
        let ready = if frame.ready { 1.0_f32 } else { 0.0 };
        let offset = description.ready_parameter * 4;
        parameters[offset..offset + 4].copy_from_slice(&ready.to_ne_bytes());
        if let Some(index) = description.delta_parameter {
            let delta = frame.seconds.map_or(1.0 / 60.0, |last| seconds - last);
            let delta = if delta > 0.0 {
                delta.min(60.0) as f32
            } else {
                1.0 / 60.0
            };
            parameters[index * 4..index * 4 + 4].copy_from_slice(&delta.to_ne_bytes());
        }
    }
    pub fn capture(
        &self,
        index: usize,
        encoder: &mut wgpu::CommandEncoder,
        textures: &[wgpu::Texture],
    ) {
        for image in &self.images[self.frames[index].images.clone()] {
            if let Some(source) = image.source {
                let source = &textures[source];
                encoder.copy_texture_to_texture(
                    source.as_image_copy(),
                    image.texture.as_image_copy(),
                    source.size(),
                );
            }
        }
    }
    pub fn committed(&mut self, seconds: f64) {
        for frame in &mut self.frames {
            frame.ready = true;
            frame.seconds = Some(seconds);
        }
    }
}
