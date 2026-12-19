use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::{CallStatus, format_cost};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::{ClockGate, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::{Wash, WashShape};

use super::parts::use_open_state::use_open_state;

/// A running step streams at this rate from the moment its figures were
/// reported.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StepRate {
    /// When the figures of the step were reported, in milliseconds.
    since: f64,
    tokens_per_second: f64,
    usd_per_second: f64,
}

/// A step of the run and what it cost so far.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CostStep {
    id: &'static str,
    title: &'static str,
    /// The model family and tier, without a version: "Claude Sonnet".
    model: &'static str,
    brand: BrandSlug,
    status: CallStatus,
    input_tokens: f64,
    /// The part of the input served from the cache.
    cached_tokens: f64,
    output_tokens: f64,
    cost_usd: f64,
    rate: Option<StepRate>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Totals {
    input_tokens: f64,
    cached_tokens: f64,
    output_tokens: f64,
    cost_usd: f64,
}

/// A figure that moves while a step streams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Figure {
    Input,
    Output,
    Cost,
}

const TOKEN_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const PERCENT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const LIVE_TICK_MS: u64 = 125;

const MIN_BAR_SCALE_USD: f64 = 0.001;

const LOOP_AFTER_MS: f64 = 3000.0;

const BAR_FILL: &str = "bg-primary h-full w-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const FIGURE_TILE: &str = "bg-foreground/[0.04] dark:bg-foreground/[0.06] flex min-w-0 flex-col gap-1 rounded-lg px-3 py-2.5";

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

fn format_count(count: f64) -> String {
    let rounded = count.round();
    let format = NumberFormat::new(NumberLocale::EnUs, &TOKEN_FORMAT);
    let Ok(format) = format else {
        return rounded.to_string();
    };
    format.format(rounded)
}

fn is_done(step: &CostStep) -> bool {
    step.status == CallStatus::Done
}

fn is_running(step: &CostStep) -> bool {
    step.status == CallStatus::Running
}

fn running_step_of(steps: &[CostStep]) -> Option<CostStep> {
    let running = steps.iter().find(|step| is_running(step));
    running.copied()
}

fn totals_of(steps: &[CostStep]) -> Totals {
    let mut totals = Totals::default();
    for step in steps.iter().filter(|step| is_done(step)) {
        totals.input_tokens += step.input_tokens;
        totals.cached_tokens += step.cached_tokens;
        totals.output_tokens += step.output_tokens;
        totals.cost_usd += step.cost_usd;
    }
    totals
}

fn cache_share_of(totals: Totals) -> f64 {
    if totals.input_tokens == 0.0 {
        return 0.0;
    }
    let share = totals.cached_tokens / totals.input_tokens;
    share * 100.0
}

fn seconds_since(now: f64, since: f64) -> f64 {
    let elapsed = (now - since).max(0.0);
    elapsed / 1000.0
}

fn live_output_of(step: &CostStep, now: f64) -> f64 {
    let Some(rate) = step.rate else {
        return step.output_tokens;
    };
    let seconds = seconds_since(now, rate.since);
    step.output_tokens + rate.tokens_per_second * seconds
}

fn live_cost_of(step: &CostStep, now: f64) -> f64 {
    let Some(rate) = step.rate else {
        return step.cost_usd;
    };
    let seconds = seconds_since(now, rate.since);
    step.cost_usd + rate.usd_per_second * seconds
}

/// What a live figure of `step` reads at `now`.
fn live_text_of(step: &CostStep, figure: Figure, now: f64) -> String {
    match figure {
        Figure::Input => format_count(step.input_tokens),
        Figure::Output => format_count(live_output_of(step, now)),
        Figure::Cost => format_cost(live_cost_of(step, now)),
    }
}

fn bar_scale_of(steps: &[CostStep]) -> f64 {
    let mut largest = MIN_BAR_SCALE_USD;
    for step in steps {
        largest = largest.max(step.cost_usd);
    }
    largest
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn step_position_of(steps: &[CostStep], step: &CostStep) -> usize {
    let index = steps.iter().position(|candidate| candidate.id == step.id);
    let index = index.unwrap_or(0);
    index + 1
}

fn status_line_of(steps: &[CostStep]) -> String {
    if let Some(running) = running_step_of(steps) {
        let position = step_position_of(steps, &running);
        return format!("Step {position} of {}: {}", steps.len(), running.title);
    }
    let done_count = steps.iter().filter(|step| is_done(step)).count();
    if done_count == steps.len() {
        let count = count_of(steps.len(), "step", None);
        return format!("Done, {count}");
    }
    if done_count == 0 {
        return "Waiting for the first step".to_string();
    }
    format!("Step {done_count} of {} done", steps.len())
}

fn bar_style_of(share: f64) -> String {
    let bounded = share.clamp(0.0, 1.0);
    let scale = number_text(bounded);
    format!("transform:scaleX({scale})")
}

/// A live figure next to a total: what the running step adds to it.
#[component]
fn LiveDelta(step: CostStep, figure: Figure) -> Element {
    let now = use_live_now(LIVE_TICK_MS, true);
    let text = live_text_of(&step, figure, now());
    rsx! {
        span { class: "text-primary-ink text-xs tabular-nums", "+{text}" }
    }
}

/// The running step's output or cost, counting at its rate.
#[component]
fn LiveAmount(step: CostStep, figure: Figure) -> Element {
    let now = use_live_now(LIVE_TICK_MS, true);
    let text = live_text_of(&step, figure, now());
    rsx! { "{text}" }
}

/// The running step's bar, growing with its cost.
#[component]
fn LiveBar(step: CostStep, scale_usd: f64) -> Element {
    let now = use_live_now(LIVE_TICK_MS, true);
    let cost = live_cost_of(&step, now());
    let share = cost / scale_usd;
    let style = bar_style_of(share);
    rsx! {
        span { style, class: BAR_FILL }
    }
}

/// A step's share of the costliest step: live while it runs.
#[component]
fn StepBar(step: CostStep, scale_usd: f64) -> Element {
    if is_running(&step) {
        return rsx! {
            LiveBar { step, scale_usd }
        };
    }
    let share = step.cost_usd / scale_usd;
    let style = bar_style_of(share);
    rsx! {
        span { style, class: BAR_FILL }
    }
}

/// A step's output tokens: live while it runs, waiting before.
#[component]
fn StepOutput(step: CostStep) -> Element {
    if is_running(&step) {
        return rsx! {
            LiveAmount { step, figure: Figure::Output }
            " out"
        };
    }
    if is_done(&step) {
        let output = format_count(step.output_tokens);
        return rsx! { "{output} out" };
    }
    rsx! { "Waiting" }
}

/// A step's cost: live while it runs, a dash before.
#[component]
fn StepCost(step: CostStep) -> Element {
    if is_running(&step) {
        return rsx! {
            LiveAmount { step, figure: Figure::Cost }
        };
    }
    if is_done(&step) {
        let cost = format_cost(step.cost_usd);
        return rsx! { "{cost}" };
    }
    rsx! {
        span { class: "text-muted-foreground", "-" }
    }
}

/// A step: where it stands, its model, its output and cost, and its share
/// of the costliest step on a bar.
#[component]
fn StepRow(step: CostStep, scale_usd: f64) -> Element {
    rsx! {
        li {
            "data-status": step.status.name(),
            class: "grid grid-cols-[1rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1.5 px-1 py-2",
            CallStatusMark { status: step.status }
            span { class: "min-w-0 truncate text-[13px]", "{step.title}" }
            span { class: "text-end text-[13px] tabular-nums",
                StepCost { step }
            }
            span { class: "col-start-2 flex min-w-0 items-center gap-2",
                BrandTile { brand: step.brand, size: BrandTileSize::Sm }
                span { class: "text-muted-foreground min-w-0 truncate text-xs", "{step.model}" }
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    StepOutput { step }
                }
            }
            span {
                "aria-hidden": "true",
                class: "bg-foreground/10 col-start-3 h-1 w-14 overflow-hidden rounded-full @md:w-24",
                StepBar { step, scale_usd }
            }
        }
    }
}

/// A total and, while a step streams, what that step adds to it. The step
/// that just finished stays in the delta while it fades out.
#[component]
fn FigureTile(
    label: &'static str,
    running: Option<CostStep>,
    live: Option<Figure>,
    children: Element,
) -> Element {
    let mut kept = use_hook(|| CopyValue::new(None::<CostStep>));
    if running.is_some() {
        kept.set(running);
    }
    let is_shown = live.is_some() && running.is_some();
    let delta = use_presence(is_shown, fade_presence());
    let kept_step = kept.cloned();
    rsx! {
        div { class: FIGURE_TILE,
            span { class: "text-muted-foreground text-xs", "{label}" }
            span { class: "flex flex-wrap items-baseline gap-x-1.5",
                span { class: "text-xl leading-7 font-semibold tabular-nums", {children} }
                if delta.is_mounted() {
                    span {
                        class: "inline-flex",
                        style: delta.style(),
                        "data-ndekoui-presence": delta.mark(),
                        onmounted: move |event| delta.on_mounted(event),
                        if let (Some(step), Some(figure)) = (kept_step, live) {
                            LiveDelta { step, figure }
                        }
                    }
                }
            }
        }
    }
}

fn rate_line_of(running: Option<CostStep>) -> Option<String> {
    let rate = running?.rate?;
    let count = format_count(rate.tokens_per_second);
    Some(count)
}

/// What a run costs as it goes: tokens in and out, the share served from
/// the cache and the cost, with the running step's live figures and a
/// table per step that folds open.
#[component]
fn CostTracker(
    steps: Vec<CostStep>,
    is_open: bool,
    on_open_change: EventHandler<bool>,
    is_toggle_pressed: bool,
) -> Element {
    let table_id = use_id();
    let open_state = use_open_state(Some(is_open), false, Some(on_open_change));
    let shown_open = open_state.is_open;
    let totals = totals_of(&steps);
    let cache_share = cache_share_of(totals);
    let running = running_step_of(&steps);
    let is_streaming = running.is_some();
    let status_line = status_line_of(&steps);
    let scale_usd = bar_scale_of(&steps);
    let rate_line = rate_line_of(running);
    let toggle_class = cn(&["text-muted-foreground", pressed_quiet_of(is_toggle_pressed)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(shown_open)]);
    let controls = table_id.clone();
    rsx! {
        section {
            "aria-label": "Run cost",
            class: "bg-card hairline-ring ring-border @container relative isolate flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            Wash {
                shape: WashShape::Top,
                color: "var(--info)",
                is_shown: is_streaming,
            }
            header { class: "flex flex-wrap items-start justify-between gap-x-3 gap-y-2",
                div { class: "flex min-w-0 flex-col gap-1",
                    div { class: "flex items-center gap-2",
                        h3 { class: "text-sm font-medium", "Run cost" }
                        Badge { variant: BadgeVariant::Outline, "Illustrative" }
                    }
                    p { class: "text-muted-foreground flex min-w-0 items-center gap-2 text-xs",
                        span { class: "min-w-0 truncate",
                            WordRoll { text: status_line }
                        }
                        if let Some(count) = rate_line {
                            span { class: "shrink-0 tabular-nums", "{count} tokens/s" }
                        }
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "aria-expanded": "{shown_open}",
                    "aria-controls": controls,
                    onclick: move |_: MouseEvent| open_state.toggle(),
                    class: toggle_class,
                    "Per step"
                    ChevronDownIcon { class: chevron_class }
                }
            }
            div { class: "grid grid-cols-2 gap-2 @xl:grid-cols-4",
                FigureTile { label: "Tokens in", running, live: Figure::Input,
                    MotionNumber { value: totals.input_tokens, format: TOKEN_FORMAT }
                }
                FigureTile { label: "Tokens out", running, live: Figure::Output,
                    MotionNumber { value: totals.output_tokens, format: TOKEN_FORMAT }
                }
                FigureTile { label: "From cache", running,
                    MotionNumber {
                        value: cache_share,
                        format: PERCENT_FORMAT,
                        suffix: "%",
                    }
                }
                FigureTile { label: "Cost", running, live: Figure::Cost,
                    MotionNumber { value: totals.cost_usd, format: COST_FORMAT }
                }
            }
            Fold { open: shown_open, id: table_id,
                ol { "aria-label": "Cost per step", class: "flex flex-col",
                    for step in steps {
                        StepRow { key: "{step.id}", step, scale_usd }
                    }
                }
            }
        }
    }
}

/// A step of the demo run, with what its figures stream at while it runs:
/// a little under what the final report says.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StepSpec {
    id: &'static str,
    title: &'static str,
    model: &'static str,
    brand: BrandSlug,
    input_tokens: f64,
    cached_tokens: f64,
    output_tokens: f64,
    cost_usd: f64,
    tokens_per_second: f64,
    usd_per_second: f64,
}

const SPECS: [StepSpec; 5] = [
    StepSpec {
        id: "read",
        title: "Read the request",
        model: "Claude Haiku",
        brand: BrandSlug::Claude,
        input_tokens: 3180.0,
        cached_tokens: 2400.0,
        output_tokens: 224.0,
        cost_usd: 0.003,
        tokens_per_second: 145.0,
        usd_per_second: 0.00194,
    },
    StepSpec {
        id: "search",
        title: "Search the supplier sites",
        model: "Gemini Flash",
        brand: BrandSlug::Gemini,
        input_tokens: 5940.0,
        cached_tokens: 0.0,
        output_tokens: 330.0,
        cost_usd: 0.004,
        tokens_per_second: 145.0,
        usd_per_second: 0.00176,
    },
    StepSpec {
        id: "pages",
        title: "Read the pricing pages",
        model: "Claude Sonnet",
        brand: BrandSlug::Claude,
        input_tokens: 18420.0,
        cached_tokens: 12100.0,
        output_tokens: 212.0,
        cost_usd: 0.046,
        tokens_per_second: 79.0,
        usd_per_second: 0.01716,
    },
    StepSpec {
        id: "draft",
        title: "Draft the credit request",
        model: "Claude Opus",
        brand: BrandSlug::Claude,
        input_tokens: 9760.0,
        cached_tokens: 7300.0,
        output_tokens: 138.0,
        cost_usd: 0.171,
        tokens_per_second: 48.0,
        usd_per_second: 0.0592,
    },
    StepSpec {
        id: "review",
        title: "Review the draft",
        model: "Claude Sonnet",
        brand: BrandSlug::Claude,
        input_tokens: 11200.0,
        cached_tokens: 9950.0,
        output_tokens: 176.0,
        cost_usd: 0.031,
        tokens_per_second: 78.0,
        usd_per_second: 0.01367,
    },
];

fn queued_step(spec: StepSpec) -> CostStep {
    CostStep {
        id: spec.id,
        title: spec.title,
        model: spec.model,
        brand: spec.brand,
        status: CallStatus::Queued,
        input_tokens: 0.0,
        cached_tokens: 0.0,
        output_tokens: 0.0,
        cost_usd: 0.0,
        rate: None,
    }
}

fn running_step(spec: StepSpec, now: f64) -> CostStep {
    let rate = StepRate {
        since: now,
        tokens_per_second: spec.tokens_per_second,
        usd_per_second: spec.usd_per_second,
    };
    CostStep {
        status: CallStatus::Running,
        input_tokens: spec.input_tokens,
        cached_tokens: spec.cached_tokens,
        rate: Some(rate),
        ..queued_step(spec)
    }
}

fn done_step(spec: StepSpec) -> CostStep {
    CostStep {
        status: CallStatus::Done,
        input_tokens: spec.input_tokens,
        cached_tokens: spec.cached_tokens,
        output_tokens: spec.output_tokens,
        cost_usd: spec.cost_usd,
        ..queued_step(spec)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct TrackerState {
    steps: Vec<CostStep>,
    is_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum TrackerAction {
    Start(&'static str),
    Finish(&'static str),
    Open(bool),
    Hold,
}

type TrackerStep = SessionStep<TrackerState, TrackerAction>;

fn initial() -> TrackerState {
    let steps = SPECS.iter().map(|spec| queued_step(*spec)).collect();
    TrackerState {
        steps,
        is_open: false,
    }
}

fn spec_of(id: &str) -> Option<StepSpec> {
    let found = SPECS.iter().find(|spec| spec.id == id);
    found.copied()
}

fn status_in(state: &TrackerState, id: &str) -> Option<CallStatus> {
    let current = state.steps.iter().find(|step| step.id == id)?;
    Some(current.status)
}

fn replaced_of(step: CostStep, next: CostStep) -> CostStep {
    if step.id == next.id {
        return next;
    }
    step
}

fn with_step_replaced(state: &TrackerState, next: CostStep) -> TrackerState {
    let steps = state
        .steps
        .iter()
        .map(|step| replaced_of(*step, next))
        .collect();
    TrackerState {
        steps,
        is_open: state.is_open,
    }
}

fn started(state: &TrackerState, id: &str, now: f64) -> TrackerState {
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let is_queued = status_in(state, id) == Some(CallStatus::Queued);
    if !is_queued {
        return state.clone();
    }
    with_step_replaced(state, running_step(spec, now))
}

fn finished(state: &TrackerState, id: &str) -> TrackerState {
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let is_running = status_in(state, id) == Some(CallStatus::Running);
    if !is_running {
        return state.clone();
    }
    with_step_replaced(state, done_step(spec))
}

fn apply_at(state: &TrackerState, action: &TrackerAction, now: f64) -> TrackerState {
    match action {
        TrackerAction::Start(id) => started(state, id, now),
        TrackerAction::Finish(id) => finished(state, id),
        TrackerAction::Open(is_open) => TrackerState {
            is_open: *is_open,
            ..state.clone()
        },
        TrackerAction::Hold => state.clone(),
    }
}

/// The stream stamps a step when it starts, as a backend would report it.
fn reducer(state: &TrackerState, action: &TrackerAction) -> TrackerState {
    apply_at(state, action, now_ms())
}

fn start_step(after: f64, id: &'static str) -> TrackerStep {
    SessionStep::new(after, TrackerAction::Start(id))
}

fn finish_step(after: f64, id: &'static str) -> TrackerStep {
    SessionStep::new(after, TrackerAction::Finish(id))
}

fn script() -> Vec<TrackerStep> {
    let open_rows = SessionStep::new(400.0, TrackerAction::Open(true))
        .by(StepBy::Demo)
        .press("rows");
    vec![
        start_step(900.0, "read"),
        finish_step(1500.0, "read"),
        open_rows,
        start_step(600.0, "search"),
        finish_step(2200.0, "search"),
        start_step(500.0, "pages"),
        finish_step(2600.0, "pages"),
        start_step(500.0, "draft"),
        finish_step(2800.0, "draft"),
        start_step(500.0, "review"),
        finish_step(2200.0, "review"),
        SessionStep::new(4500.0, TrackerAction::Hold),
    ]
}

fn session_config() -> SessionConfig<TrackerState, TrackerAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_at);
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(steps: &[CostStep]) -> String {
    if let Some(running) = running_step_of(steps) {
        let position = step_position_of(steps, &running);
        return format!(
            "Step {position} of {} started: {}",
            steps.len(),
            running.title
        );
    }
    let done_steps: Vec<&CostStep> = steps.iter().filter(|step| is_done(step)).collect();
    let Some(last) = done_steps.last() else {
        return String::new();
    };
    let totals = totals_of(steps);
    let total = format_cost(totals.cost_usd);
    if done_steps.len() == steps.len() {
        return format!("The run is done. Total cost {total}");
    }
    format!("{} is done. Total cost so far {total}", last.title)
}

/// A run's cost as it streams: each step's tokens and dollars count up
/// live, the totals roll, and the table per step folds open.
#[component]
pub fn Run12() -> Element {
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_over = state.steps.iter().all(is_done);
    let is_script_over = session.is_finished();
    let is_person_left = !is_autoplaying;
    let is_settled = is_script_over && is_person_left;
    let can_replay = is_over && is_settled;
    let announcement = announcement_of(&state.steps);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let pressed = session.pressed();
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[34rem] w-full max-w-[40rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                CostTracker {
                    steps: state.steps,
                    is_open: state.is_open,
                    on_open_change: move |is_open: bool| session.act(TrackerAction::Open(is_open)),
                    is_toggle_pressed: pressed == Some("rows"),
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |()| session.restart(),
                }
            }
            LiveRegion { message: spoken }
        }
    }
}
