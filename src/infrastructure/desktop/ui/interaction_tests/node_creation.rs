use super::*;

#[gpui::test]
fn browser_and_palette_create_nodes_in_the_visible_center_after_pan_and_zoom(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    center(cx, "patch-canvas");
    for (zoom, header_selector) in [(0.45, "header-5"), (1.5, "header-6")] {
        view.update(cx, |this, cx| {
            this.pan = Position {
                x: -1800.0,
                y: 1200.0,
            };
            this.zoom = zoom;
            this.create_node("Slider");
            cx.notify();
        });
        cx.refresh().unwrap();
        let bounds = cx.read(|cx| {
            let editor = view.read(cx);
            let node = editor.session().project().graph.nodes().last().unwrap();
            let at = editor
                .session()
                .project()
                .positions
                .iter()
                .find(|p| p.node == node.id)
                .unwrap()
                .position;
            let bounds = editor.patch_bounds.get().unwrap();
            assert!(
                (at.x * zoom + editor.pan.x + patch::NODE_WIDTH * zoom * 0.5
                    - f32::from(bounds.size.width) * 0.5)
                    .abs()
                    < 0.1
            );
            assert!(
                (at.y * zoom + editor.pan.y + editor.node_height(node) * zoom * 0.5
                    - f32::from(bounds.size.height) * 0.5)
                    .abs()
                    < 0.1
            );
            bounds
        });
        let header = cx.debug_bounds(header_selector).unwrap();
        assert!(
            bounds.contains(&header.center()),
            "new node header must be visible"
        );
    }
    let cursor = center(cx, "patch-canvas") + point(px(-90.0), px(-60.0));
    cx.simulate_mouse_move(cursor, None, Modifiers::none());
    cx.simulate_keystrokes("tab");
    cx.simulate_input(" samplehold ");
    cx.simulate_keystrokes("enter");
    cx.refresh().unwrap();
    let bounds = cx.read(|cx| {
        let editor = view.read(cx);
        let node = editor.session().project().graph.nodes().last().unwrap();
        assert_eq!(node.type_id, "SampleHold");
        editor.patch_bounds.get().unwrap()
    });
    let header = cx.debug_bounds("header-7").unwrap();
    assert!((f32::from(header.center().x) - f32::from(bounds.center().x)).abs() < 0.1);
}

#[gpui::test]
fn browser_query_searches_across_the_previous_category_and_recognizes_internal_names(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    view.update(cx, |this, cx| {
        this.category = Some("Math");
        cx.notify();
    });
    let field = center(cx, "node-search-field");
    cx.simulate_click(field, Modifiers::none());
    cx.simulate_input(" samplehold ");
    let result = center(cx, "browser-SampleHold");
    assert!(cx.read(|cx| view.read(cx).category.is_none()));
    cx.simulate_click(result, Modifiers::none());
    cx.read(|cx| {
        assert_eq!(
            view.read(cx)
                .session()
                .project()
                .graph
                .nodes()
                .last()
                .unwrap()
                .type_id,
            "SampleHold"
        )
    });
}

#[gpui::test]
fn connection_insert_supports_search_backspace_and_enter_without_deleting_nodes(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1440.0), px(940.0)));
    view.update(cx, |this, cx| {
        this.session_mut()
            .move_node(NodeId(0), Position { x: 20.0, y: 40.0 });
        this.session_mut()
            .move_node(NodeId(2), Position { x: 420.0, y: 60.0 });
        this.selection.only(NodeId(2));
        cx.notify();
    });
    let a = center(cx, "out-0");
    let b = center(cx, "in-2-0");
    let at = point((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    center(cx, "insert-menu");
    cx.simulate_input("transformx");
    cx.simulate_keystrokes("backspace");
    cx.read(|cx| {
        let e = view.read(cx);
        assert_eq!(
            e.insert_menu.as_ref().unwrap().search.read(cx).text,
            "transform"
        );
        assert_eq!(e.session().project().graph.nodes().len(), 5);
    });
    cx.simulate_keystrokes("enter");
    cx.read(|cx| {
        let e = view.read(cx);
        assert!(e.insert_menu.is_none());
        assert_eq!(
            e.session().project().graph.nodes().last().unwrap().type_id,
            "Transform"
        );
        assert_eq!(e.session().project().graph.connection_count(), 5);
    });
}
