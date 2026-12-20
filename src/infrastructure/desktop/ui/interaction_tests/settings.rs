use super::*;

#[gpui::test]
fn preview_rate_menus_apply_independently_and_survive_reopening(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    cx.simulate_keystrokes("cmd-,");
    let video = center(cx, "settings-tab-1");
    cx.simulate_click(video, Modifiers::none());
    let position = center(cx, "setting-frame_rate");
    cx.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-600.0))),
        modifiers: Modifiers::none(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    let program = center(cx, "setting-program_preview_rate");
    cx.simulate_click(program, Modifiers::none());
    let follow = center(cx, "settings-choice-program_preview_rate-0");
    cx.simulate_click(follow, Modifiers::none());
    assert_eq!(
        cx.read(|cx| view
            .read(cx)
            .settings
            .as_ref()
            .unwrap()
            .value("program_preview_rate", cx)),
        "",
        "Follow render rate must be selectable"
    );
    let nodes = center(cx, "setting-node_preview_rate");
    cx.simulate_click(nodes, Modifiers::none());
    let position = center(cx, "settings-choice-node_preview_rate-0");
    cx.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-200.0))),
        modifiers: Modifiers::none(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    let rate = center(cx, "settings-choice-node_preview_rate-6");
    cx.simulate_click(rate, Modifiers::none());
    assert_eq!(
        cx.read(|cx| view
            .read(cx)
            .settings
            .as_ref()
            .unwrap()
            .value("node_preview_rate", cx)),
        "60",
        "Numeric preview limits must be selectable"
    );
    let apply = center(cx, "apply-settings");
    cx.simulate_click(apply, Modifiers::none());
    let video = cx.read(|cx| view.read(cx).session().preferences().video.clone());
    assert_eq!(video.previews.program, None);
    assert_eq!(video.previews.nodes, Some(60));
    assert_eq!(
        video.frame_rate, 60,
        "preview edits must not change the render rate"
    );
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("cmd-,");
    assert_eq!(
        cx.read(|cx| view
            .read(cx)
            .settings
            .as_ref()
            .unwrap()
            .value("program_preview_rate", cx)),
        ""
    );
    assert_eq!(
        cx.read(|cx| view
            .read(cx)
            .settings
            .as_ref()
            .unwrap()
            .value("node_preview_rate", cx)),
        "60"
    );
}

#[gpui::test]
fn settings_shortcut_edits_cancel_apply_and_dropdown_escape(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    cx.simulate_keystrokes("cmd-,");
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).settings.is_some()));
    let device = center(cx, "setting-device");
    cx.simulate_click(device, Modifiers::none());
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).settings.as_ref().unwrap().menu_open()));
    cx.simulate_keystrokes("escape");
    assert!(cx.read(|cx| view.read(cx).settings.is_some()));
    assert!(!cx.read(|cx| view.read(cx).settings.as_ref().unwrap().menu_open()));
    let tab = center(cx, "settings-tab-2");
    cx.simulate_click(tab, Modifiers::none());
    let name = center(cx, "settings-input-name");
    cx.simulate_click(name, Modifiers::none());
    cx.refresh().unwrap();
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("Cancelled.vjay.json");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).settings.is_none()));
    assert_eq!(
        cx.read(|cx| view
            .read(cx)
            .session()
            .preferences()
            .default_project_name
            .clone()),
        "Untitled.vjay.json"
    );
    cx.simulate_keystrokes("cmd-,");
    let tab = center(cx, "settings-tab-2");
    cx.simulate_click(tab, Modifiers::none());
    let name = center(cx, "settings-input-name");
    cx.simulate_click(name, Modifiers::none());
    cx.refresh().unwrap();
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("Live Set.vjay.json");
    assert_eq!(
        cx.read(|cx| view.read(cx).settings.as_ref().unwrap().value("name", cx)),
        "Live Set.vjay.json"
    );
    let apply = center(cx, "apply-settings");
    cx.simulate_click(apply, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(
        cx.read(|cx| view
            .read(cx)
            .session()
            .preferences()
            .default_project_name
            .clone()),
        "Live Set.vjay.json",
        "{}",
        cx.read(|cx| view.read(cx).settings.as_ref().unwrap().error.clone())
    );
    assert_eq!(
        cx.read(|cx| view.read(cx).session().project().graph.nodes().len()),
        5
    );
}

#[gpui::test]
fn icon_tooltips_follow_lock_state_and_general_settings(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.), px(940.)));
    let hover = |cx: &mut VisualTestContext| {
        let at = center(cx, "lock-controls");
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(400));
        cx.refresh().unwrap();
        cx.run_until_parked();
    };
    hover(cx);
    assert!(cx.debug_bounds("hint-Lock controls").is_some());
    let at = center(cx, "lock-controls");
    cx.simulate_click(at, Modifiers::none());
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    hover(cx);
    assert!(cx.debug_bounds("hint-Unlock controls").is_some());
    let extent = cx.read(|cx| view.read(cx).session().extent());
    cx.simulate_keystrokes("cmd-,");
    for selector in [
        "settings-tab-2",
        "setting-icon_tooltips",
        "settings-choice-icon_tooltips-1",
        "apply-settings",
    ] {
        let at = center(cx, selector);
        cx.simulate_click(at, Modifiers::none());
    }
    cx.simulate_keystrokes("escape");
    cx.read(|cx| {
        let session = view.read(cx).session();
        assert!(!session.preferences().icon_tooltips);
        assert_eq!(extent, session.extent());
    });
    hover(cx);
    assert!(cx.debug_bounds("hint-Unlock controls").is_none());
}

#[gpui::test]
fn missing_tools_open_dependency_settings_and_save_detection_mode(cx: &mut TestAppContext) {
    use vjay_application::dependencies::{DependencyResolver, DependencySettings};
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut session = Session::new(
            Box::new(builtin_registry()),
            &Runtime,
            Box::new(JsonProjectStore::new(
                "/tmp/vjay-ui-test-unused.json".into(),
            )),
            Extent::new(960, 540).unwrap(),
        )
        .unwrap();
        let tools = std::sync::Arc::new(crate::media::dependencies::MediaTools {
            project: Default::default(),
            overrides: [None, None, Some("/absent/vjay-test-missing".into()), None],
        });
        let report = tools.resolve(&DependencySettings::default());
        session.set_dependencies(tools, report);
        Editor::new(Ok((session, None, None)), window, cx, false)
    });
    cx.simulate_resize(size(px(1440.), px(940.)));
    for id in [
        "review-dependencies",
        "tool-auto",
        "check-tools",
        "apply-settings",
    ] {
        let at = center(cx, id);
        cx.simulate_click(at, Modifiers::none());
    }
    assert!(cx.read(|cx| view.read(cx).dependency_notice.is_none()));
    assert!(!cx.read(|cx| view.read(cx).session().preferences().dependencies.automatic));
    center(cx, "browse-yt-dlp");
}
