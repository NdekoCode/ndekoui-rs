use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_id};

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
fn LiveDelta(step: CostStep, figure: Figure) -> impl IntoView {
    let now = use_live_now(LIVE_TICK_MS, true);
    let text = move || live_text_of(&step, figure, now.get());
    view! { <span class="text-primary-ink text-xs tabular-nums">"+" {text}</span> }
}

/// The running step's output or cost, counting at its rate.
#[component]
fn LiveAmount(step: Signal<CostStep>, figure: Figure) -> impl IntoView {
    let now = use_live_now(LIVE_TICK_MS, true);
    move || live_text_of(&step.get(), figure, now.get())
}

/// The running step's bar, growing with its cost.
#[component]
fn LiveBar(step: Signal<CostStep>, scale_usd: Signal<f64>) -> impl IntoView {
    let now = use_live_now(LIVE_TICK_MS, true);
    let style = move || {
        let cost = live_cost_of(&step.get(), now.get());
        let share = cost / scale_usd.get();
        bar_style_of(share)
    };
    view! { <span style=style class=BAR_FILL></span> }
}

fn step_bar_of(status: CallStatus, step: Signal<CostStep>, scale_usd: Signal<f64>) -> AnyView {
    if status == CallStatus::Running {
        return view! { <LiveBar step=step scale_usd=scale_usd /> }.into_any();
    }
    let style = move || {
        let share = step.get().cost_usd / scale_usd.get();
        bar_style_of(share)
    };
    view! { <span style=style class=BAR_FILL></span> }.into_any()
}

fn step_output_of(status: CallStatus, step: Signal<CostStep>) -> AnyView {
    if status == CallStatus::Running {
        return view! { <LiveAmount step=step figure=Figure::Output /> " out" }.into_any();
    }
    if status == CallStatus::Done {
        let output = move || format_count(step.get().output_tokens);
        return view! { {output} " out" }.into_any();
    }
    view! { "Waiting" }.into_any()
}

fn step_cost_of(status: CallStatus, step: Signal<CostStep>) -> AnyView {
    if status == CallStatus::Running {
        return view! { <LiveAmount step=step figure=Figure::Cost /> }.into_any();
    }
    if status == CallStatus::Done {
        let cost = move || format_cost(step.get().cost_usd);
        return view! { {cost} }.into_any();
    }
    view! { <span class="text-muted-foreground">"-"</span> }.into_any()
}

/// A step: where it stands, its model, its output and cost, and its share
/// of the costliest step on a bar.
#[component]
fn StepRow(step: Signal<CostStep>, scale_usd: Signal<f64>) -> impl IntoView {
    let status = Memo::new(move |_| step.get().status);
    let status_name = move || status.get().name();
    let first = step.get_untracked();
    view! {
        <li
            data-status=status_name
            class="grid grid-cols-[1rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1.5 px-1 py-2"
        >
            <CallStatusMark status=status />
            <span class="min-w-0 truncate text-[13px]">{first.title}</span>
            <span class="text-end text-[13px] tabular-nums">{move || step_cost_of(status.get(), step)}</span>
            <span class="col-start-2 flex min-w-0 items-center gap-2">
                <BrandTile brand=first.brand size=BrandTileSize::Sm />
                <span class="text-muted-foreground min-w-0 truncate text-xs">{first.model}</span>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {move || step_output_of(status.get(), step)}
                </span>
            </span>
            <span
                aria-hidden="true"
                class="bg-foreground/10 col-start-3 h-1 w-14 overflow-hidden rounded-full @md:w-24"
            >
                {move || step_bar_of(status.get(), step, scale_usd)}
            </span>
        </li>
    }
}

/// A total and, while a step streams, what that step adds to it. The step
/// that just finished stays in the delta while it fades out.
#[component]
fn FigureTile(
    label: &'static str,
    running: Signal<Option<CostStep>>,
    #[prop(optional)] live: Option<Figure>,
    children: Children,
) -> impl IntoView {
    let kept = Memo::new(move |previous: Option<&Option<CostStep>>| {
        let last = previous.copied().flatten();
        running.get().or(last)
    });
    let is_shown = Signal::derive(move || {
        let is_streaming = running.with(Option::is_some);
        live.is_some() && is_streaming
    });
    let delta = use_presence(is_shown, fade_presence());
    let delta_view = move || {
        let step = kept.get()?;
        let figure = live?;
        Some(view! { <LiveDelta step=step figure=figure /> })
    };
    view! {
        <div class=FIGURE_TILE>
            <span class="text-muted-foreground text-xs">{label}</span>
            <span class="flex flex-wrap items-baseline gap-x-1.5">
                <span class="text-xl leading-7 font-semibold tabular-nums">{children()}</span>
                <Show when=move || delta.is_mounted()>
                    <span class="inline-flex" style=move || delta.style() node_ref=delta.node()>
                        {delta_view}
                    </span>
                </Show>
            </span>
        </div>
    }
}

/// The step of `spec` in `steps`, queued while the list does not hold it.
fn step_of(steps: &[CostStep], spec: StepSpec) -> CostStep {
    let found = steps.iter().find(|step| step.id == spec.id);
    let Some(step) = found else {
        return queued_step(spec);
    };
    *step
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
    steps: Signal<Vec<CostStep>>,
    is_open: Signal<bool>,
    on_open_change: Callback<bool>,
    is_toggle_pressed: Signal<bool>,
) -> impl IntoView {
    let table_id = use_id();
    let open_state = use_open_state(is_open.into(), false, Some(on_open_change));
    let shown_open = open_state.is_open;
    let toggle = open_state.toggle;
    let totals = Memo::new(move |_| steps.with(|steps| totals_of(steps)));
    let input_tokens = Signal::derive(move || totals.get().input_tokens);
    let output_tokens = Signal::derive(move || totals.get().output_tokens);
    let cost_usd = Signal::derive(move || totals.get().cost_usd);
    let cache_share = Signal::derive(move || cache_share_of(totals.get()));
    let running = Memo::new(move |_| steps.with(|steps| running_step_of(steps)));
    let is_streaming = Signal::derive(move || running.with(Option::is_some));
    let status_line = Signal::derive(move || steps.with(|steps| status_line_of(steps)));
    let scale_usd = Signal::derive(move || steps.with(|steps| bar_scale_of(steps)));
    let rate_line = move || {
        let count = rate_line_of(running.get())?;
        Some(view! { <span class="shrink-0 tabular-nums">{count} " tokens/s"</span> })
    };
    let toggle_class = Signal::derive(move || {
        let pressed = pressed_quiet_of(is_toggle_pressed.get());
        cn(&["text-muted-foreground", pressed])
    });
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(shown_open.get())]));
    let expanded = move || shown_open.get().to_string();
    let controls = table_id.clone();
    let running = Signal::from(running);
    let rows = move || {
        SPECS
            .iter()
            .map(|spec| {
                let spec = *spec;
                let step = Signal::derive(move || steps.with(|steps| step_of(steps, spec)));
                view! { <StepRow step=step scale_usd=scale_usd /> }
            })
            .collect_view()
    };
    view! {
        <section
            aria-label="Run cost"
            class="bg-card hairline-ring ring-border @container relative isolate flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <Wash shape=WashShape::Top color="var(--info)" is_shown=is_streaming />
            <header class="flex flex-wrap items-start justify-between gap-x-3 gap-y-2">
                <div class="flex min-w-0 flex-col gap-1">
                    <div class="flex items-center gap-2">
                        <h3 class="text-sm font-medium">"Run cost"</h3>
                        <Badge variant=BadgeVariant::Outline>"Illustrative"</Badge>
                    </div>
                    <p class="text-muted-foreground flex min-w-0 items-center gap-2 text-xs">
                        <span class="min-w-0 truncate">
                            <WordRoll text=status_line />
                        </span>
                        {rate_line}
                    </p>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-expanded=expanded
                    attr:aria-controls=controls
                    on_click=move |_: ev::MouseEvent| toggle.run(())
                    class=toggle_class
                >
                    "Per step"
                    <ChevronDownIcon class=chevron_class />
                </Button>
            </header>
            <div class="grid grid-cols-2 gap-2 @xl:grid-cols-4">
                <FigureTile label="Tokens in" running=running live=Figure::Input>
                    <MotionNumber value=input_tokens format=TOKEN_FORMAT />
                </FigureTile>
                <FigureTile label="Tokens out" running=running live=Figure::Output>
                    <MotionNumber value=output_tokens format=TOKEN_FORMAT />
                </FigureTile>
                <FigureTile label="From cache" running=running>
                    <MotionNumber value=cache_share format=PERCENT_FORMAT suffix="%" />
                </FigureTile>
                <FigureTile label="Cost" running=running live=Figure::Cost>
                    <MotionNumber value=cost_usd format=COST_FORMAT />
                </FigureTile>
            </div>
            <Fold open=shown_open id=table_id>
                <ol aria-label="Cost per step" class="flex flex-col">
                    {rows}
                </ol>
            </Fold>
        </section>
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
pub fn Run12() -> impl IntoView {
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let steps = Memo::new(move |_| state.with(|state| state.steps.clone()));
    let is_open = Signal::derive(move || state.with(|state| state.is_open));
    let can_replay = Signal::derive(move || {
        let is_over = steps.with(|steps| steps.iter().all(is_done));
        let is_script_over = is_finished.get();
        let is_person_left = !is_autoplaying.get();
        let is_settled = is_script_over && is_person_left;
        is_over && is_settled
    });
    let spoken = Signal::derive(move || {
        let announcement = steps.with(|steps| announcement_of(steps));
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let change_open = Callback::new(move |is_open: bool| act.run(TrackerAction::Open(is_open)));
    let is_toggle_pressed = Signal::derive(move || pressed.get() == Some("rows"));
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[34rem] w-full max-w-[40rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <CostTracker
                    steps=Signal::from(steps)
                    is_open=is_open
                    on_open_change=change_open
                    is_toggle_pressed=is_toggle_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=session.restart />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
