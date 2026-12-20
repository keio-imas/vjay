use super::*;
use gpui::{AnyElement, App, Element, GlobalElementId, InspectorElementId, LayoutId};

/// Keep GPUI's rem-based text and spacing local to the scrollable control surface.
pub(super) struct Zoomed(pub f32, pub gpui::WeakEntity<Editor>, pub AnyElement);

impl Element for Zoomed {
    type RequestLayoutState = ();
    type PrepaintState = gpui::Hitbox;

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let rem = window.rem_size() * self.0;
        (
            window.with_rem_size(Some(rem), |w| self.2.request_layout(w, cx)),
            (),
        )
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Hitbox {
        let hitbox = window.insert_hitbox(bounds, Default::default());
        let rem = window.rem_size() * self.0;
        window.with_rem_size(Some(rem), |w| {
            self.2.prepaint(w, cx);
        });
        hitbox
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut gpui::Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Capture before nested file lists can consume the modified wheel event.
        let editor = self.1.clone();
        let id = hitbox.id;
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != gpui::DispatchPhase::Capture
                || !id.should_handle_scroll(window)
                || !(event.modifiers.control || event.modifiers.platform)
            {
                return;
            }
            let _ = editor.update(cx, |this, cx| {
                let old = this.session().project().workspace.control_zoom;
                let delta = f32::from(event.delta.pixel_delta(px(20.0)).y);
                let next = (old * (delta * 0.002).exp()).clamp(0.25, 4.0);
                let cursor = event.position - bounds.origin - this.control_offset;
                this.control_pan = cursor - (cursor - this.control_pan) * (next / old);
                this.set_control_zoom(next);
                cx.stop_propagation();
                cx.notify();
            });
        });
        let rem = window.rem_size() * self.0;
        window.with_rem_size(Some(rem), |w| self.2.paint(w, cx));
    }
}
impl Editor {
    pub(super) fn set_control_zoom(&mut self, zoom: f32) {
        let mut layout = self.session().project().workspace;
        if layout.control_zoom != zoom {
            layout.control_zoom = zoom;
            let result = self.session_mut().set_workspace(layout);
            self.apply(result);
        }
    }
}
