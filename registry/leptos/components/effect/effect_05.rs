use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use leptos::web_sys::js_sys;
use ndekoui_leptos::cn;
use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::hold;
use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::flap::{FLAP_PLACEHOLDER, Flap};
use super::parts::on_screen::use_on_screen;
use super::parts::use_hover::use_hover;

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

/// The hours, minutes or seconds of the local time at `now`. Before the
/// clock's first reading, as on the server, there is no time to read.
fn time_value_of(unit: FlapUnit, now: f64) -> u64 {
    let has_reading = now > 0.0;
    if !has_reading {
        return 0;
    }
    let moment = JsValue::from_f64(now);
    let date = js_sys::Date::new(&moment);
    if unit == FlapUnit::Hours {
        return u64::from(date.get_hours());
    }
    if unit == FlapUnit::Minutes {
        return u64::from(date.get_minutes());
    }
    u64::from(date.get_seconds())
}

fn time_figures_of(units: &[FlapUnit], now: f64) -> Vec<Figure> {
    let ordered = ordered_units_of(units);
    let clock_units = ordered.into_iter().filter(|unit| *unit != FlapUnit::Days);
    clock_units
        .map(|unit| Figure {
            unit,
            value: time_value_of(unit, now),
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

fn figures_of(mode: FlapClockMode, units: &[FlapUnit], until: f64, now: f64) -> Vec<Figure> {
    if mode == FlapClockMode::Time {
        return time_figures_of(units, now);
    }
    countdown_figures_of(units, until, now)
}

fn two_digits_of(value: u64) -> String {
    let capped = value.min(LARGEST_FIGURE);
    format!("{capped:02}")
}

fn flap_text_of(figures: &[Figure], unit: FlapUnit, has_clock: bool) -> String {
    if !has_clock {
        return FLAP_PLACEHOLDER.to_string();
    }
    let figure = figures.iter().find(|figure| figure.unit == unit);
    let value = figure.map(|figure| figure.value);
    two_digits_of(value.unwrap_or_default())
}

/// No text at all for an empty one: Leptos writes an empty text as a space
/// on the server, React writes nothing.
fn text_or_nothing(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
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

fn units_of(figures: &[Figure]) -> Vec<FlapUnit> {
    figures.iter().map(|figure| figure.unit).collect()
}

/// One card of the clock over the name of its unit.
#[component]
fn FigureCard(unit: FlapUnit, #[prop(into)] text: Signal<String>) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2">
            <Flap value=text />
            <span class="text-muted-foreground text-xs">{unit_word_of(unit)}</span>
        </div>
    }
}

/// A flap clock that counts down to the doors opening, then tells the
/// local time, with a switch between the two.
#[component]
pub fn Effect05() -> impl IntoView {
    let mode = RwSignal::new(FlapClockMode::Countdown);
    let loaded_at = now_ms();
    let until = RwSignal::new(loaded_at + COUNTDOWN_MS);
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let start_countdown = move || {
        mode.set(FlapClockMode::Countdown);
        let now = now_ms();
        until.set(now + COUNTDOWN_MS);
    };
    let steps = vec![
        AutoplayStep::new(700.0, start_countdown),
        AutoplayStep::new(8200.0, move || mode.set(FlapClockMode::Time)),
        AutoplayStep::new(6500.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(600.0)
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let mode_value = Signal::derive(move || mode_value_of(mode.get()).to_string());
    let caption = Signal::derive(move || caption_of(mode.get()).to_string());
    let change_mode = Callback::new(move |value: String| mode.set(mode_of(&value)));

    view! {
        <div
            node_ref=autoplay.node_ref
            class="@container flex w-full max-w-[22rem] flex-col items-center gap-4"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <p aria-hidden="true" class="text-muted-foreground text-xs">
                <Swap swap_key=mode_value>{move || caption.get()}</Swap>
            </p>
            <FlapClock mode=mode until=until label=caption />
            <Segments
                value=mode_value
                segments=mode_segments()
                on_value_change=change_mode
                label="Clock"
            />
        </div>
    }
}

/// Split flap cards that tell the local time or count down to a moment. A
/// card folds over its hinge when its figure changes. The clock ticks once
/// a second, only while it is on screen and the tab is shown; it is the one
/// part of the page that draws again. Its size follows the width it is
/// given.
#[component]
fn FlapClock(
    /// `Time` shows the local time; `Countdown` counts down to `until`.
    #[prop(into)]
    mode: Signal<FlapClockMode>,
    /// The moment a countdown ends, as a timestamp in milliseconds.
    #[prop(into, optional)]
    until: Signal<f64>,
    /// The cards to show, left to right. `Days` only counts down, and a
    /// countdown shows up to 99 of its largest unit.
    #[prop(default = DEFAULT_UNITS)]
    units: &'static [FlapUnit],
    /// What the clock tells, read by screen readers: "Doors open in".
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let is_on_screen = use_on_screen(node);
    let now = use_now(TICK_MS, is_on_screen);
    let has_clock = Signal::derive(move || now.get() > 0.0);
    let figures = Memo::new(move |_| figures_of(mode.get(), units, until.get(), now.get()));
    let spoken = move || {
        let text = figures.with(|all| spoken_of(mode.get(), all, has_clock.get()));
        text_or_nothing(text)
    };
    let shown_units = move || figures.with(|all| units_of(all));
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["@container w-full", &caller_classes])
    };

    view! {
        <div node_ref=node role="timer" aria-label=label class=classes>
            <span class="sr-only">{spoken}</span>
            <div
                aria-hidden="true"
                class="flex justify-center gap-[0.3em] text-[length:clamp(1.75rem,15cqw,3.25rem)]"
            >
                <For each=shown_units key=|unit| *unit let:unit>
                    <FigureCard
                        unit=unit
                        text=Signal::derive(move || {
                            figures.with(|all| flap_text_of(all, unit, has_clock.get()))
                        })
                    />
                </For>
            </div>
        </div>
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
