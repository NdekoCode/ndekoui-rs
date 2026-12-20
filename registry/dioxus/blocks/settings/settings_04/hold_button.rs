use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::session::HOLD_MS;

const HOLDING_LABEL: &str = "Keep holding";

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const HOLD_BUTTON: &str =
    "text-destructive-ink touch-none overflow-hidden select-none [-webkit-touch-callout:none]";

const FILL: &str = "bg-destructive/15 absolute inset-0";

const FADE_FILL: &str = "opacity-0 transition-opacity duration-200";

const FADE_FILL_HOLDING: &str = "opacity-100 duration-[2000ms] ease-linear";

const SCALE_FILL: &str = "origin-left scale-x-0 transition-[scale] duration-200 ease-(--ease-out-strong) rtl:origin-right";

const SCALE_FILL_HOLDING: &str = "scale-x-100 duration-[2000ms] ease-linear";

/// The resting fill and what holding adds to it: the fill crosses the pill on a transform;
/// reduced motion keeps the same two seconds as a fade.
fn fill_parts_of(should_reduce_motion: bool) -> [&'static str; 2] {
    if should_reduce_motion {
        return [FADE_FILL, FADE_FILL_HOLDING];
    }
    [SCALE_FILL, SCALE_FILL_HOLDING]
}

fn filling_part_of(is_filling: bool, filling: &'static str) -> &'static str {
    if is_filling {
        return filling;
    }
    ""
}

fn fill_class_of(is_filling: bool, should_reduce_motion: bool) -> String {
    let [resting, filling] = fill_parts_of(should_reduce_motion);
    let shown_filling = filling_part_of(is_filling, filling);
    let fill = cn(&[resting, shown_filling]);
    cn(&[FILL, &fill])
}

fn label_of(is_filling: bool, label: &'static str) -> &'static str {
    if is_filling {
        return HOLDING_LABEL;
    }
    label
}

fn is_hold_key(event: &KeyboardEvent) -> bool {
    let key = event.key().to_string();
    HOLD_KEYS.contains(&key.as_str())
}

fn demo_press_of(is_demo_holding: bool) -> &'static str {
    if is_demo_holding {
        return "scale-[0.97]";
    }
    ""
}

fn start_hold(mut is_holding: Signal<bool>) {
    let is_held = *is_holding.peek();
    if is_held {
        return;
    }
    is_holding.set(true);
}

fn stop_hold(mut is_holding: Signal<bool>) {
    is_holding.set(false);
}

/// A destructive action that asks for intent: two seconds pressed fill the pill, a release
/// drains it in 200ms. `hint` is read after the label: what holding does, and for how long. While
/// `is_demo_holding`, the demonstration holds the button down: the fill runs as it would under a
/// finger.
#[component]
pub fn HoldButton(
    label: &'static str,
    #[props(into)] hint: String,
    is_demo_holding: bool,
    on_complete: EventHandler<()>,
) -> Element {
    let mut is_holding = use_signal(|| false);
    let hint_id = use_id();
    let described_by = hint_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_held = is_holding();
    let is_filling = is_held || is_demo_holding;
    let fill_class = fill_class_of(is_filling, should_reduce_motion());
    let shown_label = label_of(is_filling, label);
    let demo_press = demo_press_of(is_demo_holding);
    let button_class = cn(&[HOLD_BUTTON, demo_press]);
    // The hold completes after two seconds; letting go earlier, or leaving, clears it.
    use_cleanup_effect(move || {
        if !is_holding() {
            return;
        }
        let complete = move || {
            is_holding.set(false);
            on_complete.call(());
        };
        let timer = start_timeout(complete, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    let press_pointer = move |event: PointerEvent| {
        let is_main_button = event.trigger_button() == Some(MouseButton::Primary);
        if is_main_button {
            start_hold(is_holding);
        }
    };
    let press_key = move |event: KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if !event.is_auto_repeating() {
            start_hold(is_holding);
        }
    };
    let release_key = move |event: KeyboardEvent| {
        if is_hold_key(&event) {
            stop_hold(is_holding);
        }
    };
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            class: button_class,
            "aria-describedby": described_by,
            onpointerdown: press_pointer,
            onpointerup: move |_| stop_hold(is_holding),
            onpointerleave: move |_| stop_hold(is_holding),
            onpointercancel: move |_| stop_hold(is_holding),
            onkeydown: press_key,
            onkeyup: release_key,
            onblur: move |_| stop_hold(is_holding),
            oncontextmenu: move |event: MouseEvent| event.prevent_default(),
            span { "aria-hidden": "true", class: fill_class }
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex",
                Swap { swap_key: shown_label, "{shown_label}" }
            }
        }
        span { id: hint_id, class: "sr-only", "{hint}" }
    }
}
