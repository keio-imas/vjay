use super::*;
#[gpui::test]
fn modifier_wheel_zooms_at_cursor_and_preserves_drag_and_socket_hitboxes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    let anchor = center(cx, "header-0");
    let world = cx.read(|cx| view.read(cx).world_pointer(position(anchor)).unwrap());
    cx.simulate_event(ScrollEvent {
        position: anchor,
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(2.0_f32.ln() / 0.002))),
        modifiers: Modifiers {
            platform: true,
            ..Default::default()
        },
        ..Default::default()
    });
    cx.refresh().unwrap();
    cx.run_until_parked();
    cx.read(|cx| {
        let e = view.read(cx);
        let after = e.world_pointer(position(anchor)).unwrap();
        assert!((after.x - world.x).abs() < 0.01 && (after.y - world.y).abs() < 0.01);
        assert!((e.zoom - 2.0).abs() < 0.001);
        assert_eq!(e.session().project().workspace.patch_zoom, e.zoom);
    });
    let width = f32::from(cx.debug_bounds("header-0").unwrap().size.width);
    assert!((width - 398.0).abs() < 3.0);
    // Zoom back out so all original sockets remain in the viewport.
    cx.simulate_event(ScrollEvent {
        position: anchor,
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(0.25_f32.ln() / 0.002))),
        modifiers: Modifiers {
            control: true,
            ..Default::default()
        },
        ..Default::default()
    });
    cx.refresh().unwrap();
    cx.run_until_parked();
    let header = center(cx, "header-0");
    let before = cx.read(|cx| {
        view.read(cx)
            .session()
            .project()
            .positions
            .iter()
            .find(|p| p.node == NodeId(0))
            .unwrap()
            .position
    });
    drag(cx, header, header + point(px(-24.0), px(12.0)));
    cx.read(|cx| {
        let e = view.read(cx);
        let after = e
            .session()
            .project()
            .positions
            .iter()
            .find(|p| p.node == NodeId(0))
            .unwrap()
            .position;
        assert!((after.x - before.x + 48.0).abs() < 0.01);
        assert!((after.y - before.y - 24.0).abs() < 0.01);
    });
    let from = center(cx, "out-0");
    let to = center(cx, "in-3-0");
    drag(cx, from, to);
    assert_eq!(connection(&view, cx, 3, 0).unwrap().from, NodeId(0));
}
#[gpui::test]
fn control_inspector_only_shows_current_binding_and_searches_targets_on_demand(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    view.update(cx, |e, cx| {
        e.selected_control = Some(0);
        cx.notify();
    });
    center(cx, "change-control-binding");
    let before = cx.debug_bounds("current-control-binding").unwrap();
    view.update(cx, |e, cx| {
        for _ in 0..30 {
            e.session_mut()
                .add_node(
                    "LFO",
                    Position {
                        x: 1000.0,
                        y: 1000.0,
                    },
                )
                .unwrap();
        }
        cx.notify();
    });
    let change = center(cx, "change-control-binding");
    assert_eq!(
        cx.debug_bounds("current-control-binding").unwrap().size,
        before.size
    );
    cx.simulate_click(change, Modifiers::none());
    center(cx, "binding-picker");
    cx.simulate_input("lfo");
    cx.refresh().unwrap();
    cx.run_until_parked();
    cx.read(|cx| assert!(view.read(cx).binding_picker.is_some()));
    let candidate = center(cx, "binding-candidate-0");
    cx.simulate_click(candidate, Modifiers::none());
    cx.read(|cx| {
        let e = view.read(cx);
        assert!(e.binding_picker.is_none());
        let c = e
            .session()
            .project()
            .controls
            .iter()
            .find(|c| c.id == 0)
            .unwrap();
        assert_eq!(
            e.session().project().graph.node(c.node).unwrap().type_id,
            "LFO"
        );
    });
}

#[gpui::test]
fn control_canvas_zoom_keeps_cursor_fixed_and_scales_drags(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    let anchor = center(cx, "move-0");
    let before = cx.debug_bounds("move-0").unwrap();
    let patch = layout(&view, cx).patch_zoom;
    for (factor, platform, expected) in [(2.0f32, true, 2.0f32), (0.25, false, 0.5)] {
        cx.simulate_event(ScrollEvent {
            position: anchor,
            delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(factor.ln() / 0.002))),
            modifiers: Modifiers {
                platform,
                control: !platform,
                ..Default::default()
            },
            ..Default::default()
        });
        let after = center(cx, "move-0");
        assert!((layout(&view, cx).control_zoom - expected).abs() < 0.001);
        assert_eq!(layout(&view, cx).patch_zoom, patch);
        assert!(
            f32::from(after.x - anchor.x).abs() < 3.0 && f32::from(after.y - anchor.y).abs() < 3.0,
            "{after:?} {anchor:?}"
        );
        assert!(
            f32::from(cx.debug_bounds("move-0").unwrap().size.width - before.size.width * expected)
                .abs()
                < 4.0
        );
    }
    let pos = |cx: &VisualTestContext| {
        cx.read(|cx| view.read(cx).session().project().controls[0].position)
    };
    let initial = pos(cx);
    drag(cx, anchor, anchor + point(px(15.0), px(10.0)));
    let moved = pos(cx);
    assert!((moved.x - initial.x - 30.0).abs() < 0.1 && (moved.y - initial.y - 20.0).abs() < 0.1);
    for name in [
        "control-grid",
        "control-grid-snap",
        "control-item-snap",
        "control-item-snap",
    ] {
        let at = center(cx, name);
        cx.simulate_click(at, Modifiers::none());
    }
    let settings = layout(&view, cx);
    assert!(settings.control_grid && settings.control_grid_snap && !settings.control_item_snap);
    let at = center(cx, "move-0");
    drag(cx, at, at + point(px(7.), px(9.)));
    let snapped = pos(cx);
    assert_eq!(snapped.x % 8., 0.);
    assert_eq!(snapped.y % 8., 0.);
    let dimensions =
        |cx: &VisualTestContext| cx.read(|cx| view.read(cx).session().project().controls[0].size);
    let before = dimensions(cx);
    let at = center(cx, "resize-0");
    drag(cx, at, at + point(px(16.), px(12.)));
    let after = dimensions(cx);
    assert_eq!(after.x, ((before.x + 32.) / 8.).round() * 8.);
    assert_eq!(after.y, ((before.y + 24.) / 8.).round() * 8.);
    let reset = center(cx, "controls-reset");
    cx.simulate_click(reset, Modifiers::none());
    assert_eq!(layout(&view, cx).control_zoom, 1.0);
}

#[gpui::test]
fn control_canvas_edits_each_deck_url_directly(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1800.0), px(1060.0)));
    view.update(cx, |e, cx| {
        let doc = serde_json::from_str(include_str!("../../../../../sample/anime-club.vjay.json"))
            .unwrap();
        e.session_mut().restore(doc).unwrap();
        e.selection.clear();
        cx.notify();
    });
    for (id, url) in [
        ("property-38", "https://www.youtube.com/watch?v=NgkXmW7qiCE"),
        ("property-39", "https://youtu.be/abcdefghijk"),
    ] {
        let input = center(cx, id);
        cx.simulate_click(input, Modifiers::none());
        cx.run_until_parked();
        assert!(cx.read(|cx| view.read(cx).configuration.is_some()));
        cx.simulate_input(url);
        let apply = center(cx, "apply-configuration");
        cx.simulate_click(apply, Modifiers::none());
        cx.run_until_parked();
        assert!(cx.read(|cx| view.read(cx).configuration.is_none()));
    }
    cx.read(|cx| {
        let graph = &view.read(cx).session().project().graph;
        assert_eq!(
            graph.node(NodeId(102)).unwrap().settings.properties["url"],
            "https://www.youtube.com/watch?v=NgkXmW7qiCE"
        );
        assert_eq!(
            graph.node(NodeId(152)).unwrap().settings.properties["url"],
            "https://youtu.be/abcdefghijk"
        );
    });
}

#[gpui::test]
fn solo_panel_restores_layout_and_escape(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1600.), px(960.)));
    let before = layout(&view, cx);
    for (key, mode) in [
        ("full-Controls", View::Controls),
        ("full-Project", View::Project),
        ("full-Nodes", View::Nodes),
        ("full-Program", View::Program),
    ] {
        let at = center(cx, key);
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(cx.read(|cx| view.read(cx).solo()), Some(mode));
        assert!(!cx.update(|window, _| window.is_fullscreen()));
        assert!(cx.debug_bounds("settings").is_none());
        assert!(cx.read(|cx| view.read(cx).panel_header_hidden(mode)));
        assert_eq!(
            cx.debug_bounds("patch-canvas").is_some(),
            mode == View::Project
        );
        assert_eq!(
            cx.debug_bounds("performance-canvas").is_some(),
            mode == View::Controls
        );
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(cx.read(|cx| view.read(cx).solo()), None);
        assert_eq!(before, layout(&view, cx));
    }
}

#[gpui::test]
fn floating_panel_shares_session_and_redocks(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1600.), px(960.)));
    for (key, full, selector) in [
        ("pop-Controls", "full-Controls", "performance-canvas"),
        ("pop-Nodes", "full-Nodes", "node-results"),
        ("pop-Project", "full-Project", "patch-canvas"),
    ] {
        let at = center(cx, key);
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        let windows = cx.windows();
        assert_eq!(windows.len(), 2);
        let handle = windows
            .into_iter()
            .find(|w| w.root_entity_type_name().ends_with("PanelWindow"))
            .unwrap();
        let mut floating = VisualTestContext::from_window(handle, cx);
        center(&mut floating, selector);
        assert!(cx.debug_bounds(selector).is_none());
        if key == "pop-Controls" {
            let at = center(&mut floating, "lock-controls");
            floating.simulate_click(at, Modifiers::none());
            floating.run_until_parked();
            assert!(cx.read(|cx| view.read(cx).controls_locked));
        }
        let at = center(&mut floating, full);
        floating.simulate_click(at, Modifiers::none());
        floating.run_until_parked();
        assert!(!floating.update(|window, _| window.is_fullscreen()));
        assert_eq!(cx.read(|cx| view.read(cx).solo()), None);
        center(cx, "settings");
        center(&mut floating, selector);
        floating.simulate_keystrokes("escape");
        floating.run_until_parked();
        let at = center(&mut floating, key);
        floating.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        center(cx, selector);
        assert!(cx.read(|cx| view.read(cx).detached.is_empty()));
    }
}

#[gpui::test]
fn control_appearance_roundtrips_and_lock_keeps_performance_controls(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1600.), px(960.)));
    view.update(cx, |this, cx| {
        this.selection.clear();
        this.selected_control = Some(0);
        cx.notify();
    });
    for key in ["toggle-label", "control-color-4", "lock-controls"] {
        let at = center(cx, key);
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    }
    center(cx, "widget-0");
    assert!(cx.debug_bounds("move-0").is_none());
    assert!(cx.debug_bounds("label-0").is_none());
    view.update(cx, |this, _| {
        let json = serde_json::to_string(&this.session().project().document()).unwrap();
        this.session_mut()
            .restore(serde_json::from_str(&json).unwrap())
            .unwrap();
        let binding = &this.session().project().controls[0];
        assert_eq!(binding.color, Some(0xff615c));
        assert!(binding.hide_label);
    });
}

#[gpui::test]
fn panel_and_native_fullscreen_are_independent(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.), px(940.)));
    cx.simulate_keystrokes("f11");
    assert!(cx.update(|w, _| w.is_fullscreen()));
    let at = center(cx, "full-Controls");
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert!(cx.update(|w, _| w.is_fullscreen()));
    assert_eq!(
        cx.debug_bounds("performance-canvas").unwrap().origin.y,
        px(0.)
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.update(|w, _| w.is_fullscreen()));
    assert_eq!(cx.read(|cx| view.read(cx).solo()), None);
    let at = center(cx, "full-Controls");
    cx.simulate_click(at, Modifiers::none());
    cx.simulate_keystrokes("f11");
    cx.run_until_parked();
    assert!(!cx.update(|w, _| w.is_fullscreen()));
    assert_eq!(cx.read(|cx| view.read(cx).solo()), Some(View::Controls));
    cx.simulate_mouse_move(point(px(200.), px(1.)), None, Modifiers::none());
    cx.run_until_parked();
    let at = center(cx, "full-Controls");
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(cx.read(|cx| view.read(cx).solo()), None);
    assert!(!cx.update(|w, _| w.is_fullscreen()));
}

#[gpui::test]
fn anime_club_fits_the_panel_and_transition_menu_changes_style(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.), px(940.)));
    view.update(cx, |e, cx| {
        let doc = serde_json::from_str(include_str!("../../../../../sample/anime-club.vjay.json"))
            .unwrap();
        e.session_mut().restore(doc).unwrap();
        e.selection.clear();
        cx.notify();
    });
    let at = center(cx, "full-Controls");
    cx.simulate_click(at, Modifiers::none());
    let at = center(cx, "choice-231-0");
    let fader = center(cx, "move-0");
    assert!((f32::from(fader.x) - 720.).abs() < 2.);
    cx.simulate_click(at, Modifiers::none());
    let wipe = center(cx, "option-3");
    cx.simulate_click(wipe, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(
        cx.read(|cx| view
            .read(cx)
            .session()
            .project()
            .graph
            .node(vjay_domain::graph::NodeId(231))
            .unwrap()
            .parameters[0]),
        3.
    );
}
