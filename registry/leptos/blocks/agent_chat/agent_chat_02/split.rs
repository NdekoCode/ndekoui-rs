use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

pub const DEFAULT_SPLIT: f64 = 42.0;

const MIN_SPLIT: f64 = 30.0;

const MAX_SPLIT: f64 = 62.0;

const KEY_STEP: f64 = 2.0;

const HANDLE: &str = "group/handle focus-visible:ring-ring/25 hidden w-3 shrink-0 cursor-col-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px] @3xl:flex";

const HANDLE_LINE: &str = "bg-foreground/15 group-hover/handle:bg-foreground/35 group-active/handle:bg-primary h-8 w-1 rounded-full transition-colors duration-150";

fn bounded(percent: f64) -> f64 {
    let at_least = percent.max(MIN_SPLIT);
    at_least.min(MAX_SPLIT)
}

fn split_from_key(key: &str, split: f64) -> Option<f64> {
    match key {
        "ArrowLeft" => Some(bounded(split - KEY_STEP)),
        "ArrowRight" => Some(bounded(split + KEY_STEP)),
        "Home" => Some(MIN_SPLIT),
        "End" => Some(MAX_SPLIT),
        _ => None,
    }
}

fn handle_of(event: &ev::PointerEvent) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

/// The width of the conversation as the container's `--split`.
pub fn split_value_of(split: f64) -> String {
    format!("{split}%")
}

/// While it is dragged the width is written to the container; the split
/// hears about it once, on release.
#[component]
pub fn ResizeHandle(
    #[prop(into)] split: Signal<f64>,
    /// The element whose `--split` the handle drives.
    container: NodeRef<Div>,
    on_split_change: Callback<f64>,
) -> impl IntoView {
    let dragged = StoredValue::new(None::<f64>);
    let start_drag = move |event: ev::PointerEvent| {
        if let Some(handle) = handle_of(&event) {
            let _ = handle.set_pointer_capture(event.pointer_id());
        }
        let current = split.get_untracked();
        dragged.set_value(Some(current));
    };
    let drag = move |event: ev::PointerEvent| {
        let Some(layout) = container.get_untracked() else {
            return;
        };
        let is_dragging = dragged.get_value().is_some();
        if !is_dragging {
            return;
        }
        let rect = layout.get_bounding_client_rect();
        let offset = f64::from(event.client_x()) - rect.left();
        let share = offset / rect.width();
        let next = bounded(share * 100.0);
        dragged.set_value(Some(next));
        let value = split_value_of(next);
        let style = HtmlElement::style(&layout);
        let _ = style.set_property("--split", &value);
    };
    let end_drag = move |_: ev::PointerEvent| {
        let next = dragged.get_value();
        dragged.set_value(None);
        if let Some(next) = next {
            on_split_change.run(next.round());
        }
    };
    let move_with_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let current = split.get_untracked();
        let Some(next) = split_from_key(&key, current) else {
            return;
        };
        event.prevent_default();
        on_split_change.run(next);
    };
    let reset = move |_: ev::MouseEvent| on_split_change.run(DEFAULT_SPLIT);
    let value_now = move || split.get().to_string();
    let value_min = MIN_SPLIT.to_string();
    let value_max = MAX_SPLIT.to_string();

    view! {
        <div
            role="separator"
            tabindex="0"
            aria-orientation="vertical"
            aria-label="Resize the conversation and the artifact"
            aria-valuemin=value_min
            aria-valuemax=value_max
            aria-valuenow=value_now
            on:pointerdown=start_drag
            on:pointermove=drag
            on:pointerup=end_drag
            on:pointercancel=end_drag
            on:dblclick=reset
            on:keydown=move_with_keys
            class=HANDLE
        >
            <span class=HANDLE_LINE></span>
        </div>
    }
}
