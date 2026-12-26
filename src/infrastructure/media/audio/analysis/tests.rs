use super::*;

#[test]
fn track_envelope_keeps_silence_and_compacts_long_recordings() {
    let mut track = Envelope::default();
    for t in 0..66000 {
        track.push(std::iter::once(if t % 100 == 25 { 0.8 } else { 0. }));
    }
    let result = track.finish();
    assert_eq!(result.peaks.len(), 33000);
    assert_eq!(result.peaks[0], 0);
    assert_eq!(result.peaks[12], 255);
    assert_eq!(result.seconds, 330.);
    assert!((result.bpm - 120.).abs() < 0.2);
    assert!((result.offset - 0.125).abs() < 0.015);
}

#[test]
#[ignore = "requires ffmpeg, uses a temporary diagnostic pulse train without an audio device"]
fn background_decode_shares_a_result_and_does_not_open_a_cue_route() {
    use vjay_application::signals::SignalEngine;
    use vjay_domain::{
        builtins::{ids, registry},
        graph::{Connection, Graph},
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("audio test.wav");
    let mut wav = Vec::new();
    const SIZE: u32 = 8000 * 2 * 10;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + SIZE).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    for word in [16_u32, 0x00010001, 8000, 16000, 0x00100002] {
        wav.extend_from_slice(&word.to_le_bytes());
    }
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&SIZE.to_le_bytes());
    for n in 0..SIZE / 2 {
        let sample = if (1000..1040).contains(&(n % 4000)) {
            20000_i16
        } else {
            0
        };
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write(&path, wav).unwrap();
    let nodes = registry();
    let mut graph = Graph::default();
    let src = graph.add(ids::VIDEO, &nodes).unwrap();
    graph.bind_asset(src, AssetId(0), &nodes).unwrap();
    for kind in ["AudioWaveform", "AudioBpmDetect"] {
        let monitor = graph.add(kind, &nodes).unwrap();
        graph
            .connect(Connection {
                from: src,
                output: 1,
                to: monitor,
                input: 0,
            })
            .unwrap();
    }
    let mut signals = SignalEngine::default();
    signals.rebuild(&graph, &nodes).unwrap();
    let plan = AudioPlan::compile(&graph, &signals).unwrap();
    assert!(plan.routes.is_empty());
    let mut cache = Cache::default();
    let assets = [MediaAsset {
        id: AssetId(0),
        path,
    }];
    cache.prepare(&plan, &assets, Path::new("ffmpeg"));
    assert_eq!(cache.0.len(), 1);
    let slot = cache.0[0].result.clone();
    cache.prepare(&plan, &assets, Path::new("ffmpeg"));
    assert!(Arc::ptr_eq(&slot, &cache.0[0].result));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while cache.get(AssetId(0)).is_none() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let data = cache
        .get(AssetId(0))
        .expect("background analysis timed out");
    assert_eq!(data.seconds, 10.);
    assert!((data.bpm - 120.).abs() < 0.1);
    assert!((data.offset - 0.125).abs() < 0.01);
    assert_eq!(data.peaks[25], 255);
    cache.prepare(&AudioPlan::default(), &[], Path::new("ffmpeg"));
    assert!(cache.0.is_empty());
}
