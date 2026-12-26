use crate::platform::SharedPreview;
use gpui::{
    Bounds, Context, Div, ElementId, Entity, ExternalPaths, FocusHandle, FontWeight, KeyDownEvent,
    KeyUpEvent, MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder, PathPromptOptions,
    Pixels, Point, ScrollEvent, SharedString, Stateful, Task, TitlebarOptions, Window,
    WindowBounds, WindowHandle, WindowOptions, canvas, div, point, prelude::*, px, relative, rgb,
    size,
};
use vjay_application::project::Point as Position;
use vjay_application::workspace::WorkspaceLayout;
use vjay_application::{ports::PortResult, session::Session};
use vjay_domain::graph::NodeId;

mod binding_picker;
mod cables;
mod chrome;
mod clipboard;
mod collection;
mod control_display;
mod control_inspector;
mod controls;
mod diagnostics;
mod dropdowns;
mod font_picker;
mod icons;
mod panel_midi;
use icons::Icon;
mod input;
mod input_sources;
mod inspector;
#[cfg(test)]
mod interaction_tests;
mod keyboard;
mod library;
mod lifecycle;
mod midi;
mod node_previews;
mod node_search;
mod osc;
mod output;
mod palette;
mod panels;
mod parameter_drag;
mod project_io;
mod projects;
mod rendering;
mod seek;
mod selection;
mod settings;
mod status;
mod subpatch;
mod uniforms;
mod video_sync;
mod views;
mod widgets;
use cables::{CableGesture, Socket};
use panels::Panel;
use views::View;
mod configuration;
mod insertion;
mod patch;
mod text_field;
mod zoom;

mod theme;
use theme::*;

#[derive(Clone, Copy)]
enum Drag {
    MediaJog(NodeId, Position),
    MediaNudge(NodeId),
    Seek(seek::SeekDrag),
    Nodes,
    Pan(Position, Position),
    ControlPan(Point<Pixels>, Point<Pixels>),
    Control(u64, Position, Position),
    Resize(u64, Position, Position),
    Value(parameter_drag::ValueDrag),
    XY(parameter_drag::XYDrag),
    Panel(Panel, WorkspaceLayout, Position),
}

pub struct Editor {
    dependency_notice: Option<String>,
    settings: Option<settings::Settings>,
    session: Option<Session>,
    preview: Option<SharedPreview>,
    message: String,
    render_error: diagnostics::RenderError,
    selection: selection::NodeSelection,
    marquee: Option<selection::Marquee>,
    node_move: Option<selection::NodeMove>,
    drag: Option<Drag>,
    perform: bool,
    detached: Vec<View>,
    expanded: Vec<View>,
    revealed_header: Option<View>,
    controls_locked: bool,
    pan: Position,
    zoom: f32,
    cable: Option<CableGesture>,
    outputs: Option<std::rc::Rc<dyn crate::platform::OutputFactory>>,
    output_windows: Vec<(NodeId, WindowHandle<output::OutputRoot>)>,
    playback: Option<Task<()>>,
    project_io_busy: bool,
    focus: FocusHandle,
    output_extent: std::rc::Rc<std::cell::Cell<vjay_application::ports::Extent>>,
    osc_page: usize,
    osc_filter: Option<Entity<text_field::TextField>>,
    search: Option<Entity<text_field::TextField>>,
    category: Option<&'static str>,
    category_menu: bool,
    selected_control: Option<u64>,
    pressed_pad: Option<u64>,
    control_menu: bool,
    control_pan: Point<Pixels>,
    control_offset: Point<Pixels>,
    control_fit: f32,
    insert_menu: Option<insertion::InsertMenu>,
    patch_menu: Option<clipboard::PatchMenu>,
    configuration: Option<configuration::Configuration>,
    palette: Option<palette::Palette>,
    font_picker: Option<font_picker::FontPicker>,
    binding_picker: Option<binding_picker::BindingPicker>,
    parameter_menu: Option<dropdowns::ParameterMenu>,
    patch_bounds: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
}

impl Editor {
    fn apply<T>(&mut self, result: PortResult<T>) {
        if let Err(error) = result {
            self.message = error;
        }
    }
    fn session(&self) -> &Session {
        self.session
            .as_ref()
            .expect("only rendered after initialization")
    }
    fn session_mut(&mut self) -> &mut Session {
        self.session
            .as_mut()
            .expect("only edited after initialization")
    }
}

fn button(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_sm()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(ELEVATED)))
        .child(text.into())
}

fn position(point: Point<Pixels>) -> Position {
    Position {
        x: point.x.into(),
        y: point.y.into(),
    }
}
