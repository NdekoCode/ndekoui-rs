use leptos::prelude::*;
use ndekoui_leptos::icons::{BlocksIcon, LoaderIcon, MinusIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{
    CallStatus, PlanStep, RunSnapshot, RunStatus, StepStatus, ToolCall,
};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::live_duration::LiveDuration;

use super::data::call_brand_of;

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const STEP_TITLE: &str = "min-w-0 flex-1 truncate transition-colors duration-200";

const CALL_FALLBACK_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

fn run_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Not started",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

fn is_live(status: RunStatus) -> bool {
    let is_running = status == RunStatus::Running;
    let is_waiting = status == RunStatus::Waiting;
    is_running || is_waiting
}

fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn step_text_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Upcoming {
        return "text-muted-foreground";
    }
    if status == StepStatus::Skipped {
        return "text-muted-foreground line-through";
    }
    "text-foreground"
}

fn step_glyph_of(status: StepStatus) -> AnyView {
    if status == StepStatus::Done {
        return view! { <DrawnCheck entrance=DrawnCheckEntrance::Draw /> }.into_any();
    }
    if status == StepStatus::Running {
        return view! { <LoaderIcon class="text-primary-ink size-4 animate-spin" /> }.into_any();
    }
    if status == StepStatus::Skipped {
        return view! { <MinusIcon class="text-muted-foreground size-4" /> }.into_any();
    }
    view! { <span class="hairline-ring ring-foreground/25 size-[14px] rounded-full"></span> }
        .into_any()
}

fn call_tile_of(brand: Option<BrandSlug>) -> AnyView {
    let Some(brand) = brand else {
        return view! {
            <span class=CALL_FALLBACK_TILE>
                <BlocksIcon class="size-3.5" />
            </span>
        }
        .into_any();
    };
    view! { <BrandTile brand=brand size=BrandTileSize::Lg /> }.into_any()
}

fn step_ids_of(plan: &[PlanStep]) -> Vec<String> {
    let ids = plan.iter().map(|step| step.id.clone());
    ids.collect()
}

/// The step with `id` as the run has it now.
fn step_in(plan: &[PlanStep], id: &str) -> PlanStep {
    let found = plan.iter().find(|step| step.id == id);
    found.cloned().unwrap_or_default()
}

fn key_of_call(call: &ToolCall) -> String {
    call.id.clone()
}

/// The call as the run has it now, or as it was when it left.
fn current_call_of(calls: &[ToolCall], fallback: &ToolCall) -> ToolCall {
    let found = calls.iter().find(|call| call.id == fallback.id);
    let current = found.unwrap_or(fallback);
    current.clone()
}

/// How many steps of the plan are done.
pub fn done_steps_of(run: &RunSnapshot) -> usize {
    let done = run
        .plan
        .iter()
        .filter(|step| step.status == StepStatus::Done);
    done.count()
}

/// One step of the plan; its glyph swaps as its status moves on.
#[component]
fn PlanRow(step_id: String, plan: Signal<Vec<PlanStep>>) -> impl IntoView {
    let step = Memo::new(move |_| plan.with(|plan| step_in(plan, &step_id)));
    let status = Memo::new(move |_| step.with(|step| step.status));
    let status_key = Signal::derive(move || status.get().name().to_string());
    let step_word = move || step_word_of(status.get());
    let title_class = move || cn(&[STEP_TITLE, step_text_of(status.get())]);
    let title = move || step.with(|step| step.title.clone());

    view! {
        <li class="flex h-8 items-center gap-2.5 text-[13px]">
            <span class="flex size-[18px] shrink-0 items-center justify-center">
                <Swap swap_key=status_key>{step_glyph_of(status.get_untracked())}</Swap>
                <span class="sr-only">{step_word}</span>
            </span>
            <span class=title_class>{title}</span>
        </li>
    }
}

/// A tool call, entering, at rest or leaving.
#[component]
fn CallItem(
    fallback: ToolCall,
    calls: Signal<Vec<ToolCall>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let brand = call_brand_of(&fallback.tool);
    let call = Memo::new(move |_| calls.with(|calls| current_call_of(calls, &fallback)));
    let status = Memo::new(move |_| call.with(|call| call.status));
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let span = Signal::derive(move || call.with(ToolCall::timespan));
    let label = move || call.with(|call| call.label.clone());

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex h-10 items-center gap-2.5 text-[13px]">
                {call_tile_of(brand)}
                <span class="min-w-0 flex-1 truncate">{label}</span>
                <LiveDuration
                    item=span
                    is_running=is_running
                    class="text-muted-foreground w-10 shrink-0 text-end text-xs"
                />
                <CallStatusMark status=status />
            </div>
        </li>
    }
}

/// The calls of the run. Mounted with the first call, which then shows at
/// rest; the later ones open in.
#[component]
fn CallList(calls: Signal<Vec<ToolCall>>, motion: Signal<PresenceMotion>) -> impl IntoView {
    let list = use_presence_list(calls, key_of_call, PresenceMode::Sync);

    view! {
        <section aria-label="Tool calls" class="flex flex-col gap-1">
            <h3 class="text-muted-foreground text-xs">"Tool calls"</h3>
            <ul class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    <CallItem
                        fallback=row.item
                        calls=calls
                        presence=row.presence
                        motion=motion
                    />
                </For>
            </ul>
        </section>
    }
}

/// The run beside the conversation: the cost so far, the run's status and
/// time, the plan ticking and each tool call as it runs.
#[component]
pub fn RunPanel(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let status = Memo::new(move |_| run.with(|run| run.status));
    let has_started = move || status.get() != RunStatus::Idle;
    let is_idle = move || status.get() == RunStatus::Idle;
    let calls = Signal::derive(move || run.with(|run| run.calls.clone()));
    let has_calls = move || calls.with(|calls| !calls.is_empty());
    let plan = Signal::derive(move || run.with(|run| run.plan.clone()));
    let step_ids = move || plan.with(|plan| step_ids_of(plan));
    let cost = Signal::derive(move || run.with(|run| run.usage.cost_usd));
    let run_word = Signal::derive(move || run_word_of(status.get()).to_string());
    let is_running = Signal::derive(move || is_live(status.get()));
    let span = Signal::derive(move || run.with(RunSnapshot::timespan));
    let classes = cn(&["flex flex-col gap-5", class]);

    view! {
        <div class=classes>
            <div class="flex items-end justify-between gap-3">
                <div class="flex flex-col gap-1">
                    <span class="text-muted-foreground text-xs">"Cost so far"</span>
                    <MotionNumber
                        value=cost
                        format=COST_FORMAT
                        class="text-2xl leading-none font-semibold"
                    />
                </div>
                <div class="flex flex-col items-end gap-1 text-xs">
                    <Swap swap_key=run_word class="font-medium">
                        {run_word.get_untracked()}
                    </Swap>
                    <LiveDuration
                        item=span
                        is_running=is_running
                        class="text-muted-foreground w-12 text-end"
                    />
                </div>
            </div>

            <Show when=is_idle>
                <p class="text-muted-foreground bg-foreground/[0.04] rounded-lg p-3 text-[13px]">
                    "The plan, each tool call and the cost show up here once you send."
                </p>
            </Show>

            <Show when=has_started>
                <section aria-label="Plan" class="flex flex-col gap-1">
                    <h3 class="text-muted-foreground text-xs">"Plan"</h3>
                    <ol class="flex flex-col">
                        <For each=step_ids key=|step_id| step_id.clone() let:step_id>
                            <PlanRow step_id=step_id plan=plan />
                        </For>
                    </ol>
                </section>
            </Show>

            <Show when=has_calls>
                <CallList calls=calls motion=row_motion />
            </Show>

            <p class="text-muted-foreground mt-auto text-xs">"Illustrative costs and durations"</p>
        </div>
    }
}
