use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_measured_size;

use super::data::{PAGE_HEIGHT, PAGE_WIDTH};
use super::dom::{capture_pointer, has_shift, is_main_press, place_inside, place_of};
use super::model::{CORNERS, Corner, Shape, Tool};
use super::shape_view::ShapeView;
use super::store::{Store, act};

const HANDLE_PX: f64 = 9.0;

const REACH_PX: f64 = 13.0;

const LINE: &str =
    "stroke:var(--primary);stroke-width:1.5;fill:none;vector-effect:non-scaling-stroke";

const HANDLE: &str =
    "stroke:var(--primary);stroke-width:1.5;fill:var(--card);vector-effect:non-scaling-stroke";

const GUIDE: &str = "stroke:var(--series-5);stroke-width:1;vector-effect:non-scaling-stroke";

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

fn page_cursor_of(tool: Tool) -> &'static str {
    match tool {
        Tool::Select => "bg-card touch-none shadow-[0_1px_3px_rgb(0_0_0/0.12)]",
        Tool::Draw(_) => "bg-card touch-none cursor-crosshair shadow-[0_1px_3px_rgb(0_0_0/0.12)]",
    }
}

fn shape_look_of(is_drawing: bool, is_locked: bool) -> &'static str {
    match (is_drawing, is_locked) {
        (false, false) => "cursor-move",
        _ => "pointer-events-none",
    }
}

#[component]
fn ShapeItem(store: Store, shape: Shape, is_drawing: bool) -> Element {
    let id = shape.id;
    let look = shape_look_of(is_drawing, shape.is_locked);
    let press = move |event: PointerEvent| {
        if !is_main_press(&event) {
            return;
        }
        event.stop_propagation();
        let (x, y) = place_of(&event);
        let adds = has_shift(&event);
        act(store, |studio| studio.press_shape(id, adds, x, y));
        capture_pointer(&event);
    };
    rsx! {
        g { class: look, onpointerdown: press,
            ShapeView { shape }
        }
    }
}

#[component]
fn Outline(shape: Shape) -> Element {
    rsx! {
        rect {
            x: "{shape.x}",
            y: "{shape.y}",
            width: "{shape.width}",
            height: "{shape.height}",
            class: "pointer-events-none",
            style: LINE,
        }
    }
}

#[component]
fn Handle(store: Store, shape: Shape, corner: Corner, zoom: f64) -> Element {
    let id = shape.id;
    let (x, y) = corner.place(&shape);
    let size = HANDLE_PX / zoom;
    let press = move |event: PointerEvent| {
        if !is_main_press(&event) {
            return;
        }
        event.stop_propagation();
        let (x, y) = place_of(&event);
        act(store, |studio| studio.press_corner(id, corner, x, y));
        capture_pointer(&event);
    };
    rsx! {
        g { class: corner.cursor(), onpointerdown: press,
            circle { cx: "{x}", cy: "{y}", r: "{REACH_PX / zoom}", style: "fill:transparent" }
            rect {
                x: "{x - size / 2.0}",
                y: "{y - size / 2.0}",
                width: "{size}",
                height: "{size}",
                rx: "{2.0 / zoom}",
                style: HANDLE,
            }
        }
    }
}

#[component]
fn GuideLines(store: Store) -> Element {
    let guides = store.read().guides;
    rsx! {
        if let Some(x) = guides.x {
            line { x1: "{x}", x2: "{x}", y1: "0", y2: "{PAGE_HEIGHT}", style: GUIDE }
        }
        if let Some(y) = guides.y {
            line { x1: "0", x2: "{PAGE_WIDTH}", y1: "{y}", y2: "{y}", style: GUIDE }
        }
    }
}

#[component]
pub fn Canvas(store: Store) -> Element {
    let measured = use_measured_size();
    let is_fitted = use_memo(move || store.read().is_fitted);
    use_effect(move || {
        let size = measured.size();
        if !is_fitted() {
            return;
        }
        if let Some(size) = size {
            act(store, |studio| studio.fit(size.width, size.height));
        }
    });

    let studio = store.read();
    let zoom = studio.zoom;
    let is_drawing = studio.tool != Tool::Select;
    let shown = studio.shapes.iter().filter(|shape| !shape.is_hidden);
    let shown: Vec<Shape> = shown.cloned().collect();
    let chosen = shown.iter().filter(|shape| studio.is_selected(shape.id));
    let chosen: Vec<Shape> = chosen.cloned().collect();
    let resized = studio.only_selected().cloned();
    let resized = resized.filter(|shape| !shape.is_locked && !shape.is_hidden);
    let press_page = move |event: PointerEvent| {
        if !is_main_press(&event) {
            return;
        }
        let (page_x, page_y) = place_inside(&event);
        let (x, y) = place_of(&event);
        act(store, |studio| {
            studio.press_page(page_x / zoom, page_y / zoom, x, y);
        });
        capture_pointer(&event);
    };
    let move_pointer = move |event: PointerEvent| {
        if !store.peek().is_dragging() {
            return;
        }
        let (x, y) = place_of(&event);
        act(store, |studio| studio.drag_to(x, y));
    };
    let press_key = move |event: KeyboardEvent| {
        let is_placing = event.key() == Key::Enter && store.peek().tool != Tool::Select;
        if is_placing {
            event.prevent_default();
            act(store, |studio| studio.place_in_centre());
            return;
        }
        let has_shift = event.modifiers().shift();
        if press_canvas(store, &event.key().to_string(), has_shift) {
            event.prevent_default();
        }
    };
    rsx! {
        div {
            role: "group",
            aria_label: "Canvas. Pick a shape, then press Enter to place it. Arrow keys move the selection.",
            tabindex: "0",
            "data-studio-canvas": "true",
            class: "focus-visible:ring-ring/40 min-h-0 flex-1 overflow-auto outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
            onresize: move |event| measured.measure(event),
            onkeydown: press_key,
            div { class: "grid min-h-full w-max min-w-full place-items-center p-6 pb-20",
                svg {
                    "data-studio-page": "true",
                    view_box: "0 0 {PAGE_WIDTH} {PAGE_HEIGHT}",
                    class: page_cursor_of(studio.tool),
                    style: "width:{PAGE_WIDTH * zoom}px;height:{PAGE_HEIGHT * zoom}px",
                    onpointerdown: press_page,
                    onpointermove: move_pointer,
                    onpointerup: move |_| act(store, |studio| studio.release()),
                    onpointercancel: move |_| act(store, |studio| studio.cancel_drag()),
                    for shape in shown {
                        ShapeItem { key: "{shape.id}", store, shape, is_drawing }
                    }
                    GuideLines { store }
                    for shape in chosen {
                        Outline { key: "{shape.id}", shape }
                    }
                    if let Some(shape) = resized {
                        for corner in CORNERS {
                            Handle { key: "{corner:?}", store, shape: shape.clone(), corner, zoom }
                        }
                    }
                }
            }
        }
    }
}
