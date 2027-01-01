use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{TicketPercentIcon, XIcon};
use ndekoui_gpui::motion::{CubicBezier, Length, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::{Ticker, local_offset_ms, now_ms};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const SECOND_MS: u64 = 1000;

const SECONDS_PER_MINUTE: i64 = 60;

const SECONDS_PER_HOUR: i64 = 3600;

const EMPTY_DIGITS: &str = "--";

const COLLAPSE_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const DISMISS_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const COLLAPSE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
    exit_delay: 0.0,
};

fn timer_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .children_look(|look| {
            look.not_last(|look| look.border_r(theme().hairline).border_color(theme().border))
        })
        .flex()
        .h_7()
        .items_center()
        .rounded(theme().radius_md)
        .text_size(px(13.0))
        .tabular()
}

#[derive(Clone)]
struct Countdown {
    hours: String,
    minutes: String,
    seconds: String,
}

fn collapse_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    COLLAPSE_VARIANTS
}

async fn page_seconds_until_midnight() -> Option<i64> {
    let script = read_seconds_until_midnight_script();
    let received = script.recv::<i64>().await;
    received.ok()
}

fn two_digits(value: i64) -> String {
    format!("{value:02}")
}

fn countdown_of(remaining: Option<i64>) -> Countdown {
    let Some(remaining) = remaining else {
        return Countdown {
            hours: EMPTY_DIGITS.to_string(),
            minutes: EMPTY_DIGITS.to_string(),
            seconds: EMPTY_DIGITS.to_string(),
        };
    };
    let hours = remaining / SECONDS_PER_HOUR;
    let seconds_in_hour = remaining % SECONDS_PER_HOUR;
    let minutes = seconds_in_hour / SECONDS_PER_MINUTE;
    let seconds = remaining % SECONDS_PER_MINUTE;
    Countdown {
        hours: two_digits(hours),
        minutes: two_digits(minutes),
        seconds: two_digits(seconds),
    }
}

pub struct Banner10 {
    key: Key,
}

component!(Banner10);
ndekoui_gpui::default_new!(Banner10);

#[allow(dead_code)]
impl Banner10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_visible = use_signal(window, cx, || true);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let collapse_variants = collapse_variants_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_visible(), collapse_variants);
        let remaining = use_signal(window, cx, || None::<i64>);
        use_effect(window, cx, {
            let remaining = remaining.clone();
            move || {
                spawn({
                    let remaining = remaining.clone();
                    async move {
                        let mut ticker = Ticker::every_ms(SECOND_MS);
                        loop {
                            let read = page_seconds_until_midnight().await;
                            remaining.set(read);
                            let is_ticking = ticker.next().await;
                            if !is_ticking {
                                return;
                            }
                        }
                    }
                });
            }
        });
        let countdown = countdown_of(remaining());
        let dismiss = move |_| is_visible.set(false);
        if presence.is_mounted() {
            div()
                .look(
                    cn([
                        Look::new()
                            .bg(theme().primary.opacity(0.06))
                            .ring(theme().hairline, theme().primary.opacity(0.15))
                            .container()
                            .w_full()
                            .overflow_hidden()
                            .rounded(theme().radius_xl)
                            .dark(|look| look.bg(theme().primary.opacity(0.1))),
                        presence.look(),
                    ]),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .gap_2()
                                .px_4()
                                .py_3()
                                .at_container(px(576.0), |look| look.items_center()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_grow_1()
                                        .gap_3()
                                        .at_container(px(576.0), |look| look.items_center()),
                                )
                                .child(
                                    StatusOrb::new()
                                        .look(Look::new().m_1())
                                        .tone(StatusOrbTone::Brand)
                                        .glyph(
                                            TicketPercentIcon::new()
                                                .stroke_width(2.25)
                                                .into_any_element(),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_grow_1()
                                                .flex_col()
                                                .justify_between()
                                                .gap_3()
                                                .at_container(
                                                    px(576.0),
                                                    |look| look.flex_row().items_center(),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new().flex().flex_col().gap_0p5().text_size(px(13.0)),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                        .child("Spring sale ends at midnight"),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().text_color(theme().muted_foreground))
                                                        .child("Annual plans are 30% off until the end of the day."),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_wrap().items_center().gap_3())
                                                .child(
                                                    div()
                                                        .look(timer_look())
                                                        .role(Role::Timer)
                                                        .child(
                                                            html::inline()
                                                                .look(Look::new().px_2())
                                                                .child(countdown.hours.clone())
                                                                .child(
                                                                    div()
                                                                        .look(Look::new().text_color(theme().muted_foreground))
                                                                        .child("h"),
                                                                ),
                                                        )
                                                        .child(
                                                            html::inline()
                                                                .look(Look::new().px_2())
                                                                .child(countdown.minutes.clone())
                                                                .child(
                                                                    div()
                                                                        .look(Look::new().text_color(theme().muted_foreground))
                                                                        .child("m"),
                                                                ),
                                                        )
                                                        .child(
                                                            html::inline()
                                                                .look(Look::new().px_2())
                                                                .child(countdown.seconds.clone())
                                                                .child(
                                                                    div()
                                                                        .look(Look::new().text_color(theme().muted_foreground))
                                                                        .child("s"),
                                                                ),
                                                        ),
                                                )
                                                .child(Button::new().size(ButtonSize::Sm).child("Buy now")),
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .mr_neg_2()
                                        .at_container(px(576.0), |look| look.my_neg_0p5()),
                                )
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label("Dismiss banner")
                                .on_click(dismiss)
                                .child(XIcon::new().look(Look::new().opacity(0.6))),
                        ),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

const DAY_SECONDS: i64 = 86_400;

fn read_seconds_until_midnight_script() -> Script {
    Script::run(|item| async move {
        let now = now_ms();
        let here_ms = now + local_offset_ms(now);
        let seconds = (here_ms / 1000.0).floor() as i64;
        let since_midnight = seconds.rem_euclid(DAY_SECONDS);
        let _ = item.send(DAY_SECONDS - since_midnight);
    })
}
