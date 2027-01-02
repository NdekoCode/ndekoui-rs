use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::prelude::*;

use super::data::{PAGE_HEIGHT, PAGE_WIDTH};
use super::dom::{has_shift, is_main_press, place_inside, place_of};
use super::model::{CORNERS, Corner, Guides, Kind, Shape, Studio, Tool};
use super::shape_view::{ShapeView, box_look_of};
use super::store::{Store, act};

const HANDLE_PX: f32 = 9.0;

const REACH_PX: f64 = 13.0;

const LINE_PX: f32 = 1.5;

fn press_canvas(store: Store, key: &str, has_shift: bool) -> bool {
    let mut step = 1.0;
    if has_shift {
        step = 10.0;
    }
    match key {
        "ArrowLeft" => act(store, |studio| studio.nudge(-step, 0.0)),
        "ArrowRight" => act(store, |studio| studio.nudge(step, 0.0)),
        "ArrowUp" => act(store, |studio| studio.nudge(0.0, -step)),
        "ArrowDown" => act(store, |studio| studio.nudge(0.0, step)),
        "Escape" => act(store, |studio| studio.step_back()),
        _ => return false,
    }
    true
}

fn page_cursor_of(tool: Tool) -> Look {
    match tool {
        Tool::Select => Look::new().bg(theme().card).shadow_css(&[BoxShadow::new(
            px(0.0),
            px(1.0),
            black().opacity(0.12),
        )
        .blur_radius(px(3.0))]),
        Tool::Draw(_) => Look::new()
            .bg(theme().card)
            .cursor_crosshair()
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.12)).blur_radius(px(3.0))
            ]),
    }
}

fn shape_cursor_of(is_drawing: bool, is_locked: bool) -> Look {
    let is_movable = !is_drawing && !is_locked;
    if is_movable {
        return Look::new().cursor_move();
    }
    Look::new()
}

/// What stands under the pointer, from the front to the back.
enum Hit {
    Corner(u32, Corner),
    Shape(u32),
    Page,
}

fn is_near_corner(shape: &Shape, corner: Corner, place: (f64, f64), reach: f64) -> bool {
    let (corner_x, corner_y) = corner.place(shape);
    let (x, y) = place;
    let distance = f64::hypot(x - corner_x, y - corner_y);
    distance <= reach
}

fn is_in_box(across: f64, down: f64) -> bool {
    let is_across = (0.0..=1.0).contains(&across);
    let is_down = (0.0..=1.0).contains(&down);
    is_across && is_down
}

fn is_inside(shape: &Shape, place: (f64, f64)) -> bool {
    let (x, y) = place;
    let across = (x - shape.x) / shape.width;
    let down = (y - shape.y) / shape.height;
    let from_middle = (across - 0.5).abs();
    match shape.kind {
        Kind::Rectangle | Kind::Text => is_in_box(across, down),
        Kind::Ellipse => f64::hypot(from_middle, down - 0.5) <= 0.5,
        Kind::Triangle => is_in_box(across, down) && from_middle <= down / 2.0,
    }
}

fn resized_of(studio: &Studio) -> Option<&Shape> {
    let shape = studio.only_selected()?;
    let is_free = !shape.is_locked && !shape.is_hidden;
    is_free.then_some(shape)
}

fn hit_of(studio: &Studio, place: (f64, f64)) -> Hit {
    if let Some(shape) = resized_of(studio) {
        let reach = REACH_PX / studio.zoom;
        let mut corners = CORNERS.into_iter();
        let held = corners.find(|corner| is_near_corner(shape, *corner, place, reach));
        if let Some(corner) = held {
            return Hit::Corner(shape.id, corner);
        }
    }
    let is_drawing = studio.tool != Tool::Select;
    if is_drawing {
        return Hit::Page;
    }
    let is_pressed = |shape: &&Shape| {
        let is_free = !shape.is_locked && !shape.is_hidden;
        is_free && is_inside(shape, place)
    };
    let front = studio.shapes.iter().rev().find(is_pressed);
    front.map_or(Hit::Page, |shape| Hit::Shape(shape.id))
}

fn press_place(store: Store, event: &PointerEvent) {
    if !is_main_press(event) {
        return;
    }
    let (inside_x, inside_y) = place_inside(event);
    let (x, y) = place_of(event);
    let adds = has_shift(event);
    act(store, |studio| {
        let page_x = inside_x / studio.zoom;
        let page_y = inside_y / studio.zoom;
        match hit_of(studio, (page_x, page_y)) {
            Hit::Corner(id, corner) => studio.press_corner(id, corner, x, y),
            Hit::Shape(id) => studio.press_shape(id, adds, x, y),
            Hit::Page => studio.press_page(page_x, page_y, x, y),
        }
    });
}

fn outline(shape: &Shape, zoom: f64) -> impl IntoElement {
    let line = Look::new()
        .absolute()
        .inset(px(-LINE_PX / 2.0))
        .border(px(LINE_PX))
        .border_color(theme().primary);
    div()
        .look(cn([
            box_look_of(shape, zoom),
            Look::new().pointer_events_none(),
        ]))
        .child(div().look(line))
}

/// A corner to pull: a small square inside a wider round reach.
fn handle(shape: &Shape, corner: Corner, zoom: f64) -> impl IntoElement {
    let (x, y) = corner.place(shape);
    let left = x * zoom - REACH_PX;
    let top = y * zoom - REACH_PX;
    let reach = Look::new()
        .absolute()
        .left(px(left as f32))
        .top(px(top as f32))
        .size(px(REACH_PX as f32 * 2.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center();
    let square = Look::new()
        .size(px(HANDLE_PX + LINE_PX))
        .rounded(px(2.0))
        .border(px(LINE_PX))
        .border_color(theme().primary)
        .bg(theme().card);
    div()
        .id(format!("{corner:?}"))
        .look(cn([reach, corner.cursor()]))
        .child(div().look(square))
}

fn guide_look() -> Look {
    Look::new()
        .absolute()
        .pointer_events_none()
        .bg(theme().series_5)
}

fn guide_lines(guides: Guides, zoom: f64) -> Vec<AnyElement> {
    let upright = guides.x.map(|x| {
        let left = px((x * zoom) as f32 - 0.5);
        guide_look().left(left).top_0().bottom_0().w_px()
    });
    let level = guides.y.map(|y| {
        let top = px((y * zoom) as f32 - 0.5);
        guide_look().top(top).left_0().right_0().h_px()
    });
    let looks = upright.into_iter().chain(level);
    looks
        .map(|look| div().look(look).into_any_element())
        .collect()
}

pub struct Canvas {
    key: Key,
    store: Store,
}

component!(Canvas);

#[allow(dead_code)]
impl Canvas {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Canvas {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let measured = use_measured_size(window, cx);
        let is_fitted = use_memo(window, cx, {
            let store = store.clone();
            move || store.read().is_fitted
        });
        use_effect(window, cx, {
            let store = store.clone();
            move || {
                let size = measured.size();
                if !is_fitted() {
                    return;
                }
                if let Some(size) = size {
                    act(store, |studio| studio.fit(size.width, size.height));
                }
            }
        });

        let studio = store.read();
        let zoom = studio.zoom;
        let is_drawing = studio.tool != Tool::Select;
        let shown = studio.shapes.iter().filter(|shape| !shape.is_hidden);
        let shown: Vec<Shape> = shown.cloned().collect();
        let chosen = shown.iter().filter(|shape| studio.is_selected(shape.id));
        let chosen: Vec<Shape> = chosen.cloned().collect();
        let resized = resized_of(&studio).cloned();
        let guides = guide_lines(studio.guides, zoom);
        let shapes = shown.iter().map(|shape| {
            let cursor = shape_cursor_of(is_drawing, shape.is_locked);
            div()
                .id(shape.id.to_string())
                .look(cn([box_look_of(shape, zoom), cursor]))
                .child(ShapeView::new(shape.clone(), zoom))
        });
        let outlines = chosen.iter().map(|shape| outline(shape, zoom));
        let handles = resized.into_iter().flat_map(|shape| {
            CORNERS.map(|corner| handle(&shape, corner, zoom).into_any_element())
        });
        let press_page = move |event: PointerEvent| press_place(store, &event);
        let move_pointer = {
            let store = store.clone();
            move |event: PointerEvent| {
                if !store.peek().is_dragging() {
                    return;
                }
                let (x, y) = place_of(&event);
                act(store, |studio| studio.drag_to(x, y));
            }
        };
        let press_key = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                let is_placing =
                    html::key_of(&event) == WebKey::Enter && store.peek().tool != Tool::Select;
                if is_placing {
                    prevent_default();
                    act(store, |studio| studio.place_in_centre());
                    return;
                }
                let has_shift = event.keystroke.modifiers.shift;
                if press_canvas(store, &html::key_of(&event).to_string(), has_shift) {
                    prevent_default();
                }
            }
        };
        html::tag()
            .look(
                Look::new()
                    .min_h_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_start()
                    .overflow_scroll()
                    .focus_visible(|look| {
                        look.ring(px(3.0), theme().ring.opacity(0.4)).ring_inset()
                    }),
            )
            .role(Role::Group)
            .aria_label(
                "Canvas. Pick a shape, then press Enter to place it. Arrow keys move the selection.",
            )
            .tabindex(0)
            .data("studio-canvas", true)
            .on_key_down(press_key)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex_grow(1.0)
                            .flex_shrink_0()
                            .w_fit()
                            .min_w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .p_6()
                            .pb_20(),
                    )
                    .child(
                        html::tag()
                            .look(
                                cn([
                                    page_cursor_of(studio.tool),
                                    Look::new()
                                        .relative()
                                        .flex_shrink_0()
                                        .overflow_hidden()
                                        .w(px((PAGE_WIDTH * zoom) as f32))
                                        .h(px((PAGE_HEIGHT * zoom) as f32)),
                                ]),
                            )
                            .captures_pointer(true)
                            .on_pointer_down(press_page)
                            .on_pointer_move(move_pointer)
                            .on_pointer_up({
                                let store = store.clone();
                                move |_| act(store, |studio| studio.release())
                            })
                            .on_pointer_cancel({
                                let store = store.clone();
                                move |_| act(store, |studio| studio.cancel_drag())
                            })
                            .children(shapes)
                            .children(guides)
                            .children(outlines)
                            .children(handles),
                    ),
            )
            .child(measured.probe())
    }
}
