use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::use_measured_size;

use super::data::{PAGE_HEIGHT, PAGE_WIDTH};
use super::dom::{capture_pointer, has_shift, is_main_press, place_inside, place_of};
use super::model::{CORNERS, Corner, Shape, Tool};
use super::shape_view::shape_view;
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

fn shape_item(store: Store, id: u32) -> impl IntoView {
    let shape = Memo::new(move |_| store.with(|studio| studio.shape(id).cloned()));
    let look = move || {
        let is_drawing = store.with(|studio| studio.tool != Tool::Select);
        let is_locked = shape.with(|shape| shape.as_ref().is_some_and(|shape| shape.is_locked));
        shape_look_of(is_drawing, is_locked)
    };
    let press = move |event: ev::PointerEvent| {
        if !is_main_press(&event) {
            return;
        }
        event.stop_propagation();
        let (x, y) = place_of(&event);
        let adds = has_shift(&event);
        act(store, |studio| studio.press_shape(id, adds, x, y));
        capture_pointer(&event);
    };
    view! {
        <g class=look on:pointerdown=press>
            {move || shape.get().map(shape_view)}
        </g>
    }
}

fn outline(shape: Shape) -> impl IntoView {
    view! {
        <rect
            x=shape.x.to_string()
            y=shape.y.to_string()
            width=shape.width.to_string()
            height=shape.height.to_string()
            class="pointer-events-none"
            style=LINE
        ></rect>
    }
}

fn handle(store: Store, shape: &Shape, corner: Corner, zoom: f64) -> impl IntoView + use<> {
    let id = shape.id;
    let (x, y) = corner.place(shape);
    let size = HANDLE_PX / zoom;
    let reach = REACH_PX / zoom;
    let left = x - size / 2.0;
    let top = y - size / 2.0;
    let round = 2.0 / zoom;
    let press = move |event: ev::PointerEvent| {
        if !is_main_press(&event) {
            return;
        }
        event.stop_propagation();
        let (x, y) = place_of(&event);
        act(store, |studio| studio.press_corner(id, corner, x, y));
        capture_pointer(&event);
    };
    view! {
        <g class=corner.cursor() on:pointerdown=press>
            <circle
                cx=x.to_string()
                cy=y.to_string()
                r=reach.to_string()
                style="fill:transparent"
            ></circle>
            <rect
                x=left.to_string()
                y=top.to_string()
                width=size.to_string()
                height=size.to_string()
                rx=round.to_string()
                style=HANDLE
            ></rect>
        </g>
    }
}

fn upright_guide(x: f64) -> impl IntoView {
    view! {
        <line
            x1=x.to_string()
            x2=x.to_string()
            y1="0"
            y2=PAGE_HEIGHT.to_string()
            style=GUIDE
        ></line>
    }
}

fn level_guide(y: f64) -> impl IntoView {
    view! {
        <line
            x1="0"
            x2=PAGE_WIDTH.to_string()
            y1=y.to_string()
            y2=y.to_string()
            style=GUIDE
        ></line>
    }
}

#[component]
pub fn Canvas(store: Store) -> impl IntoView {
    let measured = use_measured_size();
    let is_fitted = Memo::new(move |_| store.with(|studio| studio.is_fitted));
    Effect::new(move |_| {
        let size = measured.size();
        if !is_fitted.get() {
            return;
        }
        if let Some(size) = size {
            act(store, |studio| studio.fit(size.width, size.height));
        }
    });

    let zoom = Memo::new(move |_| store.with(|studio| studio.zoom));
    let tool = Memo::new(move |_| store.with(|studio| studio.tool));
    let guides = Memo::new(move |_| store.with(|studio| studio.guides));
    let shown = Memo::new(move |_| {
        store.with(|studio| {
            let shown = studio.shapes.iter().filter(|shape| !shape.is_hidden);
            shown.map(|shape| shape.id).collect::<Vec<u32>>()
        })
    });
    let chosen = Memo::new(move |_| {
        store.with(|studio| {
            let shapes = studio.shapes.iter();
            let chosen = shapes.filter(|shape| studio.is_selected(shape.id) && !shape.is_hidden);
            chosen.cloned().collect::<Vec<Shape>>()
        })
    });
    let outlines = move || chosen.get().into_iter().map(outline).collect_view();
    let handles = move || {
        let zoom = zoom.get();
        let chosen = chosen.get();
        let [shape] = &chosen[..] else {
            return None;
        };
        if shape.is_locked {
            return None;
        }
        let handles = CORNERS.into_iter();
        let handles = handles.map(|corner| handle(store, shape, corner, zoom));
        Some(handles.collect_view())
    };
    let press_page = move |event: ev::PointerEvent| {
        if !is_main_press(&event) {
            return;
        }
        let zoom = zoom.get_untracked();
        let (page_x, page_y) = place_inside(&event);
        let (x, y) = place_of(&event);
        act(store, |studio| {
            studio.press_page(page_x / zoom, page_y / zoom, x, y);
        });
        capture_pointer(&event);
    };
    let move_pointer = move |event: ev::PointerEvent| {
        if !store.with_untracked(|studio| studio.is_dragging()) {
            return;
        }
        let (x, y) = place_of(&event);
        act(store, |studio| studio.drag_to(x, y));
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let is_placing = event.key() == "Enter" && tool.get_untracked() != Tool::Select;
        if is_placing {
            event.prevent_default();
            act(store, |studio| studio.place_in_centre());
            return;
        }
        if press_canvas(store, &event.key(), event.shift_key()) {
            event.prevent_default();
        }
    };
    let size = move || {
        let zoom = zoom.get();
        let width = PAGE_WIDTH * zoom;
        let height = PAGE_HEIGHT * zoom;
        format!("width:{width}px;height:{height}px")
    };
    view! {
        <div
            node_ref=measured.node()
            role="group"
            aria-label="Canvas. Pick a shape, then press Enter to place it. Arrow keys move the selection."
            tabindex="0"
            data-studio-canvas="true"
            class="focus-visible:ring-ring/40 min-h-0 flex-1 overflow-auto outline-none focus-visible:ring-[3px] focus-visible:ring-inset"
            on:keydown=press_key
        >
            <div class="grid min-h-full w-max min-w-full place-items-center p-6 pb-20">
                <svg
                    data-studio-page="true"
                    viewBox=format!("0 0 {PAGE_WIDTH} {PAGE_HEIGHT}")
                    class=move || page_cursor_of(tool.get())
                    style=size
                    on:pointerdown=press_page
                    on:pointermove=move_pointer
                    on:pointerup=move |_| act(store, |studio| studio.release())
                    on:pointercancel=move |_| act(store, |studio| studio.cancel_drag())
                >
                    <For
                        each=move || shown.get()
                        key=|id| *id
                        children=move |id| shape_item(store, id)
                    />
                    {move || guides.get().x.map(upright_guide)}
                    {move || guides.get().y.map(level_guide)}
                    {outlines}
                    {handles}
                </svg>
            </div>
        </div>
    }
}
