use super::*;

impl Editor {
    pub(super) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !event.dragging() {
            self.reveal_panel_header(event.position.y, window, cx);
            self.finish_gesture();
            return;
        }
        let pointer = position(event.position);
        if let Some(cable) = self.cable.as_mut() {
            cable.pointer = pointer;
            cx.notify();
            return;
        }
        if self.marquee.is_some() {
            self.update_marquee(pointer);
            cx.notify();
            return;
        }
        let zoom = self.control_scale();
        match self.drag {
            Some(Drag::MediaNudge(_)) => {}
            Some(Drag::MediaSeek(node, left, width)) => {
                let r = self
                    .session_mut()
                    .seek_clip(node, (pointer.x - left) / width.max(1.0));
                self.apply(r);
            }
            Some(Drag::MediaJog(node, mouse)) => {
                let factor = if event.modifiers.shift { 0.0003 } else { 0.003 };
                let result = self
                    .session_mut()
                    .jog_clip(node, f64::from(pointer.x - mouse.x) * factor);
                self.apply(result);
                self.drag = Some(Drag::MediaJog(node, pointer));
            }
            Some(Drag::Nodes) => self.move_selected_nodes(pointer),
            Some(Drag::ControlPan(start, mouse)) => {
                self.control_pan = start + (event.position - mouse);
            }
            Some(Drag::Pan(start, mouse)) => {
                self.pan = Position {
                    x: start.x + (pointer.x - mouse.x) / zoom,
                    y: start.y + (pointer.y - mouse.y) / zoom,
                };
            }
            Some(Drag::Control(id, start, mouse) | Drag::Resize(id, start, mouse)) => {
                let resize = matches!(self.drag, Some(Drag::Resize(..)));
                let next = Position {
                    x: start.x + (pointer.x - mouse.x) / zoom,
                    y: start.y + (pointer.y - mouse.y) / zoom,
                };
                self.layout_control(id, next, resize, event.modifiers.alt);
            }
            Some(Drag::Value(mut drag)) => {
                let value = drag.update(pointer, event.modifiers);
                self.drag = Some(Drag::Value(drag));
                let result = self
                    .session_mut()
                    .set_parameter(drag.node, drag.parameter, value);
                self.apply(result);
            }
            Some(Drag::XY(mut drag)) => {
                let [x, y] = drag.update(pointer, event.modifiers);
                self.drag = Some(Drag::XY(drag));
                let a = self
                    .session_mut()
                    .set_parameter(drag.node, drag.parameter, x);
                self.apply(a);
                let b = self
                    .session_mut()
                    .set_parameter(drag.node, drag.parameter + 1, y);
                self.apply(b);
            }
            Some(Drag::Panel(panel, layout, start)) => {
                self.resize_panel(panel, layout, start, pointer, window)
            }
            None => return,
        }
        cx.notify();
    }
}
