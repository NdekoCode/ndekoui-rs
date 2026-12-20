use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{EFFORT_WORDS, EFFORTS, Effort, effort_word_of};

const CELL_PX: f64 = 16.0;

const PAD_PX: f64 = 4.0;

const RING_PX: f64 = 20.0;

const LAST_EFFORT: Effort = 5;

const SLIDER: &str = "focus-visible:ring-ring/25 relative flex h-7 cursor-pointer touch-none items-center rounded-full px-1 transition-[scale,background-color] duration-150 outline-none select-none focus-visible:ring-[3px]";

const RING: &str = "ring-primary/35 pointer-events-none absolute start-0 top-1/2 -mt-2.5 size-5 translate-x-(--ring-x) rounded-full ring-2 transition-[translate] duration-200 ease-(--ease-out-strong) rtl:-translate-x-(--ring-x)";

const DOT: &str =
    "rounded-full transition-[background-color,scale] duration-150 ease-(--ease-out-strong)";

/// Keeps the pointer on the ramp under it while it drags, as
/// `setPointerCapture` does in React.
const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
const ramp = point?.closest('[data-effort]');
try {
  ramp?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

/// The left edge of the ramp, read when a drag starts.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RampBox {
    left: f64,
}

fn effort_words() -> Vec<String> {
    let words = EFFORT_WORDS.map(String::from);
    Vec::from(words)
}

fn dot_size_of(level: Effort) -> &'static str {
    match level {
        1 => "size-1",
        2 => "size-1.5",
        4 => "size-2.5",
        5 => "size-3",
        _ => "size-2",
    }
}

fn dot_tone_of(is_filled: bool) -> &'static str {
    if is_filled {
        return "bg-primary";
    }
    "bg-foreground/20"
}

fn dot_scale_of(is_current: bool) -> &'static str {
    if is_current {
        return "scale-125";
    }
    ""
}

fn dot_class_of(level: Effort, value: Effort) -> String {
    let tone = dot_tone_of(level <= value);
    let scale = dot_scale_of(level == value);
    cn(&[DOT, dot_size_of(level), tone, scale])
}

fn effort_of(position: f64) -> Effort {
    let rounded = position.round();
    let bounded = rounded.clamp(1.0, f64::from(LAST_EFFORT));
    bounded as Effort
}

/// Dioxus reads no computed style, so the ramp is read left to right.
fn effort_at(client_x: f64, ramp: RampBox) -> Effort {
    let offset = client_x - ramp.left;
    let cells = (offset - PAD_PX) / CELL_PX;
    effort_of(cells + 0.5)
}

fn effort_after_key(key: &Key, current: Effort) -> Option<Effort> {
    let level = f64::from(current);
    let is_forward = matches!(key, Key::ArrowRight | Key::ArrowUp);
    let is_back = matches!(key, Key::ArrowLeft | Key::ArrowDown);
    if is_forward {
        return Some(effort_of(level + 1.0));
    }
    if is_back {
        return Some(effort_of(level - 1.0));
    }
    if *key == Key::Home {
        return Some(1);
    }
    if *key == Key::End {
        return Some(LAST_EFFORT);
    }
    None
}

fn ring_style_of(effort: Effort) -> String {
    let steps = f64::from(effort) - 1.0;
    let cell_start = PAD_PX + steps * CELL_PX;
    let centring = (CELL_PX - RING_PX) / 2.0;
    let x = cell_start + centring;
    format!("--ring-x:{x}px")
}

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let pointer = event.pointer_id().to_string();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let with_x = CAPTURE.replace("__X__", &x);
    let with_y = with_x.replace("__Y__", &y);
    let script = with_y.replace("__POINTER__", &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

async fn ramp_box_of(ramp: Option<Rc<MountedData>>) -> Option<RampBox> {
    let ramp = ramp?;
    let rect = ramp.get_client_rect().await.ok()?;
    let left = rect.origin.x;
    Some(RampBox { left })
}

/// How hard the agent thinks, as five dots a ring slides over: dragged,
/// pressed or moved with the arrow keys.
#[component]
pub fn EffortRamp(
    value: Effort,
    is_pressed: bool,
    on_value_change: EventHandler<Effort>,
) -> Element {
    let mut ramp = use_signal(|| None::<Rc<MountedData>>);
    let mut ramp_box = use_signal(|| None::<RampBox>);
    let word = effort_word_of(value);
    let change = move |next: Effort| {
        if next != value {
            on_value_change.call(next);
        }
    };
    let start_drag = move |event: PointerEvent| {
        capture_pointer(&event);
        let client_x = event.client_coordinates().x;
        let mounted = ramp.peek().clone();
        spawn(async move {
            let Some(found) = ramp_box_of(mounted).await else {
                return;
            };
            ramp_box.set(Some(found));
            let next = effort_at(client_x, found);
            change(next);
        });
    };
    let drag = move |event: PointerEvent| {
        let found = *ramp_box.peek();
        let Some(found) = found else {
            return;
        };
        let client_x = event.client_coordinates().x;
        let next = effort_at(client_x, found);
        change(next);
    };
    let end_drag = move |_: PointerEvent| ramp_box.set(None);
    let change_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let next = effort_after_key(&key, value);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        change(next);
    };
    let press = pressed_quiet_of(is_pressed);
    let classes = cn(&[SLIDER, press]);

    rsx! {
        div { class: "flex items-center gap-1",
            div {
                role: "slider",
                tabindex: "0",
                "aria-label": "Effort",
                "aria-valuemin": "1",
                "aria-valuemax": "{LAST_EFFORT}",
                "aria-valuenow": "{value}",
                "aria-valuetext": word,
                "data-effort": "true",
                onmounted: move |event| ramp.set(Some(event.data())),
                onpointerdown: start_drag,
                onpointermove: drag,
                onpointerup: end_drag,
                onpointercancel: end_drag,
                onkeydown: change_from_keys,
                style: ring_style_of(value),
                class: classes,
                span { "aria-hidden": "true", class: RING }
                for level in EFFORTS {
                    span {
                        key: "{level}",
                        "aria-hidden": "true",
                        class: "relative flex h-7 w-4 items-center justify-center",
                        span { class: dot_class_of(level, value) }
                    }
                }
            }
            span {
                "aria-hidden": "true",
                class: "text-muted-foreground hidden text-xs @md:inline",
                WordRoll { text: word, labels: effort_words() }
            }
        }
    }
}
