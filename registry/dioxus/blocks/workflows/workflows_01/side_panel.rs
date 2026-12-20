use dioxus::prelude::*;
use ndekoui_dioxus::cn;

pub const DEFAULT_WIDTH: f64 = 320.0;

const MIN_WIDTH: f64 = 264.0;

const MAX_WIDTH: f64 = 440.0;

const KEY_STEP: f64 = 16.0;

/// How far the sheet has to be pulled down before letting go closes it.
const CLOSE_AFTER_PX: f64 = 72.0;

/// A pull shorter than this is a press: the click that follows closes the sheet.
const PRESS_SLOP_PX: f64 = 4.0;

/// The share of the canvas the sheet covers, which the canvas keeps clear of the selected step.
pub const SHEET_SHARE: f64 = 0.58;

const HANDLE: &str = "group/handle focus-visible:ring-ring/25 flex w-3 shrink-0 cursor-col-resize touch-none items-center justify-center rounded-full outline-none focus-visible:ring-[3px]";

const HANDLE_LINE: &str = "bg-foreground/15 group-hover/handle:bg-foreground/35 group-active/handle:bg-primary h-8 w-1 rounded-full transition-colors duration-150";

const SHEET: &str = "bg-card hairline-ring ring-border absolute inset-x-2 bottom-2 z-10 flex h-[58%] flex-col rounded-2xl px-4 pb-4 shadow-xl shadow-black/8 transition-[translate] duration-300 ease-(--ease-drawer)";

const GRIP: &str = "group/grip flex h-7 w-full shrink-0 cursor-grab touch-none items-center justify-center outline-none active:cursor-grabbing";

/// While the handle is dragged, the width is written to the element the handle sits in, as its
/// `--inspector`; the width it ends on is sent back once, on release.
const DRAG: &str = r#"
const handle = document.elementFromPoint(__X__, __Y__)?.closest('[role="separator"]');
const container = handle?.parentElement;
if (handle && container) {
  let dragged = __WIDTH__;
  try {
    handle.setPointerCapture(__POINTER__);
  } catch (error) {}
  function drag(event) {
    const box = container.getBoundingClientRect();
    const fromRight = box.right - event.clientX;
    const atLeast = Math.max(__MIN__, fromRight);
    dragged = Math.min(__MAX__, atLeast);
    container.style.setProperty("--inspector", `${dragged}px`);
  }
  await new Promise((resolve) => {
    function end() {
      handle.removeEventListener("pointermove", drag);
      handle.removeEventListener("pointerup", end);
      handle.removeEventListener("pointercancel", end);
      resolve();
    }
    handle.addEventListener("pointermove", drag);
    handle.addEventListener("pointerup", end);
    handle.addEventListener("pointercancel", end);
  });
  dioxus.send(dragged);
}
"#;

/// Keeps the pointer on the grip under it while it pulls, even off its edges.
const CAPTURE: &str = r#"
const grip = document.elementFromPoint(__X__, __Y__)?.closest("button");
try {
  grip?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn bounded(width: f64) -> f64 {
    let at_least = MIN_WIDTH.max(width);
    MAX_WIDTH.min(at_least)
}

/// The panel sits on the right, so moving the handle to the left widens it.
fn width_from_key(key: &Key, width: f64) -> Option<f64> {
    match key {
        Key::ArrowLeft => Some(bounded(width + KEY_STEP)),
        Key::ArrowRight => Some(bounded(width - KEY_STEP)),
        Key::Home => Some(MAX_WIDTH),
        Key::End => Some(MIN_WIDTH),
        _ => None,
    }
}

/// A script of this file with the pointer of `event` written into it.
fn pointer_script_of(source: &str, event: &PointerEvent) -> String {
    let point = event.client_coordinates();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let pointer = event.pointer_id().to_string();
    let script = source.replace("__X__", &x);
    let script = script.replace("__Y__", &y);
    script.replace("__POINTER__", &pointer)
}

fn drag_script_of(event: &PointerEvent, width: f64) -> String {
    let script = pointer_script_of(DRAG, event);
    let script = script.replace("__WIDTH__", &width.to_string());
    let script = script.replace("__MIN__", &MIN_WIDTH.to_string());
    script.replace("__MAX__", &MAX_WIDTH.to_string())
}

/// While it is dragged the width is written to the element it sits in. The builder hears about it
/// once, on release.
#[component]
pub fn ResizeHandle(width: f64, on_width_change: EventHandler<f64>) -> Element {
    let start_drag = move |event: PointerEvent| {
        let script = drag_script_of(&event, width);
        let mut running = document::eval(&script);
        spawn(async move {
            let Ok(next) = running.recv::<f64>().await else {
                return;
            };
            on_width_change.call(next.round());
        });
    };
    let resize_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let Some(next) = width_from_key(&key, width) else {
            return;
        };
        event.prevent_default();
        on_width_change.call(next);
    };
    rsx! {
        div {
            role: "separator",
            tabindex: "0",
            aria_orientation: "vertical",
            aria_label: "Resize the canvas and the inspector",
            aria_valuemin: "{MIN_WIDTH}",
            aria_valuemax: "{MAX_WIDTH}",
            aria_valuenow: "{width}",
            onpointerdown: start_drag,
            ondoubleclick: move |_| on_width_change.call(DEFAULT_WIDTH),
            onkeydown: resize_with_keys,
            class: HANDLE,
            span { class: HANDLE_LINE }
        }
    }
}

fn panel_of(is_open: bool) -> &'static str {
    if is_open {
        return "translate-y-0";
    }
    "translate-y-[calc(100%+1rem)]"
}

/// Dioxus writes `inert="false"` for `false`, which the browser reads as inert too, so an open
/// sheet has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

/// The sheet follows the finger while it is pulled, without easing.
fn pull_style_of(pull: Option<f64>) -> Option<String> {
    let distance = pull?;
    let style = format!("transition:none;translate:0 {distance}px");
    Some(style)
}

/// Escape pressed in the panel itself. The list of a select opened from it is drawn elsewhere on
/// the page and closes on its own Escape, which goes no further, so the key alone says it.
pub fn is_own_escape(event: &KeyboardEvent) -> bool {
    event.key() == Key::Escape
}

/// Drawn inside the block, over the lower part of the canvas, which stays in use above it. Its
/// grip follows the finger and closes the sheet when it is pulled far enough.
#[component]
pub fn BottomSheet(
    id: String,
    is_open: bool,
    label: &'static str,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    let mut start_y = use_hook(|| CopyValue::new(None::<f64>));
    let mut pulled = use_hook(|| CopyValue::new(0.0_f64));
    let mut pull = use_signal(|| None::<f64>);
    let start_pull = move |event: PointerEvent| {
        let script = pointer_script_of(CAPTURE, &event);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
        let point = event.client_coordinates();
        start_y.set(Some(point.y));
        pulled.set(0.0);
    };
    let follow_pull = move |event: PointerEvent| {
        let Some(origin) = start_y.cloned() else {
            return;
        };
        let point = event.client_coordinates();
        let distance = 0.0_f64.max(point.y - origin);
        pulled.set(distance);
        pull.set(Some(distance));
    };
    let end_pull = move |_: PointerEvent| {
        let was_pulling = start_y.cloned().is_some();
        start_y.set(None);
        if !was_pulling {
            return;
        }
        pull.set(None);
        if pulled.cloned() > CLOSE_AFTER_PX {
            pulled.set(0.0);
            on_close.call(());
        }
    };
    // A press on the grip closes the sheet. The click that ends a pull does not.
    let close_from_grip = move |_: MouseEvent| {
        let was_pulled = pulled.cloned() > PRESS_SLOP_PX;
        pulled.set(0.0);
        if !was_pulled {
            on_close.call(());
        }
    };
    let close_on_escape = move |event: KeyboardEvent| {
        if is_own_escape(&event) {
            on_close.call(());
        }
    };
    let class = cn(&[SHEET, panel_of(is_open)]);
    let style = pull_style_of(pull());
    rsx! {
        div {
            id,
            role: "dialog",
            aria_label: label,
            inert: inert_of(!is_open),
            onkeydown: close_on_escape,
            style,
            class,
            button {
                r#type: "button",
                aria_label: "Close {label}",
                onclick: close_from_grip,
                onpointerdown: start_pull,
                onpointermove: follow_pull,
                onpointerup: end_pull,
                onpointercancel: end_pull,
                class: GRIP,
                span { class: "bg-foreground/20 group-focus-visible/grip:bg-primary h-1 w-9 rounded-full" }
            }
            {children}
        }
    }
}
