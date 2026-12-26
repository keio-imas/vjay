use super::*;
use crate::gpu::presentation::{GpuPresentation, PreviewBounds};
use std::{cell::RefCell, rc::Rc};
use vjay_domain::builtins::ids;

#[derive(Default)]
struct Outputs {
    preview: Rc<RefCell<Preview>>,
}
impl crate::platform::OutputFactory for Outputs {
    fn preview_window(
        &self,
        _: vjay_application::compiler::PreviewHost,
        _: Option<&Window>,
    ) -> PortResult<()> {
        unreachable!()
    }
    fn create(&self, _: &Window, _: NodeId) -> PortResult<SharedPreview> {
        Ok(self.preview.clone())
    }
}

#[derive(Default)]
struct Preview(Option<PreviewBounds>, Vec<(NodeId, PreviewBounds)>);
impl GpuPresentation for Preview {
    fn set_node_regions(
        &mut self,
        id: NodeId,
        b: PreviewBounds,
        regions: &[crate::gpu::presentation::PreviewRegion],
    ) {
        if !regions.is_empty() {
            self.1.push((id, b));
        }
    }

    fn set_bounds(&mut self, bounds: PreviewBounds) {
        self.0 = Some(bounds);
    }
    fn instance(&self) -> &wgpu::Instance {
        unreachable!()
    }
    fn request_adapter(&self) -> PortResult<wgpu::Adapter> {
        unreachable!()
    }
    fn initialize(&mut self, _: &wgpu::Device, _: &wgpu::Adapter) -> PortResult<()> {
        unreachable!()
    }
    fn prepare(&mut self, _: &wgpu::Device, _: &wgpu::TextureView) -> PortResult<()> {
        unreachable!()
    }
    fn encode(&mut self, _: &wgpu::Device, _: &mut wgpu::CommandEncoder) -> PortResult<()> {
        unreachable!()
    }
    fn present(&mut self, _: &wgpu::Queue) {
        unreachable!()
    }
}

fn fullscreen(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.is_fullscreen())
}

#[gpui::test]
fn detach_program_then_toggle_fullscreen_on_the_output(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1600.), px(960.)));
    let outputs = Rc::new(Outputs::default());
    view.update(cx, |this, _| {
        this.outputs = Some(outputs.clone());
        let mut prefs = this.session().preferences().clone();
        prefs.video.fullscreen = true;
        this.session_mut().apply_preferences(prefs).unwrap();
    });

    let pop = center(cx, "pop-Program");
    cx.simulate_click(pop, Modifiers::none());
    let first = cx.read(|cx| view.read(cx).output_windows[0].1);
    let mut program = VisualTestContext::from_window(first.into(), cx);
    assert!(!fullscreen(&mut program));
    program.simulate_scale_factor_change(1.5);
    program.simulate_resize(size(px(1280.), px(720.)));
    program.refresh().unwrap();
    program.run_until_parked();
    let bounds = outputs.preview.borrow().0.unwrap();
    assert_eq!(
        (bounds.width, bounds.height, bounds.scale),
        (1280., 720., 1.5)
    );

    program.simulate_keystrokes("shift-f11");
    assert!(!fullscreen(&mut program));
    program.simulate_keystrokes("f11");
    assert!(fullscreen(&mut program));
    program.simulate_event(KeyDownEvent {
        keystroke: gpui::Keystroke::parse("f11").unwrap(),
        is_held: true,
        prefer_character_input: false,
    });
    assert!(fullscreen(&mut program));
    assert!(!fullscreen(cx));

    let second = view.update(cx, |this, cx| {
        assert!(this.session().preferences().video.fullscreen);
        let id = this
            .session_mut()
            .add_node(ids::OUTPUT, Position { x: 900., y: 0. })
            .unwrap();
        this.open_output_node(id, cx);
        this.output_windows[1].1
    });
    let mut other = VisualTestContext::from_window(second.into(), cx);
    assert!(fullscreen(&mut other));
    program.simulate_keystrokes("f11");
    assert!(!fullscreen(&mut program));
    assert!(fullscreen(&mut other));
    program.simulate_keystrokes("f11");
    cx.simulate_click(pop, Modifiers::none());
    assert!(!fullscreen(&mut program));
    assert!(fullscreen(&mut other));
    assert_eq!(cx.windows().len(), 3);
}

#[gpui::test]
fn full_control_panel_paints_both_preview_surfaces_and_clips_them_when_panned(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(editor);
    cx.simulate_resize(size(px(1600.), px(990.)));
    let preview = Rc::new(RefCell::new(Preview::default()));
    view.update(cx, |e, cx| {
        let doc = serde_json::from_str(include_str!("../../../../../sample/anime-club.vjay.json"))
            .unwrap();
        let s = e.session_mut();
        s.restore(doc).unwrap();
        s.render_at(0.).unwrap();
        e.preview = Some(preview.clone());
        e.controls_locked = true;
        cx.notify();
    });
    let full = center(cx, "full-Controls");
    cx.simulate_click(full, Modifiers::none());
    preview.borrow_mut().1.clear();
    center(cx, "performance-canvas");
    for (node, expected) in [(NodeId(107), 333.), (NodeId(157), 1393.)] {
        let previews = preview.borrow();
        let (_, b) = previews
            .1
            .iter()
            .find(|(id, _)| *id == node)
            .expect("Missing deck surface");
        assert!((b.x + b.width / 2. - expected).abs() < 2.);
        assert!((b.width / b.height - 16. / 9.).abs() < 0.001);
    }
    preview.borrow_mut().1.clear();
    view.update(cx, |e, cx| {
        e.control_pan.x = px(2000.);
        cx.notify();
    });
    center(cx, "performance-canvas");
    assert!(preview.borrow().1.is_empty());
}
