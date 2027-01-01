use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{local_offset_ms, now_ms};

use crate::components::hooks::use_agent_run::use_now;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::hold;
use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::flap::{FLAP_PLACEHOLDER, Flap};
use super::parts::on_screen::use_on_screen;
use super::parts::use_hover::use_hover;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FlapUnit {
    Days,
    Hours,
    Minutes,
    Seconds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FlapClockMode {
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

const UNIT_ORDER: [FlapUnit; 4] = [
    FlapUnit::Days,
    FlapUnit::Hours,
    FlapUnit::Minutes,
    FlapUnit::Seconds,
];

const UNITS: &[FlapUnit] = &[FlapUnit::Hours, FlapUnit::Minutes, FlapUnit::Seconds];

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

fn time_value_of(unit: FlapUnit, now: f64, offset_ms: f64) -> u64 {
    let local_ms = now + offset_ms;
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

fn time_figures_of(units: &[FlapUnit], now: f64, offset_ms: f64) -> Vec<Figure> {
    let ordered = ordered_units_of(units);
    let clock_units = ordered.into_iter().filter(|unit| *unit != FlapUnit::Days);
    clock_units
        .map(|unit| Figure {
            unit,
            value: time_value_of(unit, now, offset_ms),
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
    offset_ms: f64,
) -> Vec<Figure> {
    if mode == FlapClockMode::Time {
        return time_figures_of(units, now, offset_ms);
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

fn cards_of(figures: &[Figure], has_clock: bool) -> Vec<(&'static str, String)> {
    let mut cards = Vec::new();
    for figure in figures {
        let word = unit_word_of(figure.unit);
        let text = flap_text_of(*figure, has_clock);
        cards.push((word, text));
    }
    cards
}

struct FlapClock {
    key: Key,
    mode: FlapClockMode,
    until: f64,
    label: &'static str,
}

component!(FlapClock);

impl FlapClock {
    #[track_caller]
    fn new(mode: FlapClockMode) -> Self {
        Self {
            key: Key::here(),
            mode,
            until: 0.0,
            label: "",
        }
    }

    fn until(mut self, until: f64) -> Self {
        self.until = until;
        self
    }

    fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for FlapClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mode, until, label, ..
        } = self;

        let seen = use_on_screen(window, cx);
        let now = use_now(window, cx, TICK_MS, seen.is_on_screen);
        let reading = now();
        let has_clock = reading > 0.0;
        let offset_ms = local_offset_ms(reading);
        let figures = figures_of(mode, UNITS, until, reading, offset_ms);
        let spoken = spoken_of(mode, &figures, has_clock);
        let cards = cards_of(&figures, has_clock);
        let board = Look::new().flex().justify_center().using(|look, vars| {
            let size = vars.cqw(15.0).clamp(SMALLEST, LARGEST);
            look.text_size(size).gap(size * GAP_EM)
        });

        div()
            .id("clock")
            .role(Role::Timer)
            .aria_label(label)
            .look(Look::new().container().relative().w_full())
            .child(div().look(Look::new().sr_only()).child(spoken))
            .child(
                div()
                    .look(board)
                    .children(cards.into_iter().map(|(word, text)| {
                        div()
                            .id(word)
                            .look(Look::new().flex().flex_col().items_center().gap_2())
                            .child(Flap::new(text))
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).text_xs(),
                                    )
                                    .child(word),
                            )
                    })),
            )
            .child(seen.probe())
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

const COUNTDOWN_MS: f64 = 7_203_500.0;

const SMALLEST: Pixels = px(28.0);

const LARGEST: Pixels = px(52.0);

const GAP_EM: f32 = 0.3;

pub struct Effect05 {
    key: Key,
}

component!(Effect05);
ndekoui_gpui::default_new!(Effect05);

impl Effect05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Effect05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || FlapClockMode::Countdown);
        let until = use_signal(window, cx, || now_ms() + COUNTDOWN_MS);
        let hover = use_hover(window, cx);
        let count_down_again = move || {
            mode.set(FlapClockMode::Countdown);
            until.set(now_ms() + COUNTDOWN_MS);
        };
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(700.0, count_down_again),
                AutoplayStep::new(8200.0, move || mode.set(FlapClockMode::Time)),
                AutoplayStep::new(6500.0, hold),
            ],
            AutoplayOptions::new()
                .loop_after(600.0)
                .enabled(!hover.is_hovered()),
        );
        let current = mode.get();
        let caption = caption_of(current);
        let mode_value = mode_value_of(current);

        html::tag()
            .look(
                Look::new()
                    .container()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_4(),
            )
            .on_pointer_enter(move |event| hover.starts(event))
            .on_pointer_leave(move |_| hover.ends())
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground).text_xs())
                    .child(Swap::new().swap_key(mode_value).content(move || caption)),
            )
            .child(FlapClock::new(current).until(until.get()).label(caption))
            .child(
                Segments::new()
                    .value(mode_value)
                    .segments(mode_segments())
                    .on_value_change(move |value: String| mode.set(mode_of(&value)))
                    .label("Clock"),
            )
            .child(autoplay.probe())
    }
}
