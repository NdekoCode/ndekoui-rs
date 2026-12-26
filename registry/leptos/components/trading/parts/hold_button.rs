use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;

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
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into)] on_complete: Callback<()>,
) -> impl IntoView {
    let is_holding = RwSignal::new(false);
    Effect::new(move |_| {
        if !is_holding.get() {
            return;
        }
        let complete = move || {
            is_holding.set(false);
            on_complete.run(());
        };
        let timer = start_timeout(complete, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if !is_hold_key(&key) {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            is_holding.set(true);
        }
    };
    let start = move |_: ev::PointerEvent| is_holding.set(true);
    let release_key = move |_: ev::KeyboardEvent| is_holding.set(false);
    view! {
        <Button
            r#type="button"
            size=ButtonSize::Lg
            disabled=disabled
            class=HOLD
            on_pointer_down=start
            on_key_down=press_key
            on_key_up=release_key
            on:pointerup=move |_| is_holding.set(false)
            on:pointerleave=move |_| is_holding.set(false)
            on:pointercancel=move |_| is_holding.set(false)
            on:blur=move |_| is_holding.set(false)
            on:contextmenu=move |event: ev::MouseEvent| event.prevent_default()
        >
            <span aria-hidden="true" class=move || fill_class_of(is_holding.get())></span>
            <span class="relative">
                {move || label.with(|label| shown_label_of(is_holding.get(), label))}
            </span>
        </Button>
    }
}
