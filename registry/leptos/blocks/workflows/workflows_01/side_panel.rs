use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, HtmlElement, Node};
use ndekoui_leptos::cn;

pub const DEFAULT_WIDTH: f64 = 320.0;

const MIN_WIDTH: f64 = 264.0;

const MAX_WIDTH: f64 = 440.0;

const KEY_STEP: f64 = 16.0;

/// How far the sheet has to be pulled down before letting go closes it.
const CLOSE_AFTER_PX: f64 = 72.0;

/// The share of the canvas the sheet covers, which the canvas keeps clear of the selected step.
pub const SHEET_SHARE: f64 = 0.58;

const HANDLE: &str = "group/handle focus-visible:ring-ring/25 flex w-3 shrink-0 cursor-col-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px]";

const HANDLE_LINE: &str = "bg-foreground/15 group-hover/handle:bg-foreground/35 group-active/handle:bg-primary h-8 w-1 rounded-full transition-colors duration-150";

const SHEET: &str = "bg-card hairline-ring ring-border absolute inset-x-2 bottom-2 z-10 flex h-[58%] flex-col rounded-2xl px-4 pb-4 shadow-xl shadow-black/8 transition-[translate] duration-300 ease-(--ease-drawer)";

const GRIP: &str = "group/grip flex h-7 w-full shrink-0 cursor-grab touch-none items-center justify-center outline-none active:cursor-grabbing";

const GRIP_LINE: &str = "bg-foreground/20 group-focus-visible/grip:bg-primary h-1 w-9 rounded-full";

fn bounded(width: f64) -> f64 {
    let at_least = MIN_WIDTH.max(width);
    MAX_WIDTH.min(at_least)
}

/// The panel sits on the right, so moving the handle to the left widens it.
fn width_from_key(key: &str, width: f64) -> Option<f64> {
    match key {
        "ArrowLeft" => Some(bounded(width + KEY_STEP)),
        "ArrowRight" => Some(bounded(width - KEY_STEP)),
        "Home" => Some(MAX_WIDTH),
        "End" => Some(MIN_WIDTH),
        _ => None,
    }
}

fn listener_of(event: &Event) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

fn capture_pointer(event: &ev::PointerEvent) {
    let Some(element) = listener_of(event) else {
        return;
    };
    let _ = element.set_pointer_capture(event.pointer_id());
}

/// The element whose `--inspector` the handle drives: the row that holds it.
fn container_of(event: &Event) -> Option<HtmlElement> {
    let handle = listener_of(event)?;
    let container = handle.parent_element()?;
    container.dyn_into::<HtmlElement>().ok()
}

/// While it is dragged the width is written to the container. The builder hears about it once,
/// on release.
#[component]
pub fn ResizeHandle(
    #[prop(into)] width: Signal<f64>,
    on_width_change: Callback<f64>,
) -> impl IntoView {
    let dragged = StoredValue::new(None::<f64>);
    let start_drag = move |event: ev::PointerEvent| {
        capture_pointer(&event);
        let current = width.get_untracked();
        dragged.set_value(Some(current));
    };
    let drag = move |event: ev::PointerEvent| {
        let Some(container) = container_of(&event) else {
            return;
        };
        let is_dragging = dragged.get_value().is_some();
        if !is_dragging {
            return;
        }
        let rect = container.get_bounding_client_rect();
        let client_x = f64::from(event.client_x());
        let reach = rect.right() - client_x;
        let next = bounded(reach);
        dragged.set_value(Some(next));
        let value = format!("{next}px");
        let _ = container.style().set_property("--inspector", &value);
    };
    let end_drag = move |_: ev::PointerEvent| {
        let next = dragged.get_value();
        dragged.set_value(None);
        if let Some(next) = next {
            on_width_change.run(next.round());
        }
    };
    let resize_with_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let current = width.get_untracked();
        let Some(next) = width_from_key(&key, current) else {
            return;
        };
        event.prevent_default();
        on_width_change.run(next);
    };
    let reset = move |_: ev::MouseEvent| on_width_change.run(DEFAULT_WIDTH);
    let value_now = move || width.get().to_string();
    let value_min = MIN_WIDTH.to_string();
    let value_max = MAX_WIDTH.to_string();

    view! {
        <div
            role="separator"
            tabindex="0"
            aria-orientation="vertical"
            aria-label="Resize the canvas and the inspector"
            aria-valuemin=value_min
            aria-valuemax=value_max
            aria-valuenow=value_now
            on:pointerdown=start_drag
            on:pointermove=drag
            on:pointerup=end_drag
            on:pointercancel=end_drag
            on:dblclick=reset
            on:keydown=resize_with_keys
            class=HANDLE
        >
            <span class=HANDLE_LINE></span>
        </div>
    }
}

fn panel_of(is_open: bool) -> &'static str {
    if is_open {
        return "translate-y-0";
    }
    "translate-y-[calc(100%+1rem)]"
}

fn element_target_of(event: &Event) -> Option<Element> {
    let target = event.target()?;
    target.dyn_into::<Element>().ok()
}

/// Escape pressed in the panel itself. The list of a select opened from it is drawn elsewhere on
/// the page and closes on its own Escape.
pub fn is_own_escape(event: &ev::KeyboardEvent) -> bool {
    let Some(panel) = listener_of(event) else {
        return false;
    };
    let Some(target) = element_target_of(event) else {
        return false;
    };
    let target_node: &Node = &target;
    let is_inside = panel.contains(Some(target_node));
    let is_escape = event.key() == "Escape";
    is_inside && is_escape
}

/// Drawn inside the block, over the lower part of the canvas, which stays in use above it. Its
/// grip follows the finger and closes the sheet when it is pulled far enough.
#[component]
pub fn BottomSheet(
    id: String,
    #[prop(into)] is_open: Signal<bool>,
    label: &'static str,
    on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let panel = NodeRef::<Div>::new();
    let start_y = StoredValue::new(None::<f64>);
    let pulled = StoredValue::new(0.0_f64);
    let start_pull = move |event: ev::PointerEvent| {
        capture_pointer(&event);
        let client_y = f64::from(event.client_y());
        start_y.set_value(Some(client_y));
        pulled.set_value(0.0);
    };
    let pull = move |event: ev::PointerEvent| {
        let Some(element) = panel.get_untracked() else {
            return;
        };
        let Some(origin) = start_y.get_value() else {
            return;
        };
        let moved = f64::from(event.client_y()) - origin;
        let distance = moved.max(0.0);
        pulled.set_value(distance);
        let style = HtmlElement::style(&element);
        let _ = style.set_property("transition", "none");
        let offset = format!("0 {distance}px");
        let _ = style.set_property("translate", &offset);
    };
    let end_pull = move |_: ev::PointerEvent| {
        let was_pulling = start_y.get_value().is_some();
        start_y.set_value(None);
        let Some(element) = panel.get_untracked() else {
            return;
        };
        if !was_pulling {
            return;
        }
        let style = HtmlElement::style(&element);
        let _ = style.remove_property("transition");
        let _ = style.remove_property("translate");
        if pulled.get_value() > CLOSE_AFTER_PX {
            pulled.set_value(0.0);
            on_close.run(());
        }
    };
    // A press on the grip closes the sheet. The click that ends a pull does not.
    let close_from_grip = move |_: ev::MouseEvent| {
        let was_pulled = pulled.get_value() > 4.0;
        pulled.set_value(0.0);
        if !was_pulled {
            on_close.run(());
        }
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if is_own_escape(&event) {
            on_close.run(());
        }
    };
    let is_inert = move || !is_open.get();
    let class = move || cn(&[SHEET, panel_of(is_open.get())]);
    let grip_label = format!("Close {label}");
    view! {
        <div
            node_ref=panel
            id=id
            role="dialog"
            aria-label=label
            inert=is_inert
            on:keydown=close_on_escape
            class=class
        >
            <button
                type="button"
                aria-label=grip_label
                on:click=close_from_grip
                on:pointerdown=start_pull
                on:pointermove=pull
                on:pointerup=end_pull
                on:pointercancel=end_pull
                class=GRIP
            >
                <span class=GRIP_LINE></span>
            </button>
            {children()}
        </div>
    }
}
