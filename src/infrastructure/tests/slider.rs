use std::sync::Arc;
use vjay_application::{control_io::ControlEvent, ports::*, session::Session};
use vjay_domain::{builtins::registry, graph::NodeId};
use vjay_infrastructure::{
    gpu::WgpuRuntimeFactory, media::FfmpegDecoderFactory, storage::JsonProjectStore,
};

#[test]
#[ignore = "requires a native GPU; verifies the ready-to-use random Slider project and manual overrides"]
fn random_slider_example_updates_pixels_and_allows_repeated_manual_takeover() {
    let runtime = WgpuRuntimeFactory::headless(
        Arc::new(FfmpegDecoderFactory::new("ffmpeg".into(), "ffprobe".into())),
        vjay_infrastructure::gpu::programs::builtin_programs(),
    )
    .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let mut session = Session::new(
        Box::new(registry()),
        &runtime,
        Box::new(JsonProjectStore::new(temp.path().join("slider.json"))),
        Extent::new(160, 90).unwrap(),
    )
    .unwrap();
    let document = serde_json::from_str(include_str!(
        "../../../docs/examples/random-slider.vjay.json"
    ))
    .unwrap();
    session.restore(document).unwrap();
    let slider = NodeId(3);
    let button = NodeId(4);
    let binding = session.project().controls[1].clone();
    session.render_at(0.0).unwrap();
    let initial = session.capture().unwrap().rgba;
    session.input_event(ControlEvent::Trigger(button));
    session.render_at(0.0).unwrap();
    let first = session.control_value(&binding);
    assert_eq!(Some(first), session.signal_value(NodeId(7), 0));
    assert!(!session.parameter_driven(slider, 0));
    assert!((-180.0..=180.0).contains(&first));
    let random = session.capture().unwrap().rgba;
    assert_ne!(random, initial);
    session.render_at(0.0).unwrap();
    assert_eq!(session.control_value(&binding), first);
    assert_eq!(session.capture().unwrap().rgba, random);
    session.set_parameter(slider, 0, 90.0).unwrap();
    session.render_at(0.0).unwrap();
    assert_eq!(session.control_value(&binding), 90.0);
    let manual = session.capture().unwrap().rgba;
    assert_ne!(manual, random);
    session.input_event(ControlEvent::Trigger(button));
    session.render_at(0.0).unwrap();
    assert_ne!(session.control_value(&binding), first);
    assert_eq!(
        Some(session.control_value(&binding)),
        session.signal_value(NodeId(7), 0)
    );
    session.set_parameter(slider, 0, 90.0).unwrap();
    session.render_at(0.0).unwrap();
    assert_eq!(session.control_value(&binding), 90.0);
    assert_eq!(session.capture().unwrap().rgba, manual);
    session.encapsulate(&[slider]).unwrap();
    session.render_at(0.0).unwrap();
    assert_eq!(session.capture().unwrap().rgba, manual);
    assert_eq!(session.plan().unwrap().steps.len(), 2);
}
