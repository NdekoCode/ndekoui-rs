use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ListChecksIcon, LoaderIcon, MinusIcon};
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{
    CallStatus, Timespan, elapsed_of, format_duration, format_tokens,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::progress::Progress;

use super::data::{
    CONTEXT_LIMIT, CallId, ModelId, StepId, Tokens, call_seed_of, model_of, plan_seed_of,
};
use super::session::{CallRun, CallRunStatus, PlanRun, Stage, StepStatus};

/// Under a dollar a cost keeps three decimals, as in the rest of the kit.
const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const SECTION_TITLE: &str = "text-muted-foreground text-xs font-medium";

const MARK_BOX: &str = "flex size-4 shrink-0 items-center justify-center";

const PLAN_TITLE: &str = "min-w-0 flex-1 truncate";

fn status_word_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "No run yet",
        Stage::Thinking => "Thinking",
        Stage::Working => "Working",
        Stage::Asking => "Waiting on you",
        Stage::Answering => "Writing the answer",
        Stage::Done => "Done",
        Stage::Declined => "Stopped at the request",
        Stage::Stopped => "Stopped",
    }
}

fn step_mark_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Waiting => CallStatus::Waiting,
        StepStatus::Done => CallStatus::Done,
        _ => CallStatus::Running,
    }
}

fn call_mark_status_of(status: CallRunStatus) -> CallStatus {
    match status {
        CallRunStatus::Waiting => CallStatus::Waiting,
        CallRunStatus::Done => CallStatus::Done,
        _ => CallStatus::Running,
    }
}

fn title_tone_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Skipped {
        return "text-muted-foreground line-through";
    }
    if status == StepStatus::Upcoming {
        return "text-muted-foreground";
    }
    ""
}

fn timespan_of(run: PlanRun) -> Timespan {
    Timespan {
        started_at: run.started_at,
        ended_at: run.ended_at,
    }
}

fn run_in(plan: &[PlanRun], id: StepId) -> PlanRun {
    let found = plan.iter().find(|run| run.id == id);
    let upcoming = PlanRun {
        id,
        status: StepStatus::Upcoming,
        started_at: None,
        ended_at: None,
    };
    found.copied().unwrap_or(upcoming)
}

fn call_status_in(calls: &[CallRun], id: CallId) -> CallRunStatus {
    let found = calls.iter().find(|call| call.id == id);
    let status = found.map(|call| call.status);
    status.unwrap_or(CallRunStatus::Running)
}

fn done_count_of(plan: &[PlanRun]) -> usize {
    let done = plan.iter().filter(|run| run.status == StepStatus::Done);
    done.count()
}

/// The mark of a step or a call the run skipped.
#[component]
fn SkippedMark() -> impl IntoView {
    view! {
        <span class=MARK_BOX>
            <MinusIcon class="text-muted-foreground size-4" />
            <span class="sr-only">"Skipped"</span>
        </span>
    }
}

/// Where a step stands: a dot to do, a dash skipped, else its call mark.
#[component]
fn StepMark(#[prop(into)] status: Signal<StepStatus>) -> impl IntoView {
    let mark = Signal::derive(move || step_mark_status_of(status.get()));
    let is_upcoming = move || status.get() == StepStatus::Upcoming;
    let is_skipped = move || status.get() == StepStatus::Skipped;
    let marked = move || {
        view! {
            <Show when=is_skipped fallback=move || view! { <CallStatusMark status=mark /> }>
                <SkippedMark />
            </Show>
        }
    };
    view! {
        <Show when=is_upcoming fallback=marked>
            <span class=MARK_BOX>
                <span class="bg-muted-foreground/40 size-1.5 rounded-full"></span>
                <span class="sr-only">"To do"</span>
            </span>
        </Show>
    }
}

/// How long a step has run, or ran.
#[component]
fn PlanClock(#[prop(into)] run: Signal<PlanRun>) -> impl IntoView {
    let span = Signal::derive(move || timespan_of(run.get()));
    let is_running = move || run.get().status == StepStatus::Running;
    let is_done = move || run.get().status == StepStatus::Done;
    let duration = move || {
        let current = run.get();
        let ended_at = current.ended_at.unwrap_or(0.0);
        let elapsed = elapsed_of(timespan_of(current), ended_at);
        format_duration(elapsed)
    };
    view! {
        <Show when=is_running>
            <LiveDuration
                item=span
                is_running=true
                class="text-muted-foreground w-10 shrink-0 text-end text-xs"
            />
        </Show>
        <Show when=is_done>
            <span class="text-muted-foreground w-10 shrink-0 text-end text-xs tabular-nums">
                {duration}
            </span>
        </Show>
    }
}

/// One step of the plan, which keeps its element as it moves on.
#[component]
fn PlanRow(id: StepId, plan: Signal<Vec<PlanRun>>) -> impl IntoView {
    let run = Memo::new(move |_| plan.with(|plan| run_in(plan, id)));
    let status = Signal::derive(move || run.get().status);
    let title_class = move || cn(&[PLAN_TITLE, title_tone_of(status.get())]);
    view! {
        <li class="flex h-8 items-center gap-2 text-[13px] transition-opacity duration-300 starting:opacity-0">
            <StepMark status=status />
            <span class=title_class>{plan_seed_of(id).title}</span>
            <PlanClock run=run />
        </li>
    }
}

/// The steps the run planned, and how far it went.
#[component]
fn PlanSection(
    #[prop(into)] plan: Signal<Vec<PlanRun>>,
    #[prop(into)] stage: Signal<Stage>,
) -> impl IntoView {
    let count = Memo::new(move |_| plan.with(Vec::len));
    let done_count = Memo::new(move |_| plan.with(|plan| done_count_of(plan)));
    let is_planning = move || {
        let is_empty = count.get() == 0;
        let is_thinking = stage.get() == Stage::Thinking;
        is_empty && is_thinking
    };
    let step_ids = move || plan.with(|plan| plan.iter().map(|run| run.id).collect::<Vec<_>>());
    let has_steps = move || count.get() > 0;
    view! {
        <section class="flex flex-col gap-1.5">
            <h3 class=cn(&[SECTION_TITLE, "flex items-center gap-1.5"])>
                "Plan"
                <Show when=has_steps>
                    <span class="tabular-nums">
                        {move || done_count.get()} " of " {move || count.get()}
                    </span>
                </Show>
            </h3>
            <Show when=is_planning>
                <p class="text-muted-foreground flex h-8 items-center gap-2 text-[13px]">
                    <LoaderIcon class="size-4 animate-spin" />
                    "Making a plan"
                </p>
            </Show>
            <ol aria-label="Plan" class="flex flex-col">
                <For each=step_ids key=|id| id.key() let:id>
                    <PlanRow id=id plan=plan />
                </For>
            </ol>
        </section>
    }
}

/// One tool call, which keeps its element as its status changes.
#[component]
fn CallRow(id: CallId, calls: Signal<Vec<CallRun>>) -> impl IntoView {
    let seed = call_seed_of(id);
    let total = seed.input_tokens + seed.output_tokens;
    let status = Memo::new(move |_| calls.with(|calls| call_status_in(calls, id)));
    let is_skipped = move || status.get() == CallRunStatus::Skipped;
    let mark = Signal::derive(move || call_mark_status_of(status.get()));
    view! {
        <li class="flex items-center gap-2.5 py-1 transition-opacity duration-300 starting:opacity-0">
            <BrandTile brand=seed.brand size=BrandTileSize::Lg title=seed.product />
            <span class="flex min-w-0 flex-1 flex-col leading-tight">
                <span class="truncate text-[13px]">{seed.title}</span>
                <span class="text-muted-foreground truncate text-xs tabular-nums">
                    {seed.product} ", " {format_tokens(f64::from(total))} " tokens"
                </span>
            </span>
            <Show when=is_skipped fallback=move || view! { <CallStatusMark status=mark /> }>
                <SkippedMark />
            </Show>
        </li>
    }
}

/// The tools the run called.
#[component]
fn CallsSection(#[prop(into)] calls: Signal<Vec<CallRun>>) -> impl IntoView {
    let count = Memo::new(move |_| calls.with(Vec::len));
    let is_empty = move || count.get() == 0;
    let call_ids = move || calls.with(|calls| calls.iter().map(|call| call.id).collect::<Vec<_>>());
    view! {
        <section class="flex flex-col gap-1.5">
            <h3 class=cn(&[SECTION_TITLE, "flex items-center gap-1.5"])>
                "Calls"
                <Show when=move || !is_empty()>
                    <span class="tabular-nums">{move || count.get()}</span>
                </Show>
            </h3>
            <Show when=is_empty>
                <p class="text-muted-foreground text-xs leading-5">
                    "The tools the assistant uses are listed here, with what each one cost in tokens."
                </p>
            </Show>
            <ul aria-label="Tool calls" class="flex flex-col">
                <For each=call_ids key=|id| id.key() let:id>
                    <CallRow id=id calls=calls />
                </For>
            </ul>
        </section>
    }
}

/// What the run cost, the tokens it used and the share of the context
/// window they fill.
#[component]
fn UsageSection(
    #[prop(into)] tokens: Signal<Tokens>,
    #[prop(into)] cost_usd: Signal<f64>,
    #[prop(into)] model: Signal<ModelId>,
) -> impl IntoView {
    let total = Signal::derive(move || {
        let current = tokens.get();
        current.input + current.output
    });
    let context_share = Signal::derive(move || {
        let used = f64::from(total.get()) * 100.0;
        used / f64::from(CONTEXT_LIMIT)
    });
    let option = Signal::derive(move || model_of(model.get()));
    let tile = move || {
        let brand = option.get().brand;
        view! { <BrandTile brand=brand size=BrandTileSize::Sm /> }
    };
    view! {
        <section class="flex flex-col gap-2.5">
            <h3 class=SECTION_TITLE>"Usage"</h3>
            <div class="bg-foreground/[0.04] flex flex-col gap-3 rounded-lg p-3">
                <div class="flex items-end justify-between gap-3">
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <span class="text-muted-foreground text-xs">"Cost"</span>
                        <MotionNumber
                            value=cost_usd
                            format=COST_FORMAT
                            class="text-2xl leading-8 font-semibold"
                        />
                    </div>
                    <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                </div>
                <dl class="grid grid-cols-2 gap-3 text-xs">
                    <div class="flex flex-col gap-0.5">
                        <dt class="text-muted-foreground">"Tokens in"</dt>
                        <dd class="text-[13px] font-medium tabular-nums">
                            {move || format_tokens(f64::from(tokens.get().input))}
                        </dd>
                    </div>
                    <div class="flex flex-col gap-0.5">
                        <dt class="text-muted-foreground">"Tokens out"</dt>
                        <dd class="text-[13px] font-medium tabular-nums">
                            {move || format_tokens(f64::from(tokens.get().output))}
                        </dd>
                    </div>
                </dl>
                <Progress
                    value=context_share
                    attr:aria-label="Context window used"
                    children=Box::new(|| ().into_any())
                />
                <p class="text-muted-foreground flex items-center justify-between gap-2 text-xs tabular-nums">
                    <span>
                        {move || format_tokens(f64::from(total.get()))} " of "
                        {format_tokens(f64::from(CONTEXT_LIMIT))} " context"
                    </span>
                    <span class="flex items-center gap-1.5">
                        {tile}
                        {move || option.get().name}
                    </span>
                </p>
            </div>
        </section>
    }
}

/// The run behind the answer: its plan, the tools it called and what the
/// run cost.
#[component]
pub fn RunDetails(
    #[prop(into)] stage: Signal<Stage>,
    #[prop(into)] plan: Signal<Vec<PlanRun>>,
    #[prop(into)] calls: Signal<Vec<CallRun>>,
    #[prop(into)] tokens: Signal<Tokens>,
    #[prop(into)] cost_usd: Signal<f64>,
    #[prop(into)] run_model: Signal<ModelId>,
    #[prop(into)] has_run: Signal<bool>,
    #[prop(into)] empty_line: Signal<String>,
    class: &'static str,
) -> impl IntoView {
    let status = Signal::derive(move || status_word_of(stage.get()).to_string());
    view! {
        <div class=cn(&["flex min-h-0 flex-col gap-4", class])>
            <header class="flex items-center gap-2.5">
                <span
                    aria-hidden="true"
                    class="keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md"
                >
                    <ListChecksIcon class="size-3.5" />
                </span>
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h2 class="truncate text-sm font-medium">"Run details"</h2>
                    <Show when=move || has_run.get()>
                        <Swap swap_key=status class="text-muted-foreground text-xs">
                            {move || status.get()}
                        </Swap>
                    </Show>
                </div>
            </header>
            <div class="-mx-1.5 flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-1.5">
                <Show
                    when=move || has_run.get()
                    fallback=move || {
                        view! {
                            <p class="text-muted-foreground text-[13px] leading-relaxed">
                                {move || empty_line.get()}
                            </p>
                        }
                    }
                >
                    <PlanSection plan=plan stage=stage />
                    <CallsSection calls=calls />
                    <UsageSection tokens=tokens cost_usd=cost_usd model=run_model />
                </Show>
            </div>
        </div>
    }
}
