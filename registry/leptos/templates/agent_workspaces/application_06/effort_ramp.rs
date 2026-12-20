use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;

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

fn is_rtl(element: &Element) -> bool {
    let styles = window().get_computed_style(element).ok().flatten();
    let Some(styles) = styles else {
        return false;
    };
    let direction = styles.get_property_value("direction").unwrap_or_default();
    direction == "rtl"
}

fn effort_at_pointer(element: &Element, client_x: f64) -> Effort {
    let rect = element.get_bounding_client_rect();
    let mut offset = client_x - rect.left();
    if is_rtl(element) {
        offset = rect.right() - client_x;
    }
    let cells = (offset - PAD_PX) / CELL_PX;
    effort_of(cells + 0.5)
}

fn forward_key_of(is_flipped: bool) -> &'static str {
    if is_flipped {
        return "ArrowLeft";
    }
    "ArrowRight"
}

fn back_key_of(is_flipped: bool) -> &'static str {
    if is_flipped {
        return "ArrowRight";
    }
    "ArrowLeft"
}

fn effort_after_key(key: &str, is_flipped: bool, current: Effort) -> Option<Effort> {
    let level = f64::from(current);
    let is_forward = key == forward_key_of(is_flipped) || key == "ArrowUp";
    let is_back = key == back_key_of(is_flipped) || key == "ArrowDown";
    if is_forward {
        return Some(effort_of(level + 1.0));
    }
    if is_back {
        return Some(effort_of(level - 1.0));
    }
    if key == "Home" {
        return Some(1);
    }
    if key == "End" {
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

fn dot_of(level: Effort, value: Signal<Effort>) -> impl IntoView {
    let dot_class = move || dot_class_of(level, value.get());
    view! {
        <span aria-hidden="true" class="relative flex h-7 w-4 items-center justify-center">
            <span class=dot_class></span>
        </span>
    }
}

/// How hard the agent thinks, as five dots a ring slides over: dragged,
/// pressed or moved with the arrow keys.
#[component]
pub fn EffortRamp(
    #[prop(into)] value: Signal<Effort>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_value_change: Callback<Effort>,
) -> impl IntoView {
    let slider = NodeRef::<Div>::new();
    let is_dragging = StoredValue::new(false);
    let word = Signal::derive(move || effort_word_of(value.get()).to_string());
    let change = move |next: Effort| {
        if next != value.get_untracked() {
            on_value_change.run(next);
        }
    };
    let change_at = move |client_x: i32| {
        let Some(element) = slider.get_untracked() else {
            return;
        };
        let next = effort_at_pointer(&element, f64::from(client_x));
        change(next);
    };
    let start_drag = move |event: ev::PointerEvent| {
        if let Some(element) = slider.get_untracked() {
            let _ = element.set_pointer_capture(event.pointer_id());
        }
        is_dragging.set_value(true);
        change_at(event.client_x());
    };
    let drag = move |event: ev::PointerEvent| {
        if !is_dragging.get_value() {
            return;
        }
        change_at(event.client_x());
    };
    let end_drag = move |_: ev::PointerEvent| is_dragging.set_value(false);
    let change_from_keys = move |event: ev::KeyboardEvent| {
        let element = slider.get_untracked();
        let is_flipped = element.is_some_and(|element| is_rtl(&element));
        let key = event.key();
        let next = effort_after_key(&key, is_flipped, value.get_untracked());
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        change(next);
    };
    let classes = move || {
        let press = pressed_quiet_of(is_pressed.get());
        cn(&[SLIDER, press])
    };
    let ring_style = move || ring_style_of(value.get());
    let value_now = move || value.get().to_string();
    let dots = EFFORTS.into_iter().map(|level| dot_of(level, value));
    let dots = dots.collect_view();
    let last = LAST_EFFORT.to_string();

    view! {
        <div class="flex items-center gap-1">
            <div
                node_ref=slider
                role="slider"
                tabindex="0"
                aria-label="Effort"
                aria-valuemin="1"
                aria-valuemax=last
                aria-valuenow=value_now
                aria-valuetext=move || word.get()
                data-effort="true"
                on:pointerdown=start_drag
                on:pointermove=drag
                on:pointerup=end_drag
                on:pointercancel=end_drag
                on:keydown=change_from_keys
                style=ring_style
                class=classes
            >
                <span aria-hidden="true" class=RING></span>
                {dots}
            </div>
            <span aria-hidden="true" class="text-muted-foreground hidden text-xs @md:inline">
                <WordRoll text=word labels=effort_words() />
            </span>
        </div>
    }
}
