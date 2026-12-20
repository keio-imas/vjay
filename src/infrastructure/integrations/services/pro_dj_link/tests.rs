use super::*;
use crate::services::nodes::ProDjLinkNode;
use std::{net::UdpSocket, sync::Mutex, thread, time::Duration};
use vjay_application::signals::SignalEngine;
use vjay_domain::{
    builtins::registry,
    graph::{Connection, Graph},
    node::Node,
};

fn packet(device: u8, beat: u8) -> [u8; 96] {
    let mut bytes = [0u8; 96];
    bytes[..11].copy_from_slice(b"Qspt1WmJOL\x28");
    bytes[0x1f..0x24].copy_from_slice(&[1, 0, device, 0, 60]);
    bytes[0x54..0x58].copy_from_slice(&0x100000u32.to_be_bytes());
    bytes[0x5a..0x5c].copy_from_slice(&12000u16.to_be_bytes());
    bytes[0x5c] = beat;
    bytes[0x5f] = device;
    bytes
}
fn read(link: &mut Link, now: Instant) -> [f32; 16] {
    let mut events = Vec::new();
    link.poll_at(now, NodeId(1), &mut events);
    let ControlEvent::NodeValues { values, .. } = events[0] else {
        panic!()
    };
    values
}

#[test]
fn validates_beat_frames_and_applies_pitch() {
    let now = Instant::now();
    let mut bytes = packet(1, 3);
    bytes[0x54..0x58].copy_from_slice(&0x120000u32.to_be_bytes());
    assert_eq!(Beat::parse(&bytes, now).unwrap().bpm, 135.0);
    for len in 0..96 {
        assert!(Beat::parse(&bytes[..len], now).is_none());
    }
    for offset in [0, 10, 0x1f, 0x20, 0x21, 0x23, 0x54, 0x5c] {
        let mut bad = bytes;
        bad[offset] = 255;
        assert!(Beat::parse(&bad, now).is_none());
    }
    bytes[0x5a..0x5c].fill(255);
    assert!(Beat::parse(&bytes, now).is_none());
}

#[test]
fn two_nodes_follow_independent_clocks_and_clear_stale_values() {
    let t = Instant::now();
    let mut beats = Beats::default();
    beats.record(Beat::parse(&packet(2, 1), t).unwrap());
    let feed = Arc::new(Mutex::new(Ok(beats)));
    let mut auto = Link {
        feed: Some(feed.clone()),
        ..Default::default()
    };
    let mut player = Link {
        feed: Some(feed.clone()),
        ..Default::default()
    };
    player.update(&[1.0, 2.0, 0.]);
    let v = read(&mut auto, t);
    assert_eq!(&v[..10], &[120., 2., 0., 1., 1., 0., 1., 2., 0., 1.]);
    assert_eq!(read(&mut player, t), v);
    beats.record(Beat::parse(&packet(2, 1), t + Duration::from_millis(5)).unwrap());
    beats.record(Beat::parse(&packet(1, 3), t + Duration::from_millis(50)).unwrap());
    *feed.lock().unwrap() = Ok(beats);
    let v = read(&mut auto, t + Duration::from_millis(125));
    assert_eq!(&v[2..8], &[0.25, 0., 1., 0.0625, 0., 2.]);
    auto.update(&[1., 1., 0.]);
    assert_eq!(read(&mut auto, t + Duration::from_millis(130))[3], 0.);
    auto.update(&[1., 0., 0.]);
    let next = t + Duration::from_millis(500);
    beats.record(Beat::parse(&packet(33, 4), next).unwrap());
    beats.record(Beat::parse(&packet(2, 2), next).unwrap());
    *feed.lock().unwrap() = Ok(beats);
    assert_eq!(read(&mut auto, next)[7], 33.);
    let v = read(&mut player, next);
    assert_eq!(&v[3..8], &[1., 2., 0.25, 0., 2.]);
    assert_eq!(read(&mut player, next + Duration::from_secs(2)), [0.; 16]);
    auto.update(&[0., 0., 0.]);
    assert_eq!(read(&mut auto, next), [0.; 16]);
    assert!(auto.feed.is_none());
}

#[test]
#[ignore = "requires UDP loopback"]
fn loopback_packets_reach_graph_parameters_and_status_text() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = socket.local_addr().unwrap();
    let feed = Arc::new(Mutex::new(Ok(Beats::default())));
    let weak = Arc::downgrade(&feed);
    let worker = thread::spawn(move || receiver::receive(&socket, &weak));
    let mut link = Link {
        feed: Some(feed),
        ..Default::default()
    };
    let mut nodes = registry();
    let kind = ProDjLinkNode.descriptor().type_id;
    nodes.register(ProDjLinkNode).unwrap();
    let mut g = Graph::default();
    let src = g.add(kind, &nodes).unwrap();
    let dst = g.add("Multiply", &nodes).unwrap();
    g.connect(Connection {
        from: src,
        output: 0,
        to: dst,
        input: 0,
    })
    .unwrap();
    let mut signals = SignalEngine::default();
    signals.rebuild(&g, &nodes).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    sender.send_to(&packet(4, 1), addr).unwrap();
    let start = Instant::now();
    loop {
        link.poll(src, &mut signals.events);
        signals.tick(start.elapsed().as_secs_f64());
        if signals.output(src, 9) == Some(1.) {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(2));
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(signals.value(dst, 0), Some(120.));
    assert_eq!(signals.text_output(src, 10), Some("Player 4"));
    drop(link);
    worker.join().unwrap().unwrap();
}

fn device(id: u8, title: Option<&str>, master: bool) -> prodjlink_rs::CdjDeviceInfo {
    prodjlink_rs::CdjDeviceInfo {
        device_id: id,
        name: format!("CDJ {id}"),
        ip: std::net::Ipv4Addr::new(192, 0, 2, id).into(),
        track_loaded: true,
        is_playing: true,
        is_looping: false,
        is_master: master,
        is_on_air: true,
        bpm: Some(120.),
        track_title: title.map(str::to_owned),
        track_artist: title.map(|_| "歌手".to_owned()),
    }
}

#[test]
fn metadata_routes_selected_deck_to_text_and_clears_pending_or_disabled_titles() {
    let mut params = vec![1., 0.];
    ProDjLinkNode.migrate_parameters(&mut params);
    assert_eq!(params, vec![1., 0., 0.]);
    let mut nodes = registry();
    nodes.register(ProDjLinkNode).unwrap();
    let mut graph = Graph::default();
    let src = graph.add("ProDjLink", &nodes).unwrap();
    let text = graph.add("Text", &nodes).unwrap();
    graph
        .connect(Connection {
            from: src,
            output: 11,
            to: text,
            input: 0,
        })
        .unwrap();
    let mut signals = SignalEngine::default();
    signals.rebuild(&graph, &nodes).unwrap();
    let library = Arc::new(Mutex::new(Arc::new(metadata::Library::from_devices(
        vec![
            device(1, Some("一曲目"), false),
            device(2, Some("二曲目"), true),
        ],
        String::new(),
    ))));
    let mut link = Link {
        feed: Some(Arc::new(Mutex::new(Ok(Beats::default())))),
        library: Some(library.clone()),
        ..Default::default()
    };
    for (source, expected, player) in [(0., "二曲目", 2.), (1., "一曲目", 1.), (7., "二曲目", 2.)]
    {
        link.update(&[1., source, 1.]);
        link.poll(src, &mut signals.events);
        signals.tick(0.);
        assert_eq!(signals.text_output(text, 1), Some(expected));
        assert_eq!(signals.text_output(src, 12), Some("歌手"));
        assert_eq!(signals.output(src, 14), Some(player));
        assert_eq!(signals.output(src, 15), Some(1.));
    }
    *library.lock().unwrap() = Arc::new(metadata::Library::from_devices(
        vec![device(2, None, true)],
        String::new(),
    ));
    link.poll(src, &mut signals.events);
    signals.tick(0.);
    assert_eq!(signals.text_output(text, 1), Some(""));
    assert_eq!(signals.output(src, 15), Some(0.));
    *library.lock().unwrap() = Arc::new(metadata::Library::from_devices(
        vec![device(2, Some("三曲目"), true)],
        String::new(),
    ));
    link.poll(src, &mut signals.events);
    signals.tick(0.);
    assert_eq!(signals.text_output(text, 1), Some("三曲目"));
    link.update(&[1., 7., 0.]);
    link.poll(src, &mut signals.events);
    signals.tick(0.);
    assert_eq!(signals.text_output(text, 1), Some(""));
    assert!(link.library.is_none());
}
