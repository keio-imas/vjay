use std::sync::Arc;
use vjay_application::{ports::*, project::Point, session::Session};
use vjay_domain::{
    builtins::{ids, registry},
    graph::Connection,
};
use vjay_infrastructure::{
    gpu::WgpuRuntimeFactory, media::FfmpegDecoderFactory, storage::JsonProjectStore,
};

#[test]
#[ignore = "requires a native GPU; checks Null modulation, meters, subpatches and project persistence"]
fn null_modulates_pixels_without_an_extra_pass_and_survives_project_and_subpatch_edits() {
    let runtime = WgpuRuntimeFactory::headless(
        Arc::new(FfmpegDecoderFactory::new("ffmpeg".into(), "ffprobe".into())),
        vjay_infrastructure::gpu::programs::builtin_programs(),
    )
    .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let mut session = Session::new(
        Box::new(registry()),
        &runtime,
        Box::new(JsonProjectStore::new(temp.path().join("null.json"))),
        Extent::new(64, 32).unwrap(),
    )
    .unwrap();
    let output = session.project().output.unwrap();
    let mut add = |name: &str| session.add_node(name, Point { x: 0.0, y: 0.0 }).unwrap();
    let source = add(ids::CONSTANT);
    let first = add("Null");
    let last = add("Null");
    let color = add(ids::SOLID);
    for (from, to) in [
        (source, first),
        (first, last),
        (last, color),
        (color, output),
    ] {
        session
            .connect(Connection {
                from,
                to,
                input: 0,
                output: 0,
            })
            .unwrap();
    }
    session.set_parameter(color, 1, 0.0).unwrap();
    session.set_parameter(color, 2, 0.0).unwrap();
    let mut settings = session.project().graph.node(last).unwrap().settings.clone();
    settings.label = "MASTER LEVEL".into();
    session.set_settings(last, settings).unwrap();
    session.pin_output(last, 0).unwrap();
    for (index, value) in [0.25, 0.75].into_iter().enumerate() {
        session.set_parameter(source, 0, value).unwrap();
        session.render_at(index as f64 / 60.0).unwrap();
        assert_eq!(
            session.plan().unwrap().steps.len(),
            1,
            "Null adds no GPU pass"
        );
        assert_eq!(session.signal_value(last, 0), Some(value));
        let image = session.capture().unwrap();
        let red = (value * 255.0).round() as u8;
        assert!(
            image
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[0].abs_diff(red) <= 1 && p[1] == 0 && p[2] == 0 && p[3] == 255)
        );
    }
    let before = session.capture().unwrap().rgba;
    session.save().unwrap();
    session.set_parameter(source, 0, 0.125).unwrap();
    session.render_at(0.1).unwrap();
    assert_ne!(session.capture().unwrap().rgba, before);
    session.load().unwrap();
    session.render_at(0.2).unwrap();
    assert_eq!(session.capture().unwrap().rgba, before);
    assert_eq!(session.signal_value(last, 0), Some(0.75));
    assert_eq!(
        session.project().graph.node(last).unwrap().settings.label,
        "MASTER LEVEL"
    );
    assert_eq!(session.project().controls[0].node, last);
    session.encapsulate(&[first, last]).unwrap();
    session.render_at(0.3).unwrap();
    assert_eq!(session.capture().unwrap().rgba, before);
    assert_eq!(session.plan().unwrap().steps.len(), 1);
    session.set_parameter(source, 0, 0.25).unwrap();
    session.render_at(0.4).unwrap();
    assert_ne!(session.capture().unwrap().rgba, before);
}
