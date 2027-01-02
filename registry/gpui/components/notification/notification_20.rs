use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Ticker, now_ms};
use ndekoui_gpui::toast::{ToastId, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};

const TOAST_DURATION_MS: f64 = 5000.0;
const TICK_MS: u64 = 100;

const TICK_SECONDS: f64 = TICK_MS as f64 / 1000.0;

async fn count_down(remaining_ms: Signal<f64>, toast_id: ToastId) {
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

fn stop(counter: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *counter.write());
    if let Some(task) = running {
        task.cancel();
    }
}

#[track_caller]
fn use_remaining_time(
    window: &mut Window,
    cx: &mut App,
    is_paused: bool,
    toast_id: ToastId,
) -> f64 {
    let remaining_ms = use_signal(window, cx, || TOAST_DURATION_MS);
    let counter = use_hook(window, cx, || CopyValue::new(None::<Task>));
    use_reactive_effect(window, cx, (is_paused,), {
        let counter = counter.clone();
        let remaining_ms = remaining_ms.clone();
        move |(is_paused,)| {
            stop(counter);
            if is_paused {
                return;
            }
            let task = spawn(count_down(remaining_ms, toast_id.clone()));
            counter.set(Some(task));
        }
    });
    use_drop(window, cx, move || stop(counter));
    remaining_ms()
}

struct TimedToast {
    key: Key,
    toast_id: ToastId,
}

component!(TimedToast);

impl TimedToast {
    #[track_caller]
    pub fn new(toast_id: ToastId) -> Self {
        Self {
            key: Key::here(),
            toast_id,
        }
    }
}

impl RenderOnce for TimedToast {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { toast_id, .. } = self;

        let is_hovered = use_signal(window, cx, || false);
        let is_focus_within = use_signal(window, cx, || false);
        let is_paused = is_hovered() || is_focus_within();
        let remaining_ms = use_remaining_time(window, cx, is_paused, toast_id.clone());
        let remaining_share = remaining_ms / TOAST_DURATION_MS;
        let undo_id = toast_id.clone();
        let undo = move |_| {
            toast::dismiss(undo_id.clone());
        };
        let close = move |_| {
            toast::dismiss(toast_id.clone());
        };
        html::tag()
            .look(Look::new().flex().w_full().gap_3().font_weight(FontWeight::NORMAL))
            .on_pointer_enter({
                let is_hovered = is_hovered.clone();
                move |_| is_hovered.set(true)
            })
            .on_pointer_leave(move |_| is_hovered.set(false))
            .on_focus_in({
                let is_focus_within = is_focus_within.clone();
                move |_| is_focus_within.set(true)
            })
            .on_focus_out(move |_| is_focus_within.set(false))
            .child(StatusOrb::new().tone(StatusOrbTone::Success))
            .child(
                div()
                    .look(Look::new().flex().flex_grow_1().flex_col().gap_3().pt_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Homepage published"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(
                                        "Everyone visiting Atlas Redesign now sees the new version.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .on_click(undo)
                                    .child("Undo changes"),
                            ),
                    ),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mr_neg_1p5()
                            .mt_neg_1p5()
                            .rounded_full(),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Dismiss notification")
                    .on_click(close)
                    .child(
                        TimerRing::new()
                            .look(Look::new().text_color(theme().success))
                            .size(TimerRingSize::Around)
                            .share(remaining_share)
                            .seconds(TICK_SECONDS),
                    )
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
    }
}

fn render_timed_toast(toast_id: ToastId) -> AnyElement {
    TimedToast::new(toast_id).into_any_element()
}

fn show_timed_toast() {
    let options = ToastOptions::new().duration(f64::INFINITY);
    toast::custom(render_timed_toast, options);
}

pub struct Notification20 {
    key: Key,
}

component!(Notification20);
ndekoui_gpui::default_new!(Notification20);

#[allow(dead_code)]
impl Notification20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification20 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Outline)
            .on_click(move |_| show_timed_toast())
            .child("Show toast with timer")
    }
}
