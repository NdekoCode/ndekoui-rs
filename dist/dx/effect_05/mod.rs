use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::time::now_ms;

use crate::components::use_agent_run::use_now;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::demonstration::hold;
use crate::components::words::count_of;
use crate::components::chat_motion::Swap;
use crate::components::segments::{Segment, Segments};

use self::parts::flap::{FLAP_PLACEHOLDER, Flap};
use self::parts::on_screen::use_on_screen;
use self::parts::use_hover::use_hover;

/// A unit of a flap clock, one card each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlapUnit {
    Days,
    Hours,
    Minutes,
    Seconds,
}

/// What a flap clock tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlapClockMode {
    Time,
    Countdown,
}

#[derive(Clone, Copy, PartialEq)]
struct Figure {
    unit: FlapUnit,
    value: u64,
}

const TICK_MS: u64 = 1000;

const SECONDS_IN_DAY: i64 = 86_400;

const MS_IN_MINUTE: f64 = 60_000.0;

/// Sends the page's time zone offset, in minutes behind UTC.
const READ_OFFSET: &str = "dioxus.send(new Date().getTimezoneOffset());";

const UNIT_ORDER: [FlapUnit; 4] = [
    FlapUnit::Days,
    FlapUnit::Hours,
    FlapUnit::Minutes,
    FlapUnit::Seconds,
];

const DEFAULT_UNITS: &[FlapUnit] = &[FlapUnit::Hours, FlapUnit::Minutes, FlapUnit::Seconds];

/// A card is two characters wide, so the largest unit of a countdown stops
/// at this.
const LARGEST_FIGURE: u64 = 99;

fn seconds_in(unit: FlapUnit) -> u64 {
    if unit == FlapUnit::Days {
        return 86_400;
    }
    if unit == FlapUnit::Hours {
        return 3600;
    }
    if unit == FlapUnit::Minutes {
        return 60;
    }
    1
}

fn unit_word_of(unit: FlapUnit) -> &'static str {
    if unit == FlapUnit::Days {
        return "Days";
    }
    if unit == FlapUnit::Hours {
        return "Hours";
    }
    if unit == FlapUnit::Minutes {
        return "Minutes";
    }
    "Seconds"
}

fn unit_noun_of(unit: FlapUnit) -> &'static str {
    if unit == FlapUnit::Days {
        return "day";
    }
    if unit == FlapUnit::Hours {
        return "hour";
    }
    if unit == FlapUnit::Minutes {
        return "minute";
    }
    "second"
}

fn ordered_units_of(units: &[FlapUnit]) -> Vec<FlapUnit> {
    UNIT_ORDER
        .into_iter()
        .filter(|unit| units.contains(unit))
        .collect()
}

/// The hours, minutes or seconds of the local time at `now`, in the page's
/// time zone, `offset_minutes` behind UTC.
fn time_value_of(unit: FlapUnit, now: f64, offset_minutes: f64) -> u64 {
    let local_ms = now - offset_minutes * MS_IN_MINUTE;
    let local_s = (local_ms / TICK_MS as f64).floor() as i64;
    let second_of_day = local_s.rem_euclid(SECONDS_IN_DAY);
    let minute_of_day = second_of_day / 60;
    let value = clock_value_of(unit, second_of_day, minute_of_day);
    u64::try_from(value).unwrap_or_default()
}

fn clock_value_of(unit: FlapUnit, second_of_day: i64, minute_of_day: i64) -> i64 {
    if unit == FlapUnit::Hours {
        return minute_of_day / 60;
    }
    if unit == FlapUnit::Minutes {
        return minute_of_day % 60;
    }
    second_of_day % 60
}

fn time_figures_of(units: &[FlapUnit], now: f64, offset_minutes: f64) -> Vec<Figure> {
    let ordered = ordered_units_of(units);
    let clock_units = ordered.into_iter().filter(|unit| *unit != FlapUnit::Days);
    clock_units
        .map(|unit| Figure {
            unit,
            value: time_value_of(unit, now, offset_minutes),
        })
        .collect()
}

fn countdown_figures_of(units: &[FlapUnit], until: f64, now: f64) -> Vec<Figure> {
    let remaining_ms = (until - now).max(0.0);
    let remaining_s = (remaining_ms / TICK_MS as f64).ceil();
    let mut rest = remaining_s as u64;
    let mut figures = Vec::new();
    for unit in ordered_units_of(units) {
        let size = seconds_in(unit);
        let value = rest / size;
        rest -= value * size;
        figures.push(Figure { unit, value });
    }
    figures
}

fn figures_of(
    mode: FlapClockMode,
    units: &[FlapUnit],
    until: f64,
    now: f64,
    offset_minutes: f64,
) -> Vec<Figure> {
    if mode == FlapClockMode::Time {
        return time_figures_of(units, now, offset_minutes);
    }
    countdown_figures_of(units, until, now)
}

fn two_digits_of(value: u64) -> String {
    let capped = value.min(LARGEST_FIGURE);
    format!("{capped:02}")
}

fn flap_text_of(figure: Figure, has_clock: bool) -> String {
    if !has_clock {
        return FLAP_PLACEHOLDER.to_string();
    }
    two_digits_of(figure.value)
}

fn spoken_of(mode: FlapClockMode, figures: &[Figure], has_clock: bool) -> String {
    if !has_clock {
        return String::new();
    }
    if mode == FlapClockMode::Time {
        let digits: Vec<String> = figures
            .iter()
            .map(|figure| two_digits_of(figure.value))
            .collect();
        return digits.join(":");
    }
    let counts: Vec<String> = figures
        .iter()
        .map(|figure| count_of(figure.value as usize, unit_noun_of(figure.unit), None))
        .collect();
    counts.join(", ")
}

/// Each card's unit word and the figure it shows.
fn cards_of(figures: &[Figure], has_clock: bool) -> Vec<(&'static str, String)> {
    let mut cards = Vec::new();
    for figure in figures {
        let word = unit_word_of(figure.unit);
        let text = flap_text_of(*figure, has_clock);
        cards.push((word, text));
    }
    cards
}

/// The page's time zone offset, read once it has mounted.
fn use_page_offset() -> Signal<Option<f64>> {
    let mut offset = use_signal(|| None::<f64>);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        spawn(async move {
            let mut script = document::eval(READ_OFFSET);
            let received = script.recv::<f64>().await;
            let Ok(minutes) = received else {
                return;
            };
            offset.set(Some(minutes));
        });
    });
    offset
}

/// Split flap cards that tell the local time or count down to a moment. A
/// card folds over its hinge when its figure changes. The clock ticks once
/// a second, only while it is on screen and the tab is shown; it is the one
/// part of the page that draws again. Its size follows the width it is
/// given.
#[component]
fn FlapClock(
    /// `Time` shows the local time; `Countdown` counts down to `until`.
    mode: FlapClockMode,
    /// The moment a countdown ends, as a timestamp in milliseconds.
    #[props(default)]
    until: f64,
    /// The cards to show, left to right. `Days` only counts down, and a
    /// countdown shows up to 99 of its largest unit.
    #[props(default = DEFAULT_UNITS)]
    units: &'static [FlapUnit],
    /// What the clock tells, read by screen readers: "Doors open in".
    #[props(into)]
    label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let seen = use_on_screen();
    let now = use_now(TICK_MS, seen.is_on_screen);
    let offset = use_page_offset();
    let reading = now();
    let page_offset = offset();
    let has_reading = reading > 0.0;
    let knows_time_zone = page_offset.is_some();
    let has_clock = has_reading && knows_time_zone;
    let offset_minutes = page_offset.unwrap_or_default();
    let figures = figures_of(mode, units, until, reading, offset_minutes);
    let spoken = spoken_of(mode, &figures, has_clock);
    let cards = cards_of(&figures, has_clock);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["@container w-full", &caller_classes]);

    rsx! {
        div {
            role: "timer",
            "aria-label": label,
            class: classes,
            "data-ndekoui-effect": seen.scene.mark(),
            onmounted: move |event| seen.scene.on_mounted(event),
            span { class: "sr-only", "{spoken}" }
            div {
                "aria-hidden": "true",
                class: "flex justify-center gap-[0.3em] text-[length:clamp(1.75rem,15cqw,3.25rem)]",
                for (word, text) in cards {
                    div {
                        key: "{word}",
                        class: "flex flex-col items-center gap-2",
                        Flap { value: text }
                        span { class: "text-muted-foreground text-xs", "{word}" }
                    }
                }
            }
        }
    }
}

fn mode_value_of(mode: FlapClockMode) -> &'static str {
    if mode == FlapClockMode::Time {
        return "time";
    }
    "countdown"
}

fn mode_of(value: &str) -> FlapClockMode {
    if value == "time" {
        return FlapClockMode::Time;
    }
    FlapClockMode::Countdown
}

fn caption_of(mode: FlapClockMode) -> &'static str {
    if mode == FlapClockMode::Time {
        return "Your local time";
    }
    "Doors open in"
}

fn mode_segments() -> Vec<Segment> {
    vec![
        Segment::new("countdown", "Countdown"),
        Segment::new("time", "Local time"),
    ]
}

/// A countdown that starts a few seconds above two hours, so that a few
/// seconds in, hours, minutes and seconds all fold at once.
const COUNTDOWN_MS: f64 = 7_203_500.0;

/// A flap clock that counts down to the doors opening, then tells the
/// local time, with a switch between the two.
#[component]
pub fn Effect05() -> Element {
    let mut mode = use_signal(|| FlapClockMode::Countdown);
    let mut until = use_signal(|| now_ms() + COUNTDOWN_MS);
    let hover = use_hover();
    let steps = vec![
        AutoplayStep::new(700.0, move || {
            mode.set(FlapClockMode::Countdown);
            let now = now_ms();
            until.set(now + COUNTDOWN_MS);
        }),
        AutoplayStep::new(8200.0, move || mode.set(FlapClockMode::Time)),
        AutoplayStep::new(6500.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(600.0)
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    let current = mode();
    let caption = caption_of(current);
    let mode_value = mode_value_of(current);

    rsx! {
        div {
            class: "@container flex w-full max-w-[22rem] flex-col items-center gap-4",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            p { "aria-hidden": "true", class: "text-muted-foreground text-xs",
                Swap { swap_key: mode_value, "{caption}" }
            }
            FlapClock { mode: current, until: until(), label: caption }
            Segments {
                value: mode_value,
                segments: mode_segments(),
                on_value_change: move |value: String| mode.set(mode_of(&value)),
                label: "Clock",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
