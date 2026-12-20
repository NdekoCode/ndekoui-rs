use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::cn;

use super::canvas_frame::arrow_offset_of;
use super::layout::{Box, FlowLayout};
use super::run::{Run, StepStatus};
use super::use_viewport::Viewport;
use super::viewport::View;

const MAP_WIDTH: f64 = 168.0;

const MAP_HEIGHT: f64 = 128.0;

const MAP: &str = "bg-card hairline-ring ring-border pointer-events-auto rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MAP_STEP: &str = "absolute top-0 left-0 rounded-[2px] transition-[translate,background-color] duration-300 ease-(--ease-out-strong)";

const FRAME: &str = "bg-primary/10 ring-primary/60 focus-visible:ring-primary absolute top-0 left-0 cursor-grab touch-none rounded-[3px] ring-1 outline-none ring-inset focus-visible:ring-2 active:cursor-grabbing";

#[derive(Clone)]
struct Drag {
    pointer_id: i32,
    start_x: f64,
    start_y: f64,
    view: View,
}

fn tone_of(is_selected: bool, status: Option<StepStatus>) -> &'static str {
    if is_selected {
        return "bg-primary";
    }
    if status == Some(StepStatus::Skipped) {
        return "bg-foreground/10";
    }
    let is_running = status == Some(StepStatus::Running);
    let is_retrying = status == Some(StepStatus::Retrying);
    let is_at_work = is_running || is_retrying;
    if is_at_work {
        return "bg-primary/60";
    }
    "bg-foreground/25"
}

fn scale_of(layout: &FlowLayout) -> f64 {
    let scale_across = MAP_WIDTH / layout.width;
    let scale_down = MAP_HEIGHT / layout.height;
    scale_across.min(scale_down)
}

fn map_style_of(layout: &FlowLayout, scale: f64) -> String {
    let width = layout.width * scale;
    let height = layout.height * scale;
    format!("width:{width}px;height:{height}px")
}

fn box_ids_of(layout: &FlowLayout) -> Vec<String> {
    let ids = layout.boxes.iter().map(|entry| entry.id.clone());
    ids.collect()
}

fn box_of(layout: &FlowLayout, id: &str) -> Option<Box> {
    let found = layout.boxes.iter().find(|entry| entry.id == id)?;
    Some(found.clone())
}

fn step_style_of(entry: Option<Box>, scale: f64) -> String {
    let Some(entry) = entry else {
        return String::new();
    };
    let left = entry.x * scale;
    let top = entry.y * scale;
    let width = entry.width * scale;
    let height = entry.height * scale;
    format!("translate:{left}px {top}px;width:{width}px;height:{height}px")
}

fn status_in(run: &Run, id: &str) -> Option<StepStatus> {
    let step_run = run.steps.get(id)?;
    Some(step_run.status)
}

fn is_selected_id(selected_id: Option<&str>, id: &str) -> bool {
    selected_id == Some(id)
}

/// One step of the flow as a small rectangle, in the place and the tone it has on the canvas.
#[component]
fn MapStep(
    id: String,
    layout: Signal<FlowLayout>,
    scale: Memo<f64>,
    run: Signal<Run>,
    selected_id: Signal<Option<String>>,
) -> impl IntoView {
    let id = StoredValue::new(id);
    let style = move || {
        let current_scale = scale.get();
        let entry = layout.with(|layout| id.with_value(|id| box_of(layout, id)));
        step_style_of(entry, current_scale)
    };
    let class = move || {
        let current_selected = selected_id.get();
        let is_selected = id.with_value(|id| is_selected_id(current_selected.as_deref(), id));
        let status = run.with(|run| id.with_value(|id| status_in(run, id)));
        let tone = tone_of(is_selected, status);
        cn(&[MAP_STEP, tone])
    };
    view! { <span style=style class=class></span> }
}

/// The whole flow as small rectangles, with the part the canvas shows as a frame. The frame is
/// written to straight from the view, and dragging it pans the canvas.
#[component]
pub fn MiniMap(
    #[prop(into)] layout: Signal<FlowLayout>,
    viewport: Viewport,
    #[prop(into)] run: Signal<Run>,
    #[prop(into)] selected_id: Signal<Option<String>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let store = viewport.store;
    let frame_ref = NodeRef::<html::Button>::new();
    let drag = StoredValue::new(None::<Drag>);
    let written_size = StoredValue::new(String::new());
    let scale = Memo::new(move |_| layout.with(scale_of));
    let map_style = move || {
        let current_scale = scale.get();
        layout.with(|layout| map_style_of(layout, current_scale))
    };
    let ids = move || layout.with(box_ids_of);
    let map_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[MAP, &caller_class])
    };
    // A pan only moves the frame. Its size is written again when the zoom or the canvas changes
    // size, never on each frame of a drag.
    let place = move || {
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        let view = store.get();
        let size = viewport.frame_size_of();
        let ratio = scale.get_untracked() / view.zoom;
        let left = -view.x * ratio;
        let top = -view.y * ratio;
        let width = size.width * ratio;
        let height = size.height * ratio;
        let next_size = format!("{width} {height}");
        let style = HtmlElement::style(&frame);
        let transform = format!("translate({left}px, {top}px)");
        let _ = style.set_property("transform", &transform);
        let is_same_size = written_size.with_value(|written| *written == next_size);
        if is_same_size {
            return;
        }
        written_size.set_value(next_size);
        let width_value = format!("{width}px");
        let height_value = format!("{height}px");
        let _ = style.set_property("width", &width_value);
        let _ = style.set_property("height", &height_value);
    };
    Effect::new(move |_| {
        scale.track();
        written_size.set_value(String::new());
        // Only the scale reruns this: the view reaches the frame through the subscription.
        untrack(place);
        let unsubscribe = store.subscribe(place);
        on_cleanup(unsubscribe);
    });
    let start_drag = move |event: ev::PointerEvent| {
        let pointer_id = event.pointer_id();
        let target = event.current_target();
        let element = target.and_then(|target| target.dyn_into::<Element>().ok());
        if let Some(element) = element {
            let _ = element.set_pointer_capture(pointer_id);
        }
        let started = Drag {
            pointer_id,
            start_x: f64::from(event.client_x()),
            start_y: f64::from(event.client_y()),
            view: store.rest(),
        };
        drag.set_value(Some(started));
    };
    // A move of the frame on the map is the opposite move of the plane, at the size the plane shows.
    let drag_frame = move |event: ev::PointerEvent| {
        let Some(current) = drag.get_value() else {
            return;
        };
        if current.pointer_id != event.pointer_id() {
            return;
        }
        let ratio = current.view.zoom / scale.get_untracked();
        let moved_x = f64::from(event.client_x()) - current.start_x;
        let moved_y = f64::from(event.client_y()) - current.start_y;
        let offset_x = moved_x * ratio;
        let offset_y = moved_y * ratio;
        viewport.show(View {
            x: current.view.x - offset_x,
            y: current.view.y - offset_y,
            zoom: current.view.zoom,
        });
    };
    let end_drag = move |_: ev::PointerEvent| drag.set_value(None);
    let pan_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let Some(offset) = arrow_offset_of(&key) else {
            return;
        };
        event.prevent_default();
        viewport.pan_by(offset.x, offset.y);
    };
    view! {
        <div data-solid="true" data-canvas-overlay="map" class=map_class>
            <div class="relative overflow-hidden" style=map_style>
                <For each=ids key=|id| id.clone() let:id>
                    <MapStep
                        id=id
                        layout=layout
                        scale=scale
                        run=run
                        selected_id=selected_id
                    />
                </For>
                <button
                    node_ref=frame_ref
                    type="button"
                    aria-label="The part of the flow in view. Drag it, or use the arrow keys, to move the canvas"
                    on:pointerdown=start_drag
                    on:pointermove=drag_frame
                    on:pointerup=end_drag
                    on:pointercancel=end_drag
                    on:keydown=pan_from_keys
                    class=FRAME
                ></button>
            </div>
        </div>
    }
}
