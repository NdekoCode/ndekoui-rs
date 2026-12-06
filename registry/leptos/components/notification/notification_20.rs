use std::time::Duration;

use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::toast::{self, ToastId, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const TOAST_DURATION_MS: f64 = 5000.0;
const TICK_MS: u64 = 100;

const BAR: &str =
    "bg-success h-full origin-left rounded-full transition-transform duration-100 ease-linear";

/// The bar's style for the share of the time left.
fn bar_style_of(remaining_ms: f64) -> String {
    let remaining_share = remaining_ms / TOAST_DURATION_MS;
    format!("transform:scaleX({remaining_share})")
}

/// The time left before the toast closes, counted down every tick while
/// not paused, from where the last pause left it. It closes the toast once
/// it reaches zero.
fn use_remaining_time(is_paused: Signal<bool>, toast_id: ToastId) -> ReadSignal<f64> {
    let remaining_ms = RwSignal::new(TOAST_DURATION_MS);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if is_paused.get() {
            return;
        }
        let started_at = now_ms();
        let remaining_at_start = remaining_ms.get_untracked();
        let elapsed_id = toast_id.clone();
        let tick = move || {
            let elapsed_ms = now_ms() - started_at;
            let left_ms = remaining_at_start - elapsed_ms;
            let next_remaining = left_ms.max(0.0);
            let previous = remaining_ms.get_untracked();
            remaining_ms.set(next_remaining);
            let has_run_out = next_remaining <= 0.0 && previous > 0.0;
            if has_run_out {
                toast::dismiss(elapsed_id.clone());
            }
        };
        let delay = Duration::from_millis(TICK_MS);
        let interval = set_interval_with_handle(tick, delay).ok();
        on_cleanup(move || {
            if let Some(interval) = interval {
                interval.clear();
            }
        });
    });
    remaining_ms.read_only()
}

/// The toast's content: it closes after 5 seconds, and its countdown waits
/// while it is hovered or holds the focus.
#[component]
fn TimedToast(toast_id: ToastId) -> impl IntoView {
    let is_hovered = RwSignal::new(false);
    let is_focus_within = RwSignal::new(false);
    let is_paused = Signal::derive(move || is_hovered.get() || is_focus_within.get());
    let remaining_ms = use_remaining_time(is_paused, toast_id.clone());
    let bar_style = move || bar_style_of(remaining_ms.get());
    let close = move |_| {
        toast::dismiss(toast_id.clone());
    };
    view! {
        // Focus moving between two of its controls leaves it and comes back
        // in the same task, so the countdown sees it stay.
        <div
            class="flex w-full gap-3 font-normal"
            on:pointerenter=move |_| is_hovered.set(true)
            on:pointerleave=move |_| is_hovered.set(false)
            on:focusin=move |_| is_focus_within.set(true)
            on:focusout=move |_| is_focus_within.set(false)
        >
            <StatusOrb tone=StatusOrbTone::Success />
            <div class="flex grow flex-col gap-3 pt-1.5">
                <div class="flex flex-col gap-0.5 text-[13px] leading-5">
                    <p class="text-foreground font-medium">"Homepage published"</p>
                    <p class="text-muted-foreground">
                        "Everyone visiting Atlas Redesign now sees the new version."
                    </p>
                </div>
                <div>
                    <Button size=ButtonSize::Sm on_click=close.clone()>
                        "Undo changes"
                    </Button>
                </div>
                <div aria-hidden="true" class="bg-foreground/10 h-1 overflow-hidden rounded-full">
                    <div style=bar_style class=BAR></div>
                </div>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Dismiss notification"
                class="text-muted-foreground -me-1.5 -mt-1.5"
                on_click=close
            >
                <XIcon />
            </Button>
        </div>
    }
}

fn render_timed_toast(toast_id: ToastId) -> impl IntoView {
    view! { <TimedToast toast_id=toast_id /> }
}

fn show_timed_toast() {
    let options = ToastOptions::new().duration(f64::INFINITY);
    toast::custom(render_timed_toast, options);
}

/// A custom toast that closes after 5 seconds and pauses while hovered.
#[component]
pub fn Notification20() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline on_click=move |_| show_timed_toast()>
            "Show toast with timer"
        </Button>
    }
}
