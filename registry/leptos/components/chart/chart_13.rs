use std::collections::HashMap;

use leptos::ev::{KeyboardEvent, MouseEvent, PointerEvent};
use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps};
use super::parts::format::{
    COUNT_FORMAT, SIGNED_FORMAT, format_count, format_signed, js_number, js_round, px_of, to_fixed,
};
use super::parts::morph_path::MorphPath;
use super::parts::path::VIEW_WIDTH;
use super::parts::plot::PathLayer;
use super::parts::scale::{clamp, column_center_of, percent_of, positions_to};
use super::parts::use_chart_demo::use_chart_demo;
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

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
    #[prop(into)] level: Signal<Level>,
    /// The share of everyone who entered that reaches this step, and where its column sits.
    #[prop(into)]
    share: Signal<f64>,
    column_ratio: f64,
    /// True while any edge follows a hand: the handles then move with it, with no glide behind.
    #[prop(into)]
    is_following: Signal<bool>,
    on_rate_change: Callback<(FunnelStep, f64)>,
    on_dragging_change: Callback<bool>,
) -> impl IntoView {
    let handle = NodeRef::<Span>::new();
    let drag_start = StoredValue::new(None::<DragStart>);
    let step = level.get_untracked().step;
    let limits = limits_of(&step);
    let label = format!("{} rate", step.name);
    let style = move || {
        let left = percent_of(column_ratio);
        let top = js_number(top_of(share.get()));
        format!("left:{left};transform:translateY({top}px)")
    };
    let classes = move || cn(&[HANDLE, handle_glide_of(is_following.get())]);
    let value_now = move || js_number(level.get().rate);
    let value_text = move || {
        let level = level.get();
        let rate = js_number(level.rate);
        let real = js_number(level.real_rate);
        format!("{rate}%, the real rate is {real}%")
    };
    let start_drag = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        if let Some(element) = handle.get_untracked() {
            let _ = element.set_pointer_capture(event.pointer_id());
        }
        let rate = level.get_untracked().rate;
        let y = f64::from(event.client_y());
        drag_start.set_value(Some(DragStart { y, rate }));
        on_dragging_change.run(true);
    };
    let drag = move |event: PointerEvent| {
        let Some(start) = drag_start.get_value() else {
            return;
        };
        let client_y = f64::from(event.client_y());
        let rate = rate_at(client_y, start, &step);
        let current = level.get_untracked().rate;
        if rate != current {
            on_rate_change.run((step, rate));
        }
    };
    let end_drag = move |_: PointerEvent| {
        let started = drag_start.get_value();
        if started.is_none() {
            return;
        }
        drag_start.set_value(None);
        on_dragging_change.run(false);
    };
    let press_key = move |event: KeyboardEvent| {
        let rate = level.get_untracked().rate;
        let target = key_target_of(&event.key(), rate, &step);
        let Some(target) = target else {
            return;
        };
        event.prevent_default();
        let next = clamp(target, limits.min, limits.max);
        on_rate_change.run((step, next));
    };
    view! {
        <span
            node_ref=handle
            role="slider"
            tabindex="0"
            aria-label=label
            aria-orientation="vertical"
            aria-valuemin=js_number(limits.min)
            aria-valuemax=js_number(limits.max)
            aria-valuenow=value_now
            aria-valuetext=value_text
            on:pointerdown=start_drag
            on:pointermove=drag
            on:pointerup=end_drag
            on:pointercancel=end_drag
            on:keydown=press_key
            class=classes
            style=style
        >
            <span class=HANDLE_DOT></span>
        </span>
    }
}

/// The gain the tried rates bring, or the real outcome while nothing is tried.
#[component]
fn Headline(
    #[prop(into)] gain: Signal<f64>,
    #[prop(into)] real_outcome: Signal<f64>,
    #[prop(into)] trial_outcome: Signal<f64>,
    outcome: &'static str,
) -> impl IntoView {
    let is_trying = Memo::new(move |_| gain.get() != 0.0);
    let comparison = Signal::derive(move || {
        let real = format_count(real_outcome.get());
        let tried = format_count(trial_outcome.get());
        format!("{tried} instead of {real}")
    });
    view! {
        <div class="flex flex-col gap-0.5">
            <p class="flex flex-wrap items-baseline gap-x-1.5">
                <Show when=move || is_trying.get()>
                    <MotionNumber value=gain format=SIGNED_FORMAT class=HEADLINE_FIGURE />
                </Show>
                <Show when=move || !is_trying.get()>
                    <MotionNumber value=real_outcome format=COUNT_FORMAT class=HEADLINE_FIGURE />
                </Show>
                <span class="text-muted-foreground text-[13px]">{outcome}</span>
            </p>
            <p class="text-muted-foreground text-xs tabular-nums">
                <Show when=move || is_trying.get()>
                    <WordRoll text=comparison />
                </Show>
                <Show when=move || !is_trying.get()>
                    "At the real rates. Pull an edge to try a better one"
                </Show>
            </p>
        </div>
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
    #[prop(into)] trial: Signal<FunnelTrial>,
    on_trial_change: Callback<FunnelTrial>,
    /// What comes out of the last step, in the plural with its period: "customers a month".
    outcome: &'static str,
    /// Shows Reset held down, for a demonstration that presses it.
    #[prop(into)]
    is_reset_pressed: Signal<bool>,
    class: &'static str,
) -> impl IntoView {
    let is_dragging = RwSignal::new(false);
    let spoken = RwSignal::new(String::new());
    let levels = Memo::new(move |_| trial.with(|trial| levels_of(entrants, steps, trial)));
    let safe_entrants = entrants.max(1.0);
    let real_d = Memo::new(move |_| {
        levels.with(|levels| {
            let shares: Vec<f64> = levels
                .iter()
                .map(|level| level.real_count / safe_entrants)
                .collect();
            funnel_path_of(&shares)
        })
    });
    let shares = Memo::new(move |_| {
        levels.with(|levels| {
            levels
                .iter()
                .map(|level| level.count / safe_entrants)
                .collect::<Vec<f64>>()
        })
    });
    let trial_d = Signal::derive(move || shares.with(|shares| funnel_path_of(shares)));
    let real_outcome = Memo::new(move |_| levels.with(|levels| real_outcome_of(levels)));
    let trial_outcome = Memo::new(move |_| levels.with(|levels| trial_outcome_of(levels)));
    let gain = Signal::derive(move || trial_outcome.get() - real_outcome.get());
    let is_resting = Signal::derive(move || trial.with(|trial| trial.is_empty()));
    let column_count = steps.len().max(1);
    let columns = format!("grid-template-columns:repeat({column_count}, minmax(0, 1fr))");
    let summary = Signal::derive(move || {
        let outcome_text = format_count(trial_outcome.get());
        let entrant_text = format_count(entrants);
        let gain_text = format_signed(gain.get());
        format!(
            "{outcome_text} {outcome} from {entrant_text} who enter, {gain_text} against the real rates."
        )
    });
    // The outcome is said when a person lets go of an edge or moves it with a key, never on every
    // point of a drag.
    let say = move |next_trial: &FunnelTrial| {
        let next_levels = levels_of(entrants, steps, next_trial);
        let next_outcome = trial_outcome_of(&next_levels);
        let real = real_outcome.get_untracked();
        let difference = next_outcome - real;
        let next_gain = format_signed(difference);
        spoken.set(format!("{next_gain} {outcome}"));
    };
    let change_rate = Callback::new(move |(step, rate): (FunnelStep, f64)| {
        let next_trial = trial.with_untracked(|trial| trial_with(trial, &step, rate));
        let is_following = is_dragging.get_untracked();
        on_trial_change.run(next_trial.clone());
        if !is_following {
            say(&next_trial);
        }
    });
    let change_dragging = Callback::new(move |next: bool| {
        is_dragging.set(next);
        if !next {
            trial.with_untracked(say);
        }
    });
    let reset = move |_: MouseEvent| {
        on_trial_change.run(FunnelTrial::new());
        say(&FunnelTrial::new());
    };
    let reset_class = Signal::derive(move || pressed_quiet_of(is_reset_pressed.get()).to_string());
    let actions = move || {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                disabled=is_resting
                on_click=reset
                class=reset_class
            >
                "Reset"
            </Button>
        }
    };
    let level_count = steps.len();
    let handles = move || {
        (1..level_count)
            .map(|index| {
                let level = Signal::derive(move || levels.with(|levels| levels[index]));
                let share = Signal::derive(move || shares.with(|shares| shares[index]));
                let column_ratio = column_center_of(index, level_count);
                view! {
                    <EdgeHandle
                        level=level
                        share=share
                        column_ratio=column_ratio
                        is_following=is_dragging
                        on_rate_change=change_rate
                        on_dragging_change=change_dragging
                    />
                }
            })
            .collect_view()
    };
    let step_rows = move || {
        steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let count = Signal::derive(move || levels.with(|levels| js_round(levels[index].count)));
                let rate_text = move || levels.with(|levels| rate_text_of(&levels[index]));
                let rate = (index > 0).then(|| {
                    view! {
                        <span class="text-muted-foreground text-end text-[11px] text-pretty tabular-nums @sm:text-center">
                            {rate_text}
                        </span>
                    }
                });
                view! {
                    <li class=STEP_ROW>
                        <span class="text-muted-foreground truncate text-xs @sm:w-full">
                            {step.name}
                        </span>
                        <MotionNumber value=count format=COUNT_FORMAT class="text-[13px] font-medium" />
                        {rate}
                    </li>
                }
            })
            .collect_view()
    };
    let table_columns: Vec<String> = COLUMNS.iter().map(|column| column.to_string()).collect();
    let rows =
        Signal::derive(move || levels.with(|levels| levels.iter().map(row_of).collect::<Vec<_>>()));
    let plot_style = format!("height:{}", px_of(PLOT_HEIGHT));
    view! {
        <ChartCard title=title note=note summary=summary class=class actions=actions>
            <Headline
                gain=gain
                real_outcome=real_outcome
                trial_outcome=trial_outcome
                outcome=outcome
            />
            <div class="flex flex-col gap-2">
                <div class="relative" style=plot_style>
                    <PathLayer height=PLOT_HEIGHT>
                        <MorphPath d=real_d class="fill-foreground/[0.07]" />
                        <MorphPath d=trial_d is_instant=is_dragging class="fill-primary/25" />
                    </PathLayer>
                    {handles}
                </div>
                <ol class="flex flex-col gap-1 @sm:grid" style=columns>
                    {step_rows}
                </ol>
            </div>
            <LiveRegion message=spoken />
            <DataTable caption=title columns=table_columns rows=rows />
        </ChartCard>
    }
    .into_any()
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
pub fn Chart13() -> impl IntoView {
    let trial = RwSignal::new(resting_trial());
    let (pressed, press) = use_press::<PressKey>();
    let try_rate = move |step_id: &'static str| {
        move |rate: usize| {
            trial.update(|current| {
                current.insert(step_id, rate as f64);
            });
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
        AutoplayStep::new(2000.0, move || press.run(PressKey::Reset)),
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
    let demo = use_chart_demo(steps, options);
    let is_reset_pressed = Signal::derive(move || pressed.get() == Some(PressKey::Reset));
    let change_trial = Callback::new(move |next: FunnelTrial| trial.set(next));
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[23rem] w-full max-w-[34rem]">
            <FlowFunnel
                title="From visitor to customer"
                note="Illustrative"
                entrants=VISITORS
                steps=STEPS
                trial=trial
                on_trial_change=change_trial
                outcome="customers a month"
                is_reset_pressed=is_reset_pressed
                class="w-full"
            />
        </div>
    }
}
