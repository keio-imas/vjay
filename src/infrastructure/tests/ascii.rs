use std::sync::Arc;
use vjay_application::{compiler::compile, media::FrameDelivery, ports::*};
use vjay_domain::{
    builtins::{ids, registry},
    graph::{Connection, Graph},
    node::NodeFactory,
    settings::NodeSettings,
};
use vjay_infrastructure::{gpu::WgpuRuntimeFactory, media::FfmpegDecoderFactory};

#[test]
fn ascii_exposes_an_image_effect_and_connectable_controls() {
    let nodes = registry();
    let node = nodes.get(ids::ASCII).unwrap();
    let schema = node.schema(&node.default_settings());
    assert_eq!(schema.definition.category, "Effects");
    assert_eq!(
        schema.inputs[0].signal,
        vjay_domain::port::SignalType::Texture
    );
    assert_eq!(schema.input_count(), 9);
    assert_eq!(
        schema.parameters[4].choices,
        &["Source", "White", "Green", "Amber"]
    );
    assert_eq!(schema.parameters[7].min, 0.0);
}

#[test]
#[ignore = "requires a native WebGPU adapter; checks glyphs, alpha, color and uniform-only edits"]
fn ascii_draws_glyphs_on_the_gpu_and_mix_zero_preserves_input() {
    let nodes = registry();
    let runtime = WgpuRuntimeFactory::headless(
        Arc::new(FfmpegDecoderFactory::new("ffmpeg".into(), "ffprobe".into())),
        vjay_infrastructure::gpu::programs::builtin_programs(),
    )
    .unwrap();
    let mut renderer = runtime.create_renderer().unwrap();
    let mut graph = Graph::default();
    let image = graph.add(ids::GLSL, &nodes).unwrap();
    graph
        .set_settings(
            image,
            NodeSettings {
                shader: "void mainImage(out vec4 c, in vec2 p) { c=vec4(0.8,0.4,0.2,0.4); }".into(),
                ..Default::default()
            },
            &nodes,
        )
        .unwrap();
    let ascii = graph.add(ids::ASCII, &nodes).unwrap();
    let out = graph.add(ids::OUTPUT, &nodes).unwrap();
    for (from, to) in [(image, ascii), (ascii, out)] {
        graph
            .connect(Connection {
                from,
                to,
                input: 0,
                output: 0,
            })
            .unwrap();
    }
    let mut plan = compile(&graph, out, &nodes).unwrap();
    let step = plan
        .steps
        .iter()
        .position(|step| step.node == ascii)
        .unwrap();
    let extent = Extent::new(123, 67).unwrap();
    renderer.prepare(&plan, extent).unwrap();
    let mut draw = |plan: &vjay_application::compiler::RenderPlan| {
        renderer
            .render(
                plan,
                FrameContext {
                    seconds: 0.0,
                    timeline_seconds: 0.0,
                    extent,
                    delivery: FrameDelivery::Exact,
                },
            )
            .unwrap();
        renderer.capture().unwrap().rgba
    };
    plan.steps[step].operation.parameters[3] = 1.0; // Select the densest glyph.
    plan.steps[step].operation.parameters[4] = 2.0; // Green.
    plan.steps[step].operation.parameters[6] = 0.0; // Transparent background.
    let rendered = draw(&plan);
    let pixels = rendered.as_chunks::<4>().0;
    let ink = pixels.iter().filter(|p| p[3] != 0).count();
    assert!(
        ink > pixels.len() / 10 && ink < pixels.len() * 4 / 5,
        "glyph coverage: {ink}"
    );
    assert!(
        pixels
            .iter()
            .filter(|p| p[3] != 0)
            .all(|p| (p[0] as i16 - 51).abs() <= 1
                && p[1] == 255
                && (p[2] as i16 - 89).abs() <= 1
                && (p[3] as i16 - 102).abs() <= 1)
    );
    assert!(
        pixels
            .iter()
            .filter(|p| p[3] == 0)
            .all(|p| p[..3] == [0, 0, 0])
    );

    plan.steps[step].operation.parameters[0] = 20.0;
    assert_ne!(
        rendered,
        draw(&plan),
        "cell size must change glyph geometry without prepare"
    );
    plan.steps[step].operation.parameters[5] = 1.0;
    assert!(
        draw(&plan).iter().all(|&v| v == 0),
        "inverted white cells select space"
    );
    plan.steps[step].operation.parameters[7] = 0.0;
    assert!(
        draw(&plan)
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [204, 102, 51, 102]),
        "Mix=0 must preserve the original pixels"
    );
}
