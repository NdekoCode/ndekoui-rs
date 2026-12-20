use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::canvas_frame::arrow_offset_of;
use super::layout::{self, FlowLayout};
use super::run::{Run, StepStatus};
use super::use_viewport::Viewport;
use super::viewport::{Size, View};

const MAP_WIDTH: f64 = 168.0;

const MAP_HEIGHT: f64 = 128.0;

const MAP: &str = "bg-card hairline-ring ring-border pointer-events-auto rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MAP_STEP: &str = "absolute top-0 left-0 rounded-[2px] transition-[translate,background-color] duration-300 ease-(--ease-out-strong)";

const FRAME: &str = "bg-primary/10 ring-primary/60 focus-visible:ring-primary absolute top-0 left-0 cursor-grab touch-none rounded-[3px] ring-1 outline-none ring-inset focus-visible:ring-2 active:cursor-grabbing";

/// Keeps the pointer on the frame under it while it drags, even off its edges.
const CAPTURE: &str = r#"
const frame = document.elementFromPoint(__X__, __Y__)?.closest("button");
try {
  frame?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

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

fn status_in(run: &Run, id: &str) -> Option<StepStatus> {
    let step_run = run.steps.get(id)?;
    Some(step_run.status)
}

fn is_selected_id(selected_id: Option<&str>, id: &str) -> bool {
    selected_id == Some(id)
}

/// The frame is written once the map is on the page, as React writes it from an effect: the
/// server draws it without a style.
fn frame_style_of(is_mounted: bool, view: &View, size: &Size, scale: f64) -> Option<String> {
    if !is_mounted {
        return None;
    }
    let ratio = scale / view.zoom;
    let left = -view.x * ratio;
    let top = -view.y * ratio;
    let width = size.width * ratio;
    let height = size.height * ratio;
    let style = format!("transform:translate({left}px, {top}px);width:{width}px;height:{height}px");
    Some(style)
}

/// The capture script with the pointer of `event` written into it.
fn capture_script_of(event: &PointerEvent) -> String {
    let point = event.client_coordinates();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let pointer = event.pointer_id().to_string();
    let script = CAPTURE.replace("__X__", &x);
    let script = script.replace("__Y__", &y);
    script.replace("__POINTER__", &pointer)
}

/// One step of the flow as a small rectangle, in the place and the tone it has on the canvas.
#[component]
fn MapStep(entry: layout::Box, scale: f64, tone: &'static str) -> Element {
    let left = entry.x * scale;
    let top = entry.y * scale;
    let width = entry.width * scale;
    let height = entry.height * scale;
    let style = format!("translate:{left}px {top}px;width:{width}px;height:{height}px");
    let class = cn(&[MAP_STEP, tone]);
    rsx! {
        span { style: "{style}", class }
    }
}

/// The whole flow as small rectangles, with the part the canvas shows as a frame. The frame
/// follows the view, and dragging it pans the canvas.
#[component]
pub fn MiniMap(
    layout: FlowLayout,
    viewport: Viewport,
    run: Run,
    selected_id: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let store = viewport.store;
    let mut drag = use_hook(|| CopyValue::new(None::<Drag>));
    let mut is_mounted = use_signal(|| false);
    let shown = use_signal(|| store.get());
    // The view changes on every frame of a drag or a glide: only the map hears about it.
    let subscription = use_hook(move || {
        let listener = move || {
            let mut shown = shown;
            let view = store.get();
            shown.set(view);
        };
        let unsubscribe = store.subscribe(listener);
        CopyValue::new(Some(unsubscribe))
    });
    use_drop(move || {
        let mut subscription = subscription;
        let unsubscribe = subscription.write().take();
        let Some(unsubscribe) = unsubscribe else {
            return;
        };
        unsubscribe();
    });
    let scale = scale_of(&layout);
    let map_style = map_style_of(&layout, scale);
    let view = shown();
    let size = viewport.frame_size_of();
    let frame_style = frame_style_of(is_mounted(), &view, &size, scale);
    let caller_class = class.unwrap_or_default();
    let map_class = cn(&[MAP, &caller_class]);
    let selected = selected_id.as_deref();
    let steps = layout.boxes.iter().map(|entry| {
        let is_selected = is_selected_id(selected, &entry.id);
        let status = status_in(&run, &entry.id);
        let tone = tone_of(is_selected, status);
        rsx! {
            MapStep {
                key: "{entry.id}",
                entry: entry.clone(),
                scale,
                tone,
            }
        }
    });
    let start_drag = move |event: PointerEvent| {
        let script = capture_script_of(&event);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
        let point = event.client_coordinates();
        let started = Drag {
            pointer_id: event.pointer_id(),
            start_x: point.x,
            start_y: point.y,
            view: store.rest(),
        };
        drag.set(Some(started));
    };
    // A move of the frame on the map is the opposite move of the plane, at the size the plane shows.
    let drag_frame = move |event: PointerEvent| {
        let Some(current) = drag.cloned() else {
            return;
        };
        if current.pointer_id != event.pointer_id() {
            return;
        }
        let ratio = current.view.zoom / scale;
        let point = event.client_coordinates();
        let moved_x = point.x - current.start_x;
        let moved_y = point.y - current.start_y;
        let offset_x = moved_x * ratio;
        let offset_y = moved_y * ratio;
        viewport.show(View {
            x: current.view.x - offset_x,
            y: current.view.y - offset_y,
            zoom: current.view.zoom,
        });
    };
    let pan_from_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(offset) = arrow_offset_of(&key) else {
            return;
        };
        event.prevent_default();
        viewport.pan_by(offset.x, offset.y);
    };
    rsx! {
        div {
            "data-solid": "true",
            "data-canvas-overlay": "map",
            class: map_class,
            div { class: "relative overflow-hidden", style: "{map_style}",
                {steps}
                button {
                    r#type: "button",
                    aria_label: "The part of the flow in view. Drag it, or use the arrow keys, to move the canvas",
                    style: frame_style,
                    onmounted: move |_| is_mounted.set(true),
                    onpointerdown: start_drag,
                    onpointermove: drag_frame,
                    onpointerup: move |_| drag.set(None),
                    onpointercancel: move |_| drag.set(None),
                    onkeydown: pan_from_keys,
                    class: FRAME,
                }
            }
        }
    }
}
