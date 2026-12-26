use super::*;
use vjay_application::control_io::ControlEvent;

pub(super) fn handle_fullscreen(
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut gpui::App,
) -> bool {
    if event.keystroke.key != "f11" || event.keystroke.modifiers != gpui::Modifiers::none() {
        return false;
    }
    if !event.is_held {
        window.toggle_fullscreen();
    }
    cx.stop_propagation();
    true
}

impl Editor {
    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if handle_fullscreen(event, window, cx) {
            return;
        }
        if event.keystroke.key == "escape" {
            if let Some(s) = &mut self.settings {
                if s.menu_open() {
                    s.close_menu();
                } else {
                    self.settings = None;
                }
                window.focus(&self.focus, cx);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            if self.configuration.is_none()
                && self.palette.is_none()
                && self.binding_picker.is_none()
                && self.insert_menu.is_none()
                && self.patch_menu.is_none()
                && !self.control_menu
                && !self.category_menu
                && self.parameter_menu.is_none()
                && self.font_picker.is_none()
                && self.drag.is_none()
                && self.cable.is_none()
                && let Some(view) = self.expanded_in(window, cx)
            {
                self.collapse_panel(view);
            }
            self.cable = None;
            self.cancel_gesture();
            self.insert_menu = None;
            self.patch_menu = None;
            self.configuration = None;
            self.control_menu = false;
            self.category_menu = false;
            self.palette = None;
            self.parameter_menu = None;
            self.binding_picker = None;
            self.font_picker = None;
            window.focus(&self.focus, cx);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if event.keystroke.key == ","
            && (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
        {
            self.open_settings(window, cx);
            cx.stop_propagation();
            return;
        }
        if self.settings.is_some() {
            return;
        }
        if self.project_key(event, window, cx) {
            return;
        }
        if self.palette_key(event, window, cx) {
            return;
        }
        if self.insert_key(event, window, cx) {
            return;
        }
        if self.font_search_focused(window, cx)
            || self.binding_search_focused(window, cx)
            || self.text_editing(window, cx)
            || self.configuration.is_some()
        {
            return;
        }
        let single = View::detached(window, cx).or(self.solo());
        let patch_visible = single.map_or(
            !self.perform && !self.detached.contains(&View::Project),
            |view| view == View::Project,
        );
        if patch_visible && event.keystroke.key == "tab" {
            self.open_palette(window, cx);
            cx.stop_propagation();
            return;
        }
        if patch_visible
            && (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
        {
            match event.keystroke.key.as_str() {
                "e" if event.keystroke.modifiers.shift => {
                    self.encapsulate_selection(cx);
                    cx.stop_propagation();
                    return;
                }
                "[" => {
                    self.back_subpatch(cx);
                    cx.stop_propagation();
                    return;
                }
                "c" => {
                    self.copy_patch(cx);
                    cx.stop_propagation();
                    return;
                }
                "v" => {
                    self.paste_patch(None, cx);
                    cx.stop_propagation();
                    return;
                }
                "x" => {
                    if self.copy_patch(cx) {
                        self.delete_selection(cx);
                    } else {
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "d" => {
                    if self.copy_patch(cx) {
                        self.paste_patch(None, cx);
                    } else {
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => (),
            }
        }
        if patch_visible
            && event.keystroke.key == "a"
            && (event.keystroke.modifiers.platform || event.keystroke.modifiers.control)
        {
            self.select_all_nodes();
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if matches!(event.keystroke.key.as_str(), "backspace" | "delete") {
            if (patch_visible && self.selected_control.is_none())
                || (single.is_none_or(|v| v == View::Controls)
                    && !self.controls_locked
                    && self.selected_control.is_some())
            {
                self.delete_selection(cx);
            }
            cx.stop_propagation();
            return;
        }
        self.session_mut().input_event(ControlEvent::Key {
            key: event.keystroke.key.to_lowercase(),
            down: true,
        });
    }
    pub(super) fn delete_selection(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.selected_control.take() {
            self.session_mut().remove_control(id);
        } else if !self.perform || self.detached.contains(&View::Project) {
            let ids: Vec<_> = self.selection.ids.iter().copied().collect();
            match self.session_mut().remove_nodes(&ids) {
                Ok(()) => {
                    self.selection.clear();
                    self.message.clear();
                }
                Err(error) => self.message = error,
            }
        }
        self.cable = None;
        self.finish_gesture();
        self.insert_menu = None;
        self.parameter_menu = None;
        self.patch_menu = None;
        self.palette = None;
        self.binding_picker = None;
        cx.notify();
    }
}
