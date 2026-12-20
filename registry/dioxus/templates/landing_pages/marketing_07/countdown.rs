use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::settle::SettleItem;

use super::data::{LAUNCH, LAUNCH_ANCHOR};
use super::flap_digit::FlapDigit;
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

const SECOND_MS: f64 = 1000.0;

const MINUTE_MS: f64 = 60.0 * SECOND_MS;

const HOUR_MS: f64 = 60.0 * MINUTE_MS;

const DAY_MS: f64 = 24.0 * HOUR_MS;

const MAX_DAYS: f64 = 99.0;

const TICK_MS: u64 = 1000;

/// Days, hours, minutes and seconds to the launch.
type Parts = [u32; 4];

/// The time left, in its units. All zeros until the browser has a clock,
/// so the page and its first paint agree.
fn parts_of(now: f64) -> Parts {
    if now == 0.0 {
        return [0; 4];
    }
    let remaining = (LAUNCH.at - now).max(0.0);
    let days = (remaining / DAY_MS).floor().min(MAX_DAYS);
    let since_day = remaining % DAY_MS;
    let hours = (since_day / HOUR_MS).floor();
    let since_hour = remaining % HOUR_MS;
    let minutes = (since_hour / MINUTE_MS).floor();
    let since_minute = remaining % MINUTE_MS;
    let seconds = (since_minute / SECOND_MS).floor();
    let days = days as u32;
    let hours = hours as u32;
    let minutes = minutes as u32;
    let seconds = seconds as u32;
    [days, hours, minutes, seconds]
}

fn spoken_of(parts: &Parts) -> String {
    let [days, hours, minutes, _] = *parts;
    format!("{days} days, {hours} hours and {minutes} minutes to the launch")
}

/// One unit of the countdown: its two digits over its name.
#[component]
fn FlapUnit(value: u32, label: &'static str) -> Element {
    let tens = value / 10;
    let units = value % 10;
    rsx! {
        div { class: "flex flex-col items-center gap-2",
            div { class: "flex gap-1", "aria-hidden": "true",
                FlapDigit { value: tens }
                FlapDigit { value: units }
            }
            p { class: "text-muted-foreground text-xs", "{label}" }
        }
    }
}

/// The split-flap clock to the launch, ticking each second while it is on
/// screen, and a line once the cards ship.
#[component]
fn Flaps() -> Element {
    let mut is_in_view = use_signal(|| false);
    let now = use_now(TICK_MS, is_in_view());
    let current = now();
    let parts = parts_of(current);
    let spoken = spoken_of(&parts);
    let is_over = current >= LAUNCH.at;
    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            onvisible: move |event| {
                let is_on_screen = event.is_intersecting().unwrap_or_default();
                is_in_view.set(is_on_screen);
            },
            div {
                role: "timer",
                "aria-label": spoken,
                class: "flex justify-center gap-3 @sm:gap-5",
                for (index, label) in LAUNCH.units.into_iter().enumerate() {
                    FlapUnit { key: "{label}", value: parts[index], label }
                }
            }
            if is_over {
                p { class: "text-muted-foreground text-sm", "{LAUNCH.launched}" }
            }
        }
    }
}

/// The launch section: when the cards ship, a split-flap countdown to that
/// moment, and the button to reserve one.
#[component]
pub fn Countdown() -> Element {
    rsx! {
        section {
            id: LAUNCH_ANCHOR,
            class: "relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-24 @5xl:px-8",
            PopShape {
                kind: ShapeKind::Circle,
                series: SeriesSlot::Three,
                class: "top-10 right-6 size-12 @3xl:top-20 @3xl:right-28 @3xl:size-16",
            }
            PopShape {
                kind: ShapeKind::Pill,
                series: SeriesSlot::Two,
                delay: 0.1,
                class: "bottom-12 left-6 h-6 w-14 rotate-6 @3xl:bottom-24 @3xl:left-28 @3xl:h-8 @3xl:w-24",
            }
            Reveal {
                class: "mx-auto max-w-3xl",
                group_class: "flex flex-col items-center gap-8 text-center",
                SettleItem { class: "flex flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{LAUNCH.title}"
                    }
                    p { class: "text-muted-foreground mx-auto max-w-xl text-base text-pretty",
                        "{LAUNCH.description}"
                    }
                }
                SettleItem { Flaps {} }
                SettleItem {
                    Button { size: ButtonSize::Lg, href: "#",
                        "{LAUNCH.action}"
                        ArrowRightIcon {}
                    }
                }
            }
        }
    }
}
