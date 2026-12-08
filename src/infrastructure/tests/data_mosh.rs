use std::sync::Arc;
use vjay_application::{
    compiler::{RenderPlan, compile},
    media::FrameDelivery,
    ports::*,
};
use vjay_domain::{
    builtins::{ids, registry},
    graph::{Connection, Graph},
    settings::NodeSettings,
};
use vjay_infrastructure::{gpu::WgpuRuntimeFactory, media::FfmpegDecoderFactory};

fn plan(shader: &str) -> (RenderPlan, usize) {
    let nodes = registry();
    let mut graph = Graph::default();
    let source = graph.add(ids::GLSL, &nodes).unwrap();
    graph
        .set_settings(
            source,
            NodeSettings {
                shader: shader.into(),
                ..Default::default()
            },
            &nodes,
        )
        .unwrap();
    let mosh = graph.add("DataMosh", &nodes).unwrap();
    let invert_a = graph.add(ids::INVERT, &nodes).unwrap();
    let invert_b = graph.add(ids::INVERT, &nodes).unwrap();
    let output = graph.add(ids::OUTPUT, &nodes).unwrap();
    // Downstream passes reuse pooled textures after the history has been captured.
    for (from, to) in [
        (source, mosh),
        (mosh, invert_a),
        (invert_a, invert_b),
        (invert_b, output),
    ] {
        graph
            .connect(Connection {
                from,
                to,
                input: 0,
                output: 0,
            })
            .unwrap();
    }
    let plan = compile(&graph, output, &nodes).unwrap();
    let index = plan.steps.iter().position(|s| s.node == mosh).unwrap();
    (plan, index)
}
fn renderer() -> Box<dyn RenderBackend> {
    WgpuRuntimeFactory::headless(
        Arc::new(FfmpegDecoderFactory::new("ffmpeg".into(), "ffprobe".into())),
        vjay_infrastructure::gpu::programs::builtin_programs(),
    )
    .unwrap()
    .create_renderer()
    .unwrap()
}
fn draw(
    renderer: &mut dyn RenderBackend,
    plan: &RenderPlan,
    extent: Extent,
    source_time: f32,
    time: f64,
) -> Vec<u8> {
    renderer
        .render(
            plan,
            FrameContext {
                seconds: source_time,
                timeline_seconds: time,
                extent,
                delivery: FrameDelivery::Exact,
            },
        )
        .unwrap();
    renderer.capture().unwrap().rgba
}

#[test]
#[ignore = "requires a native WebGPU adapter; checks temporal textures and uniform-only edits"]
fn data_mosh_seeds_freezes_resets_and_bypasses_without_repreparing() {
    let (mut plan, step) = plan(
        "void mainImage(out vec4 c, in vec2 p) { c=iTime<0.5 ? vec4(1,0,0,0.4) : vec4(0,0,1,0.4); }",
    );
    let mut renderer = renderer();
    let extent = Extent::new(91, 53).unwrap();
    renderer.prepare(&plan, extent).unwrap();
    let red = draw(&mut *renderer, &plan, extent, 0.0, 0.0);
    assert!(
        red.as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [255, 0, 0, 102])
    );
    plan.steps[step].operation.set_parameter(5, 1.0); // Freeze.
    let held = draw(&mut *renderer, &plan, extent, 1.0, 1.0 / 60.0);
    assert_eq!(held, red);
    plan.steps[step].operation.set_parameter(6, 1.0); // Reset also works while frozen.
    let blue = draw(&mut *renderer, &plan, extent, 1.0, 2.0 / 60.0);
    assert!(
        blue.as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [0, 0, 255, 102])
    );
    plan.steps[step].operation.set_parameter(6, 0.0);
    assert_eq!(draw(&mut *renderer, &plan, extent, 0.0, 3.0 / 60.0), blue);
    plan.steps[step].operation.set_parameter(0, 0.0); // Mix=0 is exact bypass, including alpha.
    assert_eq!(draw(&mut *renderer, &plan, extent, 0.0, 4.0 / 60.0), red);
    plan.steps[step].operation.set_parameter(0, 1.0);
    renderer
        .prepare(&plan, Extent::new(53, 91).unwrap())
        .unwrap();
    assert!(
        draw(
            &mut *renderer,
            &plan,
            Extent::new(53, 91).unwrap(),
            1.0,
            5.0 / 60.0
        )
        .as_chunks::<4>()
        .0
        .iter()
        .all(|p| *p == [0, 0, 255, 102])
    );
}

#[test]
#[ignore = "requires a native WebGPU adapter; checks motion and frame-time normalization"]
fn data_mosh_motion_changes_feedback_and_decay_accounts_for_frame_duration() {
    let (mut plan, step) = plan(
        "void mainImage(out vec4 c, in vec2 p) { float v=0.5+0.5*sin((p.x-iTime*7.0)*0.08); c=vec4(v, v*0.5, 0.1, 1); }",
    );
    let extent = Extent::new(91, 53).unwrap();
    let mut renderer = renderer();
    let mut results = Vec::new();
    for motion in [0.0, 1.0] {
        plan.steps[step].operation.set_parameter(3, motion);
        plan.steps[step].operation.set_parameter(4, 0.0);
        renderer.prepare(&plan, extent).unwrap();
        draw(&mut *renderer, &plan, extent, 0.0, 0.0);
        results.push(draw(&mut *renderer, &plan, extent, 1.0, 1.0 / 60.0));
    }
    assert_ne!(
        results[0], results[1],
        "motion must displace the previous output"
    );
    let (mut plan, step) = self::plan(
        "void mainImage(out vec4 c, in vec2 p) { c=iTime<0.5 ? vec4(1,0,0,1) : vec4(0,0,1,1); }",
    );
    plan.steps[step].operation.set_parameter(1, 0.5);
    let mut results = Vec::new();
    for frames in [1, 2] {
        renderer.prepare(&plan, extent).unwrap();
        draw(&mut *renderer, &plan, extent, 0.0, 0.0);
        for i in 1..=frames {
            let pixels = draw(
                &mut *renderer,
                &plan,
                extent,
                1.0,
                i as f64 / (frames * 30) as f64,
            );
            if i == frames {
                results.push(pixels);
            }
        }
    }
    assert!(
        results[0]
            .iter()
            .zip(&results[1])
            .all(|(a, b)| a.abs_diff(*b) <= 1)
    );
}
