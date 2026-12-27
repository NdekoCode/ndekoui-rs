use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use crate::components::ui::button::{Button, ButtonSize};

const HOLD_MS: u64 = 1200;

const HOLD: &str =
    "relative w-full touch-none overflow-hidden select-none [-webkit-touch-callout:none]";

const FILL: &str = "absolute inset-0 bg-primary-foreground/25 [clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong) motion-reduce:opacity-0 motion-reduce:transition-opacity motion-reduce:[clip-path:none]";

const FILL_HOLDING: &str =
    "[clip-path:inset(0_0_0_0)] duration-[1200ms] ease-linear motion-reduce:opacity-100";

fn is_hold_key(key: &str) -> bool {
    let is_enter = key == "Enter";
    let is_space = key == " ";
    is_enter || is_space
}

fn fill_class_of(is_holding: bool) -> String {
    if is_holding {
        return cn(&[FILL, FILL_HOLDING]);
    }
    FILL.to_string()
}

fn shown_label_of(is_holding: bool, label: &str) -> String {
    if is_holding {
        return "Keep holding".to_string();
    }
    label.to_string()
}

#[component]
pub fn HoldButton(
    #[props(into)] label: String,
    #[props(default)] disabled: bool,
    on_complete: EventHandler<()>,
) -> Element {
    let mut is_holding = use_signal(|| false);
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
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if !is_hold_key(&key) {
            return;
        }
        event.prevent_default();
        if !event.is_auto_repeating() {
            is_holding.set(true);
        }
    };
    rsx! {
        Button {
            r#type: "button",
            size: ButtonSize::Lg,
            disabled,
            class: HOLD,
            onpointerdown: move |_| is_holding.set(true),
            onpointerup: move |_| is_holding.set(false),
            onpointerleave: move |_| is_holding.set(false),
            onpointercancel: move |_| is_holding.set(false),
            onkeydown: press_key,
            onkeyup: move |_| is_holding.set(false),
            onblur: move |_| is_holding.set(false),
            oncontextmenu: move |event: MouseEvent| event.prevent_default(),
            span { "aria-hidden": "true", class: fill_class_of(is_holding()) }
            span { class: "relative", {shown_label_of(is_holding(), &label)} }
        }
    }
}
