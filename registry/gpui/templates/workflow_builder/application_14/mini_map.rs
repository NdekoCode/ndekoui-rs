use gpui::KeyDownEvent;
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

use super::canvas_frame::{OverlayName, arrow_offset_of};
use super::layout;
use super::layout::FlowLayout;
use super::run::{Run, StepStatus};
use super::use_viewport::Viewport;
use super::viewport::{Size, View};

const MAP_WIDTH: f64 = 168.0;

const MAP_HEIGHT: f64 = 128.0;

fn map_look() -> Look {
    Look::new()
        .relative()
        .cursor_default()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn map_step_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .rounded(px(2.0))
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
}

fn frame_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .ring(px(1.0), theme().primary.opacity(0.6))
        .absolute()
        .top_0()
        .left_0()
        .cursor_grab()
        .rounded(px(3.0))
        .ring_inset()
        .focus_visible(|look| look.ring(px(2.0), theme().primary))
        .active(|look| look.cursor_grabbing())
}

#[derive(Clone, Copy)]
struct Drag {
    start_x: f64,
    start_y: f64,
    view: View,
}

fn tone_of(is_selected: bool, status: Option<StepStatus>) -> Look {
    if is_selected {
        return Look::new().bg(theme().primary);
    }
    if status == Some(StepStatus::Skipped) {
        return Look::new().bg(theme().foreground.opacity(0.1));
    }
    let is_running = status == Some(StepStatus::Running);
    let is_retrying = status == Some(StepStatus::Retrying);
    let is_at_work = is_running || is_retrying;
    if is_at_work {
        return Look::new().bg(theme().primary.opacity(0.6));
    }
    Look::new().bg(theme().foreground.opacity(0.25))
}

fn scale_of(layout: &FlowLayout) -> f64 {
    let scale_across = MAP_WIDTH / layout.width;
    let scale_down = MAP_HEIGHT / layout.height;
    scale_across.min(scale_down)
}

fn map_style_of(layout: &FlowLayout, scale: f64) -> Look {
    let width = layout.width * scale;
    let height = layout.height * scale;
    Look::new().w(px(width as f32)).h(px(height as f32))
}

fn status_in(run: &Run, id: &str) -> Option<StepStatus> {
    let step_run = run.steps.get(id)?;
    Some(step_run.status)
}

fn is_selected_id(selected_id: Option<&str>, id: &str) -> bool {
    selected_id == Some(id)
}

/// The part of the flow in view, once the canvas is placed.
fn frame_place_of(view: View, size: Size, scale: f64) -> Look {
    let ratio = scale / view.zoom;
    let left = -view.x * ratio;
    let top = -view.y * ratio;
    let width = size.width * ratio;
    let height = size.height * ratio;
    Look::new()
        .translate(px(left as f32), px(top as f32))
        .w(px(width as f32))
        .h(px(height as f32))
}

struct MapStep {
    key: Key,
    entry: layout::Box,
    scale: f64,
    tone: Look,
}

component!(MapStep);

impl MapStep {
    #[track_caller]
    pub fn new(entry: layout::Box) -> Self {
        Self {
            key: Key::here(),
            entry,
            scale: 0.0,
            tone: Look::new(),
        }
    }

    pub fn scale(mut self, scale: f64) -> Self {
        self.scale = scale;
        self
    }

    pub fn tone(mut self, tone: Look) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for MapStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entry, scale, tone, ..
        } = self;

        let left = entry.x * scale;
        let top = entry.y * scale;
        let width = entry.width * scale;
        let height = entry.height * scale;
        let style = Look::new()
            .translate(px(left as f32), px(top as f32))
            .w(px(width as f32))
            .h(px(height as f32));
        let look = cn([map_step_look(), tone]);
        div().look(cn([style, look]))
    }
}

pub struct MiniMap {
    key: Key,
    layout: FlowLayout,
    viewport: Viewport,
    run: Run,
    selected_id: Option<String>,
    look: Option<Look>,
}

component!(MiniMap);

#[allow(dead_code)]
impl MiniMap {
    #[track_caller]
    pub fn new(layout: FlowLayout, viewport: Viewport, run: Run) -> Self {
        Self {
            key: Key::here(),
            layout,
            viewport,
            run,
            selected_id: None,
            look: None,
        }
    }

    pub fn selected_id(mut self, selected_id: impl Into<String>) -> Self {
        self.selected_id = Some(selected_id.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for MiniMap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            layout,
            viewport,
            run,
            selected_id,
            look,
            ..
        } = self;

        let store = viewport.store;
        let drag = use_hook(window, cx, || CopyValue::new(None::<Drag>));
        let scale = scale_of(&layout);
        let map_style = map_style_of(&layout, scale);
        let frame_place = frame_place_of(store.get(), viewport.frame_size(), scale);
        let caller_look = look.unwrap_or_default();
        let own_map_look = cn([map_look(), caller_look]);
        let selected = selected_id.as_deref();
        let steps = layout.boxes.iter().map(|entry| {
            let is_selected = is_selected_id(selected, &entry.id);
            let status = status_in(&run, &entry.id);
            let tone = tone_of(is_selected, status);
            MapStep::new(entry.clone())
                .key(entry.id.clone())
                .scale(scale)
                .tone(tone)
                .into_any_element()
        });
        let start_drag = move |event: PointerEvent| {
            let point = event.client_coordinates();
            drag.set(Some(Drag {
                start_x: point.x,
                start_y: point.y,
                view: store.rest(),
            }));
        };
        let drag_frame = move |event: PointerEvent| {
            let Some(current) = drag.get() else {
                return;
            };
            let ratio = current.view.zoom / scale;
            let point = event.client_coordinates();
            let offset_x = (point.x - current.start_x) * ratio;
            let offset_y = (point.y - current.start_y) * ratio;
            viewport.show(View {
                x: current.view.x - offset_x,
                y: current.view.y - offset_y,
                zoom: current.view.zoom,
            });
        };
        let pan_from_keys = move |event: KeyDownEvent| {
            let key = html::key_of(&event).to_string();
            let Some(offset) = arrow_offset_of(&key) else {
                return;
            };
            prevent_default();
            viewport.pan_by(offset.x, offset.y);
        };
        html::tag()
            .look(own_map_look)
            .on_pointer_down(|_| stop_propagation())
            .child(viewport.overlay_probe(OverlayName::Map).probe())
            .child(
                div()
                    .look(cn([Look::new().relative().overflow_hidden(), map_style]))
                    .children(steps)
                    .child(
                        html::button()
                            .look(cn([frame_look(), frame_place]))
                            .aria_label(
                                "The part of the flow in view. Drag it, or use the arrow keys, to move the canvas",
                            )
                            .captures_pointer(true)
                            .on_pointer_down(start_drag)
                            .on_pointer_move(drag_frame)
                            .on_pointer_up(move |_| drag.set(None))
                            .on_key_down(pan_from_keys),
                    ),
            )
    }
}
