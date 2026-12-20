use super::*;
use crate::{
    audio::AudioPlan, control_io::ControlEvent, media_timeline::MediaTimeline,
    signals::SignalEngine,
};

#[test]
fn anime_club_starts_with_empty_decks_and_keeps_transport_and_headphones_independent() {
    let doc: ProjectDocument =
        serde_json::from_str(include_str!("../../../../sample/anime-club.vjay.json")).unwrap();
    let find = |label: &str| {
        doc.nodes
            .iter()
            .find(|n| n.settings.label == label)
            .unwrap()
            .id
    };
    let a = find("A / VIDEO");
    let b = find("B / VIDEO");
    let (mut s, counts, _) = fixture(doc.clone());
    s.restore(doc.clone()).unwrap();
    s.render_at(0.0).unwrap();
    let playback = |s: &Session, id: u64| {
        s.control_readout(s.project().controls.iter().find(|c| c.id == id).unwrap(), 0)
    };
    assert_eq!(playback(&s, 8), "Idle");
    assert!(s.plan().unwrap().program_active);
    assert!(s.audio_error.is_none());
    counts.borrow_mut().duration = Some(10.0);
    s.import_video("/fixtures/a.mov".into(), Some(a)).unwrap();
    s.render_at(0.0).unwrap();
    let nodes = builtin_registry();
    let mut signals = SignalEngine::default();
    signals.rebuild(&s.project().graph, &nodes).unwrap();
    assert_eq!(
        AudioPlan::compile(&s.project().graph, &signals)
            .unwrap()
            .routes
            .len(),
        1,
        "An empty B deck must not suppress A's headphone route"
    );
    s.import_video("/fixtures/b.mov".into(), Some(b)).unwrap();
    s.render_at(0.0).unwrap();
    s.seek_clip(a, 0.25).unwrap();
    s.seek_clip(b, 0.6).unwrap();
    s.render_at(0.0).unwrap();
    s.render_at(0.0).unwrap();
    let seek = |s: &Session, label: &str| {
        s.control_readout(
            s.project()
                .controls
                .iter()
                .find(|c| c.label == label)
                .unwrap(),
            3,
        )
    };
    assert_eq!(seek(&s, "A / Seek"), "00:00:02.500 / 00:00:10.000");
    assert_eq!(seek(&s, "B / Seek"), "00:00:06.000 / 00:00:10.000");
    s.set_parameter(find("A / NUDGE +"), 0, 1.0).unwrap();
    s.render_at(0.0).unwrap();
    assert!((s.media_state(a).unwrap().speed - 1.02).abs() < 1e-6);
    assert_eq!(s.media_state(b).unwrap().speed, 1.0);
    s.set_parameter(find("A / NUDGE +"), 0, 0.0).unwrap();
    s.input_event(ControlEvent::Trigger(find("A / JOG +10 MS")));
    s.render_at(0.0).unwrap();
    assert!((s.media_state(a).unwrap().seconds - 2.51).abs() < 1e-4);
    assert!((s.media_state(b).unwrap().seconds - 6.0).abs() < 1e-4);
    s.input_event(ControlEvent::Key {
        key: "q".into(),
        down: true,
    });
    s.render_at(0.0).unwrap();
    assert!(!s.media_state(a).unwrap().playing);
    assert!(s.media_state(b).unwrap().playing);
    s.render_at(0.).unwrap();
    assert_eq!(playback(&s, 8), "Paused");
    assert_eq!(playback(&s, 21), "Playing");
    let button = find("A / PLAY / PAUSE");
    s.set_parameter(button, 0, 1.).unwrap();
    s.render_at(0.).unwrap();
    s.set_parameter(button, 0, 0.).unwrap();
    s.render_at(0.).unwrap();
    assert_eq!(playback(&s, 8), "Playing");
    let headphones = find("HEADPHONE SELECT A / B");
    s.set_parameter(headphones, 0, 1.0).unwrap();
    signals.rebuild(&s.project().graph, &nodes).unwrap();
    signals.tick(0.0);
    let mut audio = AudioPlan::compile(&s.project().graph, &signals).unwrap();
    audio.update(&signals, &MediaTimeline::default());
    assert!((audio.routes.iter().find(|r| r.node == a).unwrap().gain - 0.7).abs() < 1e-6);
    assert_eq!(audio.routes.iter().find(|r| r.node == b).unwrap().gain, 0.0);
    s.set_parameter(find("A / LISTEN LEVEL"), 0, 0.25).unwrap();
    s.set_parameter(find("B / LISTEN LEVEL"), 0, 0.5).unwrap();
    s.set_parameter(find("HEADPHONES ONLY"), 0, 0.8).unwrap();
    s.set_parameter(headphones, 1, 1.).unwrap();
    signals.rebuild(&s.project().graph, &nodes).unwrap();
    signals.tick(0.);
    let mut audio = AudioPlan::compile(&s.project().graph, &signals).unwrap();
    audio.update(&signals, &MediaTimeline::default());
    for (node, gain) in [(a, 0.2), (b, 0.4)] {
        assert!((audio.routes.iter().find(|r| r.node == node).unwrap().gain - gain).abs() < 1e-6);
    }
    s.set_parameter(headphones, 1, 0.).unwrap();
    s.set_parameter(find("CROSSFADE A / B"), 0, 1.0).unwrap();
    s.set_parameter(find("MASTER / BLACKOUT"), 0, 1.0).unwrap();
    assert_eq!(
        s.project().graph.node(headphones).unwrap().parameters,
        vec![1.0, 0.0]
    );
}

#[test]
fn clip_taps_use_media_time_and_align_only_moves_the_requested_deck() {
    let doc: ProjectDocument =
        serde_json::from_str(include_str!("../../../../sample/anime-club.vjay.json")).unwrap();
    let find = |label: &str| {
        doc.nodes
            .iter()
            .find(|n| n.settings.label == label)
            .unwrap()
            .id
    };
    let a = find("A / VIDEO");
    let beat = find("A / CLIP BEAT");
    let dj = find("DJ / TEMPO");
    let (mut s, counts, _) = fixture(doc.clone());
    s.restore(doc.clone()).unwrap();
    counts.borrow_mut().duration = Some(10.);
    s.import_video("/fixtures/a.mov".into(), Some(a)).unwrap();
    s.render_at(0.).unwrap();
    for pos in [0.1, 0.16] {
        s.seek_clip(a, pos).unwrap();
        s.render_at(0.).unwrap();
        s.input_event(ControlEvent::Trigger(find("A / TAP CLIP")));
        s.render_at(0.).unwrap();
        assert_eq!(s.signal_value(beat, 1), Some(0.));
    }
    assert!((s.signal_value(beat, 0).unwrap() - 100.).abs() < 0.001);
    s.set_parameter(dj, 2, 1.).unwrap();
    s.set_parameter(dj, 0, 125.).unwrap();
    s.set_parameter(find("A / RATE BY EAR"), 0, 1.).unwrap();
    s.seek_clip(a, 0.17).unwrap();
    s.render_at(0.).unwrap();
    s.input_event(ControlEvent::Trigger(find("A / ALIGN")));
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().speed - 1.25).abs() < 0.001);
    assert!((s.media_state(a).unwrap().seconds - 1.6).abs() < 0.001);
    s.render_at(0.).unwrap();
    assert_eq!(s.signal_value(beat, 2), Some(0.));
    assert_eq!(s.signal_value(find("B / CLIP BEAT"), 0), Some(120.));
}

#[test]
fn youtube_deck_has_independent_taps_and_accepts_sync_align_and_relative_cc() {
    use crate::control_io::MidiMessage;
    let doc: ProjectDocument =
        serde_json::from_str(include_str!("../../../../sample/anime-club.vjay.json")).unwrap();
    let find = |label: &str| {
        doc.nodes
            .iter()
            .find(|n| n.settings.label == label)
            .unwrap()
            .id
    };
    let a = find("A / VIDEO");
    let beat = find("A / CLIP BEAT");
    let dj = find("DJ / TEMPO");
    let (mut s, counts, _) = fixture(doc.clone());
    s.restore(doc.clone()).unwrap();
    counts.borrow_mut().duration = Some(10.);
    s.import_video("/fixtures/a.mov".into(), Some(a)).unwrap();
    s.render_at(0.).unwrap();

    let file = a;
    let a = find("A / YOUTUBE");
    s.import_video("/fixtures/cached.mp4".into(), Some(a))
        .unwrap();
    let select = find("A / USE YOUTUBE");
    s.set_parameter(select, 0, 1.).unwrap();
    s.render_at(0.).unwrap();
    for pos in [0.1, 0.16] {
        s.seek_clip(a, pos).unwrap();
        s.render_at(0.).unwrap();
        s.input_event(ControlEvent::Trigger(find("A / TAP CLIP")));
        s.render_at(0.).unwrap();
        assert_eq!(s.signal_value(beat, 1), Some(0.));
    }
    assert!((s.signal_value(beat, 0).unwrap() - 100.).abs() < 0.001);
    s.set_parameter(dj, 2, 1.).unwrap();
    s.set_parameter(dj, 0, 125.).unwrap();
    s.set_parameter(find("A / RATE BY EAR"), 0, 1.).unwrap();
    s.seek_clip(a, 0.17).unwrap();
    s.render_at(0.).unwrap();
    s.input_event(ControlEvent::Trigger(find("A / ALIGN")));
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().speed - 1.25).abs() < 0.001);
    assert!((s.media_state(a).unwrap().seconds - 1.6).abs() < 0.001);
    s.render_at(0.).unwrap();
    assert_eq!(s.signal_value(beat, 2), Some(0.));
    assert_eq!(s.signal_value(find("B / CLIP BEAT"), 0), Some(120.));

    s.set_parameter(find("A / RATE BY EAR"), 6, 4.).unwrap();
    let nudge = find("A / NUDGE +");
    s.set_parameter(nudge, 0, 1.).unwrap();
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().speed - 1.30).abs() < 1e-5);
    s.set_parameter(nudge, 0, 0.).unwrap();
    s.input_event(ControlEvent::Trigger(find("A / JOG +100 MS")));
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().seconds - 1.7).abs() < 1e-5);
    let wheel = find("A / JOG WHEEL");
    let id = s
        .project()
        .controls
        .iter()
        .find(|c| c.node == wheel)
        .unwrap()
        .id;
    s.input_settings.midi = true;
    s.learn_control(id, 0).unwrap();
    let event = |channel, message| ControlEvent::MidiFrom {
        source: "DJ".into(),
        channel,
        message,
    };
    s.input_event(event(
        0,
        MidiMessage::Note {
            note: 6,
            velocity: 127,
        },
    ));
    let cc = |channel, value| {
        event(
            channel,
            MidiMessage::Cc {
                controller: 6,
                value,
            },
        )
    };
    for ch in [0, 0, 1, 0] {
        s.input_event(cc(ch, 1));
    }
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().seconds - 1.715).abs() < 1e-5);
    for _ in 0..2 {
        s.input_event(cc(0, 127));
        s.render_at(0.).unwrap();
    }
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().seconds - 1.705).abs() < 1e-5);
    let mut control = s
        .project()
        .controls
        .iter()
        .find(|c| c.id == id)
        .unwrap()
        .clone();
    assert_eq!(s.control_range(&control), [0.001, 100.]);
    control.range = Some([0., 100.]);
    assert_eq!(
        s.configure_control(control.clone()).unwrap_err(),
        "ms per step accepts values from 0.001 to 100"
    );
    control.range = Some([0.01, 100.]);
    s.configure_control(control.clone()).unwrap();
    s.set_parameter(wheel, 0, 0.01).unwrap();
    let before = s.media_state(a).unwrap().seconds;
    s.input_event(cc(0, 1));
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().seconds - before - 0.00001).abs() < 1e-7);
    control.midi[0].as_mut().unwrap().sensitivity = 25;
    s.configure_control(control).unwrap();
    s.input_event(cc(0, 127));
    s.render_at(0.).unwrap();
    assert!((s.media_state(a).unwrap().seconds - before - 0.0000075).abs() < 1e-7);
    assert_eq!(s.media_state(file).unwrap().seconds, 0.);
    s.set_parameter(select, 0, 0.).unwrap();
    s.render_at(0.).unwrap();
    assert_eq!(s.signal_value(beat, 0), Some(120.));
}
