use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

fn is_hold_key(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    HOLD_KEYS.contains(&key.as_str())
}

fn demo_press_of(is_demo_holding: bool) -> &'static str {
    if is_demo_holding {
        return "scale-[0.97]";
    }
    ""
}

fn start_hold(is_holding: RwSignal<bool>) {
    if is_holding.get_untracked() {
        return;
    }
    is_holding.set(true);
}

fn stop_hold(is_holding: RwSignal<bool>) {
    is_holding.set(false);
}

/// A destructive action that asks for intent: two seconds pressed fill the pill, a release
/// drains it in 200ms. `hint` is read after the label: what holding does, and for how long. While
/// `is_demo_holding`, the demonstration holds the button down: the fill runs as it would under a
/// finger.
#[component]
pub fn HoldButton(
    label: &'static str,
    hint: String,
    #[prop(into)] is_demo_holding: Signal<bool>,
    #[prop(into)] on_complete: Callback<()>,
) -> impl IntoView {
    let is_holding = RwSignal::new(false);
    let hint_id = use_id();
    let described_by = hint_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_filling = Signal::derive(move || {
        let is_held = is_holding.get();
        let is_demo_held = is_demo_holding.get();
        is_held || is_demo_held
    });
    let fill_class = move || fill_class_of(is_filling.get(), should_reduce_motion.get());
    let shown_label = Signal::derive(move || label_of(is_filling.get(), label).to_string());
    let button_class = Signal::derive(move || {
        let demo_press = demo_press_of(is_demo_holding.get());
        cn(&[HOLD_BUTTON, demo_press])
    });
    // The hold completes after two seconds; letting go earlier, or leaving, clears it.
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
    let press_pointer = move |event: ev::PointerEvent| {
        let is_main_button = event.button() == 0;
        if is_main_button {
            start_hold(is_holding);
        }
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if !is_hold_key(&event) {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            start_hold(is_holding);
        }
    };
    let release_key = move |event: ev::KeyboardEvent| {
        if is_hold_key(&event) {
            stop_hold(is_holding);
        }
    };
    let keep_menu_away = move |event: ev::MouseEvent| event.prevent_default();
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            class=button_class
            attr:aria-describedby=described_by
            on_pointer_down=press_pointer
            on_key_down=press_key
            on_key_up=release_key
            on:pointerup=move |_| stop_hold(is_holding)
            on:pointerleave=move |_| stop_hold(is_holding)
            on:pointercancel=move |_| stop_hold(is_holding)
            on:blur=move |_| stop_hold(is_holding)
            on:contextmenu=keep_menu_away
        >
            <span aria-hidden="true" class=fill_class />
            <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width content_class="relative flex">
                <Swap swap_key=shown_label>{move || shown_label.get()}</Swap>
            </AnimatedSize>
        </Button>
        <span id=hint_id class="sr-only">
            {hint}
        </span>
    }
}
