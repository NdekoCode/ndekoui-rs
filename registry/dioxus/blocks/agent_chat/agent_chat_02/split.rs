use std::rc::Rc;

use dioxus::prelude::*;

pub const DEFAULT_SPLIT: f64 = 42.0;

const MIN_SPLIT: f64 = 30.0;

const MAX_SPLIT: f64 = 62.0;

const KEY_STEP: f64 = 2.0;

const HANDLE: &str = "group/handle focus-visible:ring-ring/25 hidden w-3 shrink-0 cursor-col-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px] @3xl:flex";

const HANDLE_LINE: &str = "bg-foreground/15 group-hover/handle:bg-foreground/35 group-active/handle:bg-primary h-8 w-1 rounded-full transition-colors duration-150";

/// Keeps the pointer on the handle under it while it drags, even off its
/// edges.
const CAPTURE: &str = r#"
const handle = document.elementFromPoint(__X__, __Y__)?.closest('[role="separator"]');
try {
  handle?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn bounded(percent: f64) -> f64 {
    let at_least = percent.max(MIN_SPLIT);
    at_least.min(MAX_SPLIT)
}

fn split_from_key(key: &Key, split: f64) -> Option<f64> {
    match key {
        Key::ArrowLeft => Some(bounded(split - KEY_STEP)),
        Key::ArrowRight => Some(bounded(split + KEY_STEP)),
        Key::Home => Some(MIN_SPLIT),
        Key::End => Some(MAX_SPLIT),
        _ => None,
    }
}

/// The width of the conversation as the container's `--split`.
pub fn split_value_of(split: f64) -> String {
    format!("{split}%")
}

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let pointer = event.pointer_id().to_string();
    let script = CAPTURE.replace("__X__", &x);
    let script = script.replace("__Y__", &y);
    let script = script.replace("__POINTER__", &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// The share of the container left of the pointer, in percent.
async fn percent_of(container: Option<Rc<MountedData>>, client_x: f64) -> Option<f64> {
    let container = container?;
    let rect = container.get_client_rect().await.ok()?;
    let offset = client_x - rect.origin.x;
    let share = offset / rect.size.width;
    Some(share * 100.0)
}

/// While it is dragged the width goes out through `on_drag`; the split
/// hears about it once, on release.
#[component]
pub fn ResizeHandle(
    split: f64,
    /// The element whose `--split` the handle drives.
    container: Signal<Option<Rc<MountedData>>>,
    on_drag: EventHandler<f64>,
    on_split_change: EventHandler<f64>,
) -> Element {
    let mut dragged = use_hook(|| CopyValue::new(None::<f64>));
    let start_drag = move |event: PointerEvent| {
        capture_pointer(&event);
        dragged.set(Some(split));
    };
    let drag = move |event: PointerEvent| {
        let is_dragging = dragged.cloned().is_some();
        if !is_dragging {
            return;
        }
        let client_x = event.client_coordinates().x;
        let element = container.cloned();
        spawn(async move {
            let Some(percent) = percent_of(element, client_x).await else {
                return;
            };
            let is_still_dragging = dragged.cloned().is_some();
            if !is_still_dragging {
                return;
            }
            let next = bounded(percent);
            dragged.set(Some(next));
            on_drag.call(next);
        });
    };
    let end_drag = move |_: PointerEvent| {
        let next = dragged.cloned();
        dragged.set(None);
        if let Some(next) = next {
            on_split_change.call(next.round());
        }
    };
    let move_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let Some(next) = split_from_key(&key, split) else {
            return;
        };
        event.prevent_default();
        on_split_change.call(next);
    };

    rsx! {
        div {
            role: "separator",
            tabindex: "0",
            aria_orientation: "vertical",
            aria_label: "Resize the conversation and the artifact",
            aria_valuemin: "{MIN_SPLIT}",
            aria_valuemax: "{MAX_SPLIT}",
            aria_valuenow: "{split}",
            onpointerdown: start_drag,
            onpointermove: drag,
            onpointerup: end_drag,
            onpointercancel: end_drag,
            ondoubleclick: move |_| on_split_change.call(DEFAULT_SPLIT),
            onkeydown: move_with_keys,
            class: HANDLE,
            span { class: HANDLE_LINE }
        }
    }
}
