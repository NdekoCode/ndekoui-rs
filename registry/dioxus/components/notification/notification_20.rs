use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::time::{Ticker, now_ms};
use ndekoui_dioxus::toast::{self, ToastId, ToastOptions};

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

/// Counts the time left down every tick, from where the last pause left
/// it, and closes the toast once it reaches zero, until the task is
/// cancelled.
async fn count_down(mut remaining_ms: Signal<f64>, toast_id: ToastId) {
    let started_at = now_ms();
    let remaining_at_start = *remaining_ms.peek();
    let mut ticker = Ticker::every_ms(TICK_MS);
    while ticker.next().await {
        let elapsed_ms = now_ms() - started_at;
        let left_ms = remaining_at_start - elapsed_ms;
        let next_remaining = left_ms.max(0.0);
        remaining_ms.set(next_remaining);
        if next_remaining <= 0.0 {
            toast::dismiss(toast_id.clone());
            return;
        }
    }
}

fn stop(mut counter: CopyValue<Option<Task>>) {
    let running = counter.take();
    if let Some(task) = running {
        task.cancel();
    }
}

/// The time left before the toast closes, counted down while not paused.
fn use_remaining_time(is_paused: bool, toast_id: ToastId) -> f64 {
    let remaining_ms = use_signal(|| TOAST_DURATION_MS);
    let mut counter = use_hook(|| CopyValue::new(None::<Task>));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_paused,), move |(is_paused,)| {
        stop(counter);
        if is_paused {
            return;
        }
        let task = spawn(count_down(remaining_ms, toast_id.clone()));
        counter.set(Some(task));
    });
    use_effect(follow);
    use_drop(move || stop(counter));
    remaining_ms()
}

/// The toast's content: it closes after 5 seconds, and its countdown waits
/// while it is hovered or holds the focus.
#[component]
fn TimedToast(toast_id: ToastId) -> Element {
    let mut is_hovered = use_signal(|| false);
    let mut is_focus_within = use_signal(|| false);
    let is_paused = is_hovered() || is_focus_within();
    let remaining_ms = use_remaining_time(is_paused, toast_id.clone());
    let bar_style = bar_style_of(remaining_ms);
    let undo_id = toast_id.clone();
    let undo = move |_| {
        toast::dismiss(undo_id.clone());
    };
    let close = move |_| {
        toast::dismiss(toast_id.clone());
    };
    rsx! {
        // Focus moving between two of its controls leaves it and comes back
        // in the same task, so the countdown sees it stay.
        div {
            class: "flex w-full gap-3 font-normal",
            onpointerenter: move |_| is_hovered.set(true),
            onpointerleave: move |_| is_hovered.set(false),
            onfocusin: move |_| is_focus_within.set(true),
            onfocusout: move |_| is_focus_within.set(false),
            StatusOrb { tone: StatusOrbTone::Success }
            div { class: "flex grow flex-col gap-3 pt-1.5",
                div { class: "flex flex-col gap-0.5 text-[13px] leading-5",
                    p { class: "text-foreground font-medium", "Homepage published" }
                    p { class: "text-muted-foreground",
                        "Everyone visiting Atlas Redesign now sees the new version."
                    }
                }
                div {
                    Button { size: ButtonSize::Sm, onclick: undo, "Undo changes" }
                }
                div {
                    aria_hidden: "true",
                    class: "bg-foreground/10 h-1 overflow-hidden rounded-full",
                    div { style: bar_style, class: BAR }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Dismiss notification",
                class: "text-muted-foreground -me-1.5 -mt-1.5",
                onclick: close,
                XIcon {}
            }
        }
    }
}

fn render_timed_toast(toast_id: ToastId) -> Element {
    rsx! {
        TimedToast { toast_id }
    }
}

fn show_timed_toast() {
    let options = ToastOptions::new().duration(f64::INFINITY);
    toast::custom(render_timed_toast, options);
}

/// A custom toast that closes after 5 seconds and pauses while hovered.
#[component]
pub fn Notification20() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            onclick: move |_| show_timed_toast(),
            "Show toast with timer"
        }
    }
}
