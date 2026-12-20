use std::collections::HashMap;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::demo::{WalkOptions, walk_steps};
use self::parts::format::{
    COUNT_FORMAT, SIGNED_FORMAT, format_count, format_signed, js_number, js_round, px_of, to_fixed,
};
use self::parts::morph_path::MorphPath;
use self::parts::path::VIEW_WIDTH;
use self::parts::plot::PathLayer;
use self::parts::scale::{clamp, column_center_of, percent_of, positions_to};
use self::parts::use_chart_demo::use_chart_demo;
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;

#[derive(Clone, Copy, Debug, PartialEq)]
struct FunnelStep {
    id: &'static str,
    name: &'static str,
    /// The share of the step before that reaches this one, in percent. The first step is where
    /// everyone enters: its rate is not read.
    rate: f64,
}

/// The rate tried for a step, in percent, by step id. A step that is not listed keeps its real rate.
type FunnelTrial = HashMap<&'static str, f64>;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Level {
    step: FunnelStep,
    real_rate: f64,
    rate: f64,
    real_count: f64,
    count: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Limits {
    min: f64,
    max: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct DragStart {
    y: f64,
    rate: f64,
}

const PLOT_HEIGHT: f64 = 150.0;

const CENTRE: f64 = PLOT_HEIGHT / 2.0;

/// The share of a column, on each of its sides, that the curve to the next column takes.
const JOIN: f64 = 0.26;

/// How far a rate can be tried below and above the real one, in points.
const ROOM_BELOW: f64 = 15.0;

const ROOM_ABOVE: f64 = 25.0;

/// A rate within this many points of the real one catches on it, so the way back is easy to find.
const DETENT: f64 = 1.0;

const PAGE_STEP: f64 = 5.0;

/// A point of rate takes this much of a drag on every edge. The edges of the later steps sit a few
/// pixels apart across their whole range, so a drag read against the shape would jump several points
/// a pixel there and the catch at the real rate could not be felt.
const PX_PER_POINT: f64 = 2.0;

const HANDLE: &str = "group/handle absolute top-0 flex size-7 -translate-1/2 cursor-ns-resize touch-none items-center justify-center rounded-full outline-none";

const HANDLE_GLIDE: &str = "transition-transform duration-300 ease-(--ease-out-strong)";

const HANDLE_DOT: &str = "bg-card ring-foreground/40 group-hover/handle:ring-foreground/70 group-focus-visible/handle:ring-ring size-3 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.2)] ring-2 transition-[box-shadow,scale] duration-150 group-focus-visible/handle:ring-[3px] group-active/handle:scale-110";

const HEADLINE_FIGURE: &str = "text-2xl leading-8 font-semibold";

const STEP_ROW: &str = "grid min-w-0 grid-cols-[minmax(0,1fr)_auto_6rem] items-baseline gap-x-2 @sm:flex @sm:flex-col @sm:items-center @sm:text-center";

const COLUMNS: [&str; 4] = ["Step", "Count", "Rate tried", "Real rate"];

/// Keeps the pointer on the handle under it while it drags, as `setPointerCapture` does in React.
const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
const handle = point?.closest('[role="slider"]');
try {
  handle?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn rate_of(step: &FunnelStep, trial: &FunnelTrial) -> f64 {
    let tried = trial.get(step.id).copied();
    tried.unwrap_or(step.rate)
}

/// How many of those who enter a step get through it at a rate in percent.
fn passed_of(entering: f64, rate: f64) -> f64 {
    let share = rate / 100.0;
    entering * share
}

fn levels_of(entrants: f64, steps: &[FunnelStep], trial: &FunnelTrial) -> Vec<Level> {
    let mut levels = Vec::new();
    let mut real_count = entrants;
    let mut count = entrants;
    for (index, step) in steps.iter().enumerate() {
        let rate = rate_of(step, trial);
        if index > 0 {
            real_count = passed_of(real_count, step.rate);
            count = passed_of(count, rate);
        }
        levels.push(Level {
            step: *step,
            real_rate: step.rate,
            rate,
            real_count,
            count,
        });
    }
    levels
}

fn limits_of(step: &FunnelStep) -> Limits {
    let lowest = step.rate - ROOM_BELOW;
    let highest = step.rate + ROOM_ABOVE;
    let min = lowest.max(1.0);
    let max = highest.min(100.0);
    Limits { min, max }
}

/// A whole rate inside the limits of its step, caught by the real rate when it is close to it.
fn settled_rate_of(step: &FunnelStep, wanted: f64) -> f64 {
    let limits = limits_of(step);
    let whole = js_round(wanted);
    let gap = whole - step.rate;
    let distance = gap.abs();
    if distance <= DETENT {
        return step.rate;
    }
    clamp(whole, limits.min, limits.max)
}

/// The trial with one rate changed. A rate back at its real value leaves the trial.
fn trial_with(trial: &FunnelTrial, step: &FunnelStep, rate: f64) -> FunnelTrial {
    let mut next = trial.clone();
    if rate == step.rate {
        next.remove(step.id);
        return next;
    }
    next.insert(step.id, rate);
    next
}

fn top_of(share: f64) -> f64 {
    let half = share * CENTRE;
    CENTRE - half
}

fn bottom_of(share: f64) -> f64 {
    let half = share * CENTRE;
    CENTRE + half
}

fn xy(x: f64, y: f64) -> String {
    let left = to_fixed(x, 1);
    let top = to_fixed(y, 1);
    format!("{left} {top}")
}

/// A curve from the level of one column to the level of its neighbour, across the line between them.
fn join_to(boundary: f64, from_y: f64, to_x: f64, to_y: f64) -> String {
    let leaving = xy(boundary, from_y);
    let arriving = xy(boundary, to_y);
    let end = xy(to_x, to_y);
    format!("C{leaving} {arriving} {end}")
}

fn line_to(x: f64, y: f64) -> String {
    let end = xy(x, y);
    format!("L{end}")
}

/// The first and the last column run flat to the edge of the plot: nothing joins them there.
fn join_of(is_at_edge: bool, join: f64) -> f64 {
    if is_at_edge {
        return 0.0;
    }
    join
}

/// One closed shape through every step: flat across each column, curved between two columns. The
/// top edge runs left to right and the bottom edge comes back, with the same number of points
/// whatever the shares, so one funnel can glide into another.
fn funnel_path_of(shares: &[f64]) -> String {
    let Some(first) = shares.first() else {
        return String::new();
    };
    let count = shares.len() as f64;
    let column = VIEW_WIDTH / count;
    let join = column * JOIN;
    let first_top = top_of(*first);
    let start = xy(0.0, first_top);
    let mut commands = vec![format!("M{start}")];
    for (index, share) in shares.iter().enumerate() {
        let top = top_of(*share);
        let next = shares.get(index + 1);
        let column_end = (index + 1) as f64 * column;
        let flat_end = column_end - join_of(next.is_none(), join);
        commands.push(line_to(flat_end, top));
        let Some(next) = next else {
            continue;
        };
        let next_top = top_of(*next);
        let join_end = column_end + join;
        commands.push(join_to(column_end, top, join_end, next_top));
    }
    let last = shares.last().unwrap_or(first);
    let last_bottom = bottom_of(*last);
    commands.push(line_to(VIEW_WIDTH, last_bottom));
    for (index, share) in shares.iter().enumerate().rev() {
        let bottom = bottom_of(*share);
        let before = index.checked_sub(1);
        let previous = before.and_then(|before| shares.get(before));
        let column_start = index as f64 * column;
        let flat_start = column_start + join_of(previous.is_none(), join);
        commands.push(line_to(flat_start, bottom));
        let Some(previous) = previous else {
            continue;
        };
        let previous_bottom = bottom_of(*previous);
        let join_end = column_start - join;
        commands.push(join_to(column_start, bottom, join_end, previous_bottom));
    }
    commands.push(String::from("Z"));
    commands.join(" ")
}

fn key_target_of(key: &str, rate: f64, step: &FunnelStep) -> Option<f64> {
    let limits = limits_of(step);
    let is_up = key == "ArrowUp" || key == "ArrowRight";
    let is_down = key == "ArrowDown" || key == "ArrowLeft";
    if is_up {
        return Some(rate + 1.0);
    }
    if is_down {
        return Some(rate - 1.0);
    }
    match key {
        "PageUp" => Some(rate + PAGE_STEP),
        "PageDown" => Some(rate - PAGE_STEP),
        "Home" => Some(limits.min),
        "End" => Some(limits.max),
        _ => None,
    }
}

fn handle_glide_of(is_following: bool) -> &'static str {
    if is_following {
        return "";
    }
    HANDLE_GLIDE
}

fn rate_at(client_y: f64, start: DragStart, step: &FunnelStep) -> f64 {
    let raised = start.y - client_y;
    let points = raised / PX_PER_POINT;
    let wanted = start.rate + points;
    settled_rate_of(step, wanted)
}

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let pointer = event.pointer_id().to_string();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let with_x = CAPTURE.replace("__X__", &x);
    let with_y = with_x.replace("__Y__", &y);
    let script = with_y.replace("__POINTER__", &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

fn whole_count_of(level: &Level) -> String {
    let whole = js_round(level.count);
    format_count(whole)
}

fn percent_text_of(rate: f64) -> String {
    let rate = js_number(rate);
    format!("{rate}%")
}

fn rate_text_of(level: &Level) -> String {
    let rate = percent_text_of(level.rate);
    if level.rate == level.real_rate {
        return rate;
    }
    let real = percent_text_of(level.real_rate);
    format!("{rate}, was {real}")
}

/// The rate under a step's count, from the second step on: the first one is where everyone enters.
fn shown_rate_text_of(index: usize, level: &Level) -> Option<String> {
    if index == 0 {
        return None;
    }
    let text = rate_text_of(level);
    Some(text)
}

fn real_outcome_of(levels: &[Level]) -> f64 {
    let last = levels.last();
    let count = last.map_or(0.0, |level| level.real_count);
    js_round(count)
}

fn trial_outcome_of(levels: &[Level]) -> f64 {
    let last = levels.last();
    let count = last.map_or(0.0, |level| level.count);
    js_round(count)
}

fn row_of(level: &Level) -> DataRow {
    DataRow {
        id: level.step.id.to_string(),
        label: level.step.name.to_string(),
        cells: vec![
            whole_count_of(level),
            percent_text_of(level.rate),
            percent_text_of(level.real_rate),
        ],
    }
}

/// The edge of a step as a slider: dragged up it widens the step, which is a better rate.
#[component]
fn EdgeHandle(
    level: Level,
    /// The share of everyone who entered that reaches this step, and where its column sits.
    share: f64,
    column_ratio: f64,
    /// True while any edge follows a hand: the handles then move with it, with no glide behind.
    is_following: bool,
    on_rate_change: EventHandler<(FunnelStep, f64)>,
    on_dragging_change: EventHandler<bool>,
) -> Element {
    let mut drag_start = use_signal(|| None::<DragStart>);
    let step = level.step;
    let limits = limits_of(&step);
    let left = percent_of(column_ratio);
    let top = js_number(top_of(share));
    let classes = cn(&[HANDLE, handle_glide_of(is_following)]);
    let rate = js_number(level.rate);
    let real = js_number(level.real_rate);
    let min = js_number(limits.min);
    let max = js_number(limits.max);
    let start_drag = move |event: PointerEvent| {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        let y = event.client_coordinates().y;
        drag_start.set(Some(DragStart {
            y,
            rate: level.rate,
        }));
        on_dragging_change.call(true);
    };
    let drag = move |event: PointerEvent| {
        let started = *drag_start.peek();
        let Some(start) = started else {
            return;
        };
        let client_y = event.client_coordinates().y;
        let next = rate_at(client_y, start, &step);
        if next != level.rate {
            on_rate_change.call((step, next));
        }
    };
    let end_drag = move |_: PointerEvent| {
        let started = *drag_start.peek();
        if started.is_none() {
            return;
        }
        drag_start.set(None);
        on_dragging_change.call(false);
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let target = key_target_of(&key, level.rate, &step);
        let Some(target) = target else {
            return;
        };
        event.prevent_default();
        let next = clamp(target, limits.min, limits.max);
        on_rate_change.call((step, next));
    };
    rsx! {
        span {
            role: "slider",
            tabindex: "0",
            "aria-label": "{step.name} rate",
            "aria-orientation": "vertical",
            "aria-valuemin": "{min}",
            "aria-valuemax": "{max}",
            "aria-valuenow": "{rate}",
            "aria-valuetext": "{rate}%, the real rate is {real}%",
            onpointerdown: start_drag,
            onpointermove: drag,
            onpointerup: end_drag,
            onpointercancel: end_drag,
            onkeydown: press_key,
            class: "{classes}",
            style: "left:{left};transform:translateY({top}px)",
            span { class: HANDLE_DOT }
        }
    }
}

/// The gain the tried rates bring, or the real outcome while nothing is tried.
#[component]
fn Headline(gain: f64, real_outcome: f64, trial_outcome: f64, outcome: &'static str) -> Element {
    let is_trying = gain != 0.0;
    let real = format_count(real_outcome);
    let tried = format_count(trial_outcome);
    let comparison = format!("{tried} instead of {real}");
    rsx! {
        div { class: "flex flex-col gap-0.5",
            p { class: "flex flex-wrap items-baseline gap-x-1.5",
                if is_trying {
                    MotionNumber {
                        value: gain,
                        format: SIGNED_FORMAT,
                        class: HEADLINE_FIGURE,
                    }
                }
                if !is_trying {
                    MotionNumber {
                        value: real_outcome,
                        format: COUNT_FORMAT,
                        class: HEADLINE_FIGURE,
                    }
                }
                span { class: "text-muted-foreground text-[13px]", "{outcome}" }
            }
            p { class: "text-muted-foreground text-xs tabular-nums",
                if is_trying {
                    WordRoll { text: comparison }
                }
                if !is_trying {
                    "At the real rates. Pull an edge to try a better one"
                }
            }
        }
    }
}

/// A funnel whose steps are drawn as one shape, the real one behind the one tried. Each edge after
/// the first is a slider: pulling it up tries a better rate for its step, and the outcome follows.
#[component]
fn FlowFunnel(
    title: &'static str,
    /// A short mark beside the title, such as "Illustrative" over sample data.
    note: &'static str,
    /// How many enter the first step.
    entrants: f64,
    steps: &'static [FunnelStep],
    trial: FunnelTrial,
    on_trial_change: EventHandler<FunnelTrial>,
    /// What comes out of the last step, in the plural with its period: "customers a month".
    outcome: &'static str,
    /// Shows Reset held down, for a demonstration that presses it.
    is_reset_pressed: bool,
    class: &'static str,
) -> Element {
    let mut is_dragging = use_signal(|| false);
    let mut spoken = use_signal(String::new);
    let levels = levels_of(entrants, steps, &trial);
    let safe_entrants = entrants.max(1.0);
    let real_shares: Vec<f64> = levels
        .iter()
        .map(|level| level.real_count / safe_entrants)
        .collect();
    let shares: Vec<f64> = levels
        .iter()
        .map(|level| level.count / safe_entrants)
        .collect();
    let real_outcome = real_outcome_of(&levels);
    let trial_outcome = trial_outcome_of(&levels);
    let gain = trial_outcome - real_outcome;
    let is_trying = !trial.is_empty();
    let is_following = is_dragging();
    let level_count = levels.len();
    let column_count = steps.len().max(1);
    let outcome_text = format_count(trial_outcome);
    let entrant_text = format_count(entrants);
    let gain_text = format_signed(gain);
    let summary = format!(
        "{outcome_text} {outcome} from {entrant_text} who enter, {gain_text} against the real rates."
    );
    // The outcome is said when a person lets go of an edge or moves it with a key, never on every
    // point of a drag.
    let mut say = move |next_trial: &FunnelTrial| {
        let next_levels = levels_of(entrants, steps, next_trial);
        let next_outcome = trial_outcome_of(&next_levels);
        let difference = next_outcome - real_outcome;
        let next_gain = format_signed(difference);
        spoken.set(format!("{next_gain} {outcome}"));
    };
    let rate_trial = trial.clone();
    let change_rate = use_callback(move |(step, rate): (FunnelStep, f64)| {
        let next_trial = trial_with(&rate_trial, &step, rate);
        let is_held = *is_dragging.peek();
        on_trial_change.call(next_trial.clone());
        if !is_held {
            say(&next_trial);
        }
    });
    let dragging_trial = trial.clone();
    let change_dragging = use_callback(move |next: bool| {
        is_dragging.set(next);
        if !next {
            say(&dragging_trial);
        }
    });
    let reset = move |_: MouseEvent| {
        on_trial_change.call(FunnelTrial::new());
        say(&FunnelTrial::new());
    };
    let step_rows: Vec<(Level, Option<String>)> = levels
        .iter()
        .enumerate()
        .map(|(index, level)| (*level, shown_rate_text_of(index, level)))
        .collect();
    let handles: Vec<(usize, Level)> = levels.iter().copied().enumerate().skip(1).collect();
    let table_columns: Vec<String> = COLUMNS.iter().map(|column| column.to_string()).collect();
    let rows: Vec<DataRow> = levels.iter().map(row_of).collect();
    let real_d = funnel_path_of(&real_shares);
    let trial_d = funnel_path_of(&shares);
    let plot_height = px_of(PLOT_HEIGHT);
    rsx! {
        ChartCard {
            title,
            note,
            summary,
            class,
            actions: rsx! {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: !is_trying,
                    onclick: reset,
                    class: pressed_quiet_of(is_reset_pressed),
                    "Reset"
                }
            },
            Headline {
                gain,
                real_outcome,
                trial_outcome,
                outcome,
            }
            div { class: "flex flex-col gap-2",
                div { class: "relative", style: "height:{plot_height}",
                    PathLayer { height: PLOT_HEIGHT,
                        MorphPath { d: real_d, class: "fill-foreground/[0.07]" }
                        MorphPath {
                            d: trial_d,
                            is_instant: is_following,
                            class: "fill-primary/25",
                        }
                    }
                    for (index, level) in handles {
                        EdgeHandle {
                            key: "{level.step.id}",
                            level,
                            share: shares[index],
                            column_ratio: column_center_of(index, level_count),
                            is_following,
                            on_rate_change: change_rate,
                            on_dragging_change: change_dragging,
                        }
                    }
                }
                ol {
                    class: "flex flex-col gap-1 @sm:grid",
                    style: "grid-template-columns:repeat({column_count}, minmax(0, 1fr))",
                    for (level, rate_text) in step_rows {
                        li { key: "{level.step.id}", class: STEP_ROW,
                            span { class: "text-muted-foreground truncate text-xs @sm:w-full",
                                "{level.step.name}"
                            }
                            MotionNumber {
                                value: js_round(level.count),
                                format: COUNT_FORMAT,
                                class: "text-[13px] font-medium",
                            }
                            if let Some(rate_text) = rate_text {
                                span { class: "text-muted-foreground text-end text-[11px] text-pretty tabular-nums @sm:text-center",
                                    "{rate_text}"
                                }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: spoken() }
            DataTable { caption: title, columns: table_columns, rows }
        }
    }
}

const STEPS: &[FunnelStep] = &[
    FunnelStep {
        id: "visitors",
        name: "Visitors",
        rate: 100.0,
    },
    FunnelStep {
        id: "signups",
        name: "Signups",
        rate: 55.0,
    },
    FunnelStep {
        id: "activated",
        name: "Activated",
        rate: 65.0,
    },
    FunnelStep {
        id: "trials",
        name: "Trials",
        rate: 60.0,
    },
    FunnelStep {
        id: "customers",
        name: "Customers",
        rate: 50.0,
    },
];

const VISITORS: f64 = 4000.0;

const PULL_STEP_MS: u64 = 110;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[derive(Clone, Copy, Debug, PartialEq)]
enum PressKey {
    Reset,
}

/// The picture the piece rests on: one edge already pulled, so the gain is on the page.
fn resting_trial() -> FunnelTrial {
    HashMap::from([("activated", 72.0)])
}

/// A funnel from visitor to customer whose edges pull: each tries a better rate for one step, and
/// the customers a month follow, against the real rates drawn behind.
#[component]
pub fn Chart13() -> Element {
    let mut trial = use_signal(resting_trial);
    let (pressed, press) = use_press::<PressKey>();
    let try_rate = move |step_id: &'static str| {
        move |rate: usize| {
            let mut current = trial.write();
            current.insert(step_id, rate as f64);
        }
    };
    let activated_pull = WalkOptions {
        start_after: 1700,
        step_ms: PULL_STEP_MS,
    };
    let customers_pull = WalkOptions {
        start_after: 2000,
        step_ms: PULL_STEP_MS,
    };
    let mut steps = vec![
        AutoplayStep::new(2000.0, move || press.call(PressKey::Reset)),
        AutoplayStep::new(PRESS_LEAD, move || trial.set(FunnelTrial::new())),
    ];
    steps.extend(walk_steps(
        &positions_to(65, 74),
        try_rate("activated"),
        activated_pull,
    ));
    steps.extend(walk_steps(
        &positions_to(50, 57),
        try_rate("customers"),
        customers_pull,
    ));
    steps.push(AutoplayStep::new(2400.0, hold));
    let options = AutoplayOptions::new()
        .loop_after(1200.0)
        .on_reset(move || trial.set(resting_trial()));
    let (demo, kept) = use_chart_demo(steps, options);
    let is_reset_pressed = pressed() == Some(PressKey::Reset);
    rsx! {
        div {
            class: "flex min-h-[23rem] w-full max-w-[34rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            FlowFunnel {
                title: "From visitor to customer",
                note: "Illustrative",
                entrants: VISITORS,
                steps: STEPS,
                trial: trial(),
                on_trial_change: move |next| trial.set(next),
                outcome: "customers a month",
                is_reset_pressed,
                class: "w-full",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
