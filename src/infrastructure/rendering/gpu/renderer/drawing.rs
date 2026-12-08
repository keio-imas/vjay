use super::*;

impl WgpuRenderer {
    pub(super) fn render_frame(
        &mut self,
        plan: &RenderPlan,
        frame: FrameContext,
    ) -> PortResult<()> {
        self.images.update(&self.queue, plan, frame.delivery)?;
        if let Some(native) = self.native_video.as_mut() {
            native.begin_frame()?;
        }
        let video_result = self
            .video
            .as_mut()
            .map_or(Ok(()), |video| video.update(&self.queue, plan, frame));
        // Commit accepted GPU video work even if another source failed. That
        // work can already own transfer slots or have registered fence waits.
        let batch_result = self
            .native_video
            .as_mut()
            .map_or(Ok(()), |native| native.end_frame());
        video_result?;
        batch_result?;
        let resources = self
            .resources
            .as_mut()
            .ok_or("Renderer has not been prepared")?;
        if resources.extent != frame.extent || resources.groups.len() != plan.steps.len() {
            return Err("Execution plan and prepared resources differ".into());
        }
        for (i, step) in plan.steps.iter().enumerate() {
            let viewport = [
                frame.extent.width as f32,
                frame.extent.height as f32,
                frame.seconds,
                step.operation.selector,
            ];
            let offset = i * resources.stride;
            resources.staging[offset..offset + 16].copy_from_slice(bytemuck::cast_slice(&viewport));
            let parameters = &step.operation.parameters;
            if parameters.len() > 64 {
                return Err("A GPU pass supports up to 64 scalar uniforms".into());
            }
            resources.staging[offset + 16..offset + 16 + parameters.len() * 4]
                .copy_from_slice(bytemuck::cast_slice(parameters));
            resources.histories.uniforms(
                i,
                step.operation.temporal.as_ref(),
                frame.timeline_seconds,
                &mut resources.staging[offset + 16..offset + 16 + parameters.len() * 4],
            );
        }
        // One contiguous upload and one command submission for the graph.
        self.queue
            .write_buffer(&resources.uniforms, 0, &resources.staging);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("vjay graph"),
            });
        self.streams
            .update(&self.device, &self.queue, &mut encoder)?;
        for (i, step) in plan.steps.iter().enumerate() {
            if !resources.forwarded[i] {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("node pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &resources.views[step.target],
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(&self.pipelines[i]);
                pass.set_bind_group(0, &resources.groups[i], &[(i * resources.stride) as u32]);
                pass.draw(0..3, 0..1);
                drop(pass);
            }
            resources
                .histories
                .capture(i, &mut encoder, &resources.textures);
            // Consume the preview before pooled output textures may be reused.
            if let Some(p) = &self.presentation {
                for index in step.preview.iter().chain(&step.extra_previews) {
                    p.borrow_mut()
                        .encode_node(*index, &self.device, &mut encoder)?;
                }
            }
        }
        if !plan.program_active {
            let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("empty program"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &resources.views[plan.output_slot],
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        if let Some(presentation) = &self.presentation {
            presentation
                .borrow_mut()
                .encode(&self.device, &mut encoder)?
        }
        self.streams.encode(&mut encoder, &resources.textures)?;
        self.queue.submit([encoder.finish()]);
        resources.histories.committed(frame.timeline_seconds);
        self.submitted_frames += 1;
        self.streams.submitted(&self.device, &self.queue)?;
        if let Some(presentation) = &self.presentation {
            presentation.borrow_mut().present(&self.queue);
        }
        Ok(())
    }
}
