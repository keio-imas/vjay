use super::*;
use vjay_application::workspace::SeekMode;

#[gpui::test]
fn waveform_can_jump_scrub_and_disable_seeking_in_the_locked_panel(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.), px(940.)));
    view.update(cx, |e, cx| {
        let doc = serde_json::from_str(include_str!("../../../../../sample/anime-club.vjay.json"))
            .unwrap();
        let s = e.session_mut();
        s.restore(doc).unwrap();
        s.import_video("/fixtures/a.mov".into(), Some(NodeId(11)))
            .unwrap();
        for _ in 0..3 {
            s.render_at(0.).unwrap();
        }
        e.selection.clear();
        e.controls_locked = true;
        cx.notify();
    });
    let full = center(cx, "full-Controls");
    cx.simulate_click(full, Modifiers::none());
    let middle = center(cx, "waveform-4");
    let width = cx.debug_bounds("waveform-4").unwrap().size.width;
    assert!(width > px(300.));
    let next = middle + point(width * 0.25, px(0.));
    let position = |cx: &mut VisualTestContext| {
        view.update(cx, |e, _| {
            let s = e.session_mut();
            for _ in 0..3 {
                s.render_at(0.).unwrap();
            }
            s.clip_position(NodeId(11)).unwrap().fraction()
        })
    };
    let mode = |cx: &mut VisualTestContext| {
        let at = center(cx, "seek-mode-4");
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        cx.read(|cx| {
            view.read(cx)
                .session()
                .project()
                .controls
                .iter()
                .find(|c| c.id == 4)
                .unwrap()
                .seek
                .unwrap()
                .mode
        })
    };
    let start = position(cx);
    cx.simulate_click(next, Modifiers::none());
    assert!((position(cx) - start).abs() < 0.005);
    drag(cx, middle, next);
    assert!((position(cx) - start - 0.025).abs() < 0.005);
    assert_eq!(mode(cx), SeekMode::Off);
    drag(cx, next, middle);
    assert!((position(cx) - start - 0.025).abs() < 0.005);
    assert_eq!(mode(cx), SeekMode::Absolute);
    cx.simulate_click(middle, Modifiers::none());
    assert!((position(cx) - 0.5).abs() < 0.005);
    let gain = center(cx, "seek-down-4");
    cx.simulate_click(gain, Modifiers::none());
    drag(cx, middle, next);
    assert!((position(cx) - 0.625).abs() < 0.005);
    let fine = Modifiers {
        shift: true,
        ..Modifiers::none()
    };
    cx.simulate_mouse_down(middle, MouseButton::Left, fine);
    cx.simulate_mouse_move(next, MouseButton::Left, fine);
    cx.simulate_mouse_up(next, MouseButton::Left, fine);
    cx.run_until_parked();
    let fine_position = position(cx);
    assert!(
        (fine_position - 0.6375).abs() < 0.005,
        "after fine seek {fine_position}"
    );
    let gain = center(cx, "seek-gain-4");
    cx.simulate_click(gain, Modifiers::none());
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).configuration.is_some()));
}
