use super::*;
use crate::audio::{Analysis, AudioBackend, AudioPlan};
use crate::compiler::PreviewHost;
use crate::workspace::{SeekMode, SeekOptions};

struct Tracks(Arc<Analysis>);
impl AudioBackend for Tracks {
    fn analysis(&self, _: vjay_domain::node::AssetId) -> Option<&Arc<Analysis>> {
        Some(&self.0)
    }
    fn prepare(&mut self, _: &AudioPlan, _: &[crate::media::MediaAsset]) -> PortResult<()> {
        Ok(())
    }
    fn update(&mut self, _: &AudioPlan, _: bool) -> PortResult<()> {
        Ok(())
    }
}

#[test]
fn selected_track_supplies_the_beat_grid_and_waveform_even_with_cue_muted() {
    let doc: ProjectDocument =
        serde_json::from_str(include_str!("../../../../sample/anime-club.vjay.json")).unwrap();
    let (mut s, counts, _) = fixture(doc.clone());
    s.audio = Box::new(Tracks(Arc::new(Analysis {
        bpm: 150.,
        offset: 0.1,
        confidence: 0.9,
        seconds: 10.,
        peaks: Box::new([1, 2, 3]),
    })));
    counts.borrow_mut().duration = Some(10.);
    s.restore(doc).unwrap();
    let file = NodeId(11);
    let url = NodeId(102);
    let wave = NodeId(13);
    s.import_video("/fixtures/a.mov".into(), Some(file))
        .unwrap();
    for _ in 0..3 {
        s.render_at(0.).unwrap();
    }
    let p = s.plan().unwrap();
    let monitor = p
        .previews
        .iter()
        .find(|p| p.node == NodeId(107) && p.host == PreviewHost::Controls)
        .expect("A visual monitor while YouTube is empty");
    assert_eq!(p.steps[monitor.step].node, NodeId(15));
    assert_eq!(s.signal_value(NodeId(105), 2), Some(0.9));
    assert_eq!(s.signal_value(NodeId(212), 0), Some(150.));
    assert_eq!(
        &*s.waveform(wave).unwrap().analysis.unwrap().peaks,
        &[1, 2, 3]
    );
    s.set_parameter(wave, 0, 0.23).unwrap();
    for _ in 0..3 {
        s.render_at(0.).unwrap();
    }
    assert!((s.clip_position(file).unwrap().fraction() - 0.23).abs() < 0.001);
    assert!((s.signal_value(NodeId(212), 1).unwrap() - 0.5).abs() < 0.001);
    assert_eq!(s.signal_value(NodeId(216), 0), Some(120.));
    s.import_video("/fixtures/cached.mp4".into(), Some(url))
        .unwrap();
    s.set_parameter(NodeId(100), 0, 1.).unwrap();
    for _ in 0..3 {
        s.render_at(0.).unwrap();
    }
    s.set_parameter(wave, 0, 0.77).unwrap();
    for _ in 0..3 {
        s.render_at(0.).unwrap();
    }
    assert!((s.clip_position(file).unwrap().fraction() - 0.23).abs() < 0.001);
    assert!((s.clip_position(url).unwrap().fraction() - 0.77).abs() < 0.001);
    assert!((s.waveform(wave).unwrap().position.unwrap().fraction() - 0.77).abs() < 0.001);
}

#[test]
fn seek_preferences_are_independent_and_round_trip() {
    let doc: ProjectDocument =
        serde_json::from_str(include_str!("../../../../sample/anime-club.vjay.json")).unwrap();
    let (mut s, _, _) = fixture(doc.clone());
    s.restore(doc).unwrap();
    let mut c = s
        .project()
        .controls
        .iter()
        .find(|c| c.id == 4)
        .unwrap()
        .clone();
    let custom = SeekOptions {
        mode: SeekMode::Off,
        absolute: 0.75,
        relative: 0.03,
    };
    c.seek = Some(custom);
    s.configure_control(c.clone()).unwrap();
    c.seek.as_mut().unwrap().relative = 0.;
    assert!(s.configure_control(c).is_err());
    let mut workspace = s.project().workspace;
    workspace.seek.mode = SeekMode::Relative;
    s.set_workspace(workspace).unwrap();
    let saved = serde_json::to_string(&s.project().document()).unwrap();
    s.restore(serde_json::from_str(&saved).unwrap()).unwrap();
    let get = |id| {
        s.project()
            .controls
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .seek
    };
    assert_eq!(get(4), Some(custom));
    assert_eq!(
        get(17),
        Some(SeekOptions {
            mode: SeekMode::Relative,
            ..Default::default()
        })
    );
    assert_eq!(s.project().workspace.seek, workspace.seek);
}

#[test]
fn new_waveforms_are_display_only_and_monitor_creation_does_not_wire_the_graph() {
    let doc: ProjectDocument =
        serde_json::from_str(include_str!("../../../../sample/anime-club.vjay.json")).unwrap();
    let (mut s, _, _) = fixture(doc.clone());
    s.restore(doc).unwrap();
    let before = s.project().document().connections;
    let wave = s.add_control(WidgetKind::Waveform).unwrap();
    let preview = s.add_control(WidgetKind::VideoPreview).unwrap();
    let controls = &s.project().controls;
    let binding = controls.iter().find(|c| c.id == wave).unwrap();
    assert_eq!(binding.seek_options().mode, SeekMode::Off);
    let monitor = controls.iter().find(|c| c.id == preview).unwrap().node;
    assert!(s.pin_control(monitor, 0).is_err());
    assert_eq!(s.project().document().connections, before);
}

#[test]
fn clip_beat_migrates_parameter_cables_to_the_new_port_layout() {
    let mut doc: ProjectDocument =
        serde_json::from_str(include_str!("../../../../sample/anime-club.vjay.json")).unwrap();
    let clip = NodeId(212);
    doc.nodes
        .iter_mut()
        .find(|n| n.id == clip)
        .unwrap()
        .settings
        .port_version = 0;
    doc.connections
        .retain(|e| e.to != clip || e.input < 4 || e.input == 8);
    let bank = doc
        .connections
        .iter_mut()
        .find(|e| e.to == clip && e.input == 8)
        .unwrap();
    bank.input = 6;
    let (mut s, _, _) = fixture(doc.clone());
    s.restore(doc).unwrap();
    assert!(
        s.project()
            .document()
            .connections
            .iter()
            .any(|e| e.to == clip && e.from == NodeId(100) && e.input == 8)
    );
}
