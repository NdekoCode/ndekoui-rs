use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::LoaderIcon;
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::{
    CallStatus, PlanStep, RunSnapshot, RunStatus, SeriesSlot, StepStatus, ToolCall, series_color_of,
};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use super::data::{AGENT, TOOLS, Tool};
use super::run_script::session;

const AGENT_COLOR: &str = series_color_of(SeriesSlot::One);

const DONE_MESSAGE: &str =
    "Run finished: the release notes are drafted and a pull request is open.";

const STEP_TITLE: &str = "min-w-0 flex-1 truncate transition-colors duration-200";

fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn run_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

fn tool_of(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.id == id)
}

fn result_of(call: &ToolCall) -> String {
    if let Some(JsonValue::String(output)) = &call.output {
        return output.clone();
    }
    String::new()
}

fn announcement_of(status: RunStatus) -> &'static str {
    if status == RunStatus::Done {
        return DONE_MESSAGE;
    }
    ""
}

fn title_class_of(status: StepStatus) -> String {
    if status == StepStatus::Upcoming {
        return cn(&[STEP_TITLE, "text-muted-foreground"]);
    }
    STEP_TITLE.to_string()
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

fn step_glyph_of(status: StepStatus) -> AnyView {
    if status == StepStatus::Done {
        return view! {
            <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
        }
        .into_any();
    }
    if status == StepStatus::Running {
        return view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> }
            .into_any();
    }
    view! { <span class="hairline-ring ring-foreground/25 size-3.5 rounded-full" /> }.into_any()
}

/// One step of the plan; its glyph swaps as its status moves on.
#[component]
fn PlanRow(step_id: String, plan: Signal<Vec<PlanStep>>) -> impl IntoView {
    let step = Memo::new(move |_| plan.with(|plan| step_in(plan, &step_id)));
    let status = Memo::new(move |_| step.with(|step| step.status));
    let status_key = Signal::derive(move || status.get().name().to_string());
    let title_class = move || title_class_of(status.get());
    let step_word = move || step_word_of(status.get());
    let title = move || step.with(|step| step.title.clone());

    view! {
        <li class="flex h-7 items-center gap-2.5 text-[13px]">
            <span class="flex size-[18px] shrink-0 items-center justify-center">
                <Swap swap_key=status_key>{step_glyph_of(status.get_untracked())}</Swap>
            </span>
            <span class=title_class>
                <span class="sr-only">{step_word}": "</span>
                {title}
            </span>
        </li>
    }
}

/// A tool call, entering, at rest or leaving. What it found unfolds under
/// it once it is done; its time sits in a box of its own width.
#[component]
fn CallItem(
    fallback: ToolCall,
    calls: Signal<Vec<ToolCall>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let tool = tool_of(&fallback.tool);
    let call = Memo::new(move |_| calls.with(|calls| current_call_of(calls, &fallback)));
    let status = Memo::new(move |_| call.with(|call| call.status));
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let is_done = Signal::derive(move || status.get() == CallStatus::Done);
    let span = Signal::derive(move || call.with(ToolCall::timespan));
    let label = move || call.with(|call| call.label.clone());
    let result = move || call.with(result_of);
    let tile = tool.map(|tool| {
        view! { <BrandTile brand=tool.brand size=BrandTileSize::Lg title=tool.name /> }
    });

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-start gap-2.5 pb-2">
                {tile}
                <div class="flex min-w-0 flex-1 flex-col">
                    <p class="py-1 text-[13px] leading-5 text-pretty">{label}</p>
                    <Fold open=is_done>
                        <p class="text-muted-foreground text-xs text-pretty">{result}</p>
                    </Fold>
                </div>
                <span class="flex h-7 shrink-0 items-center gap-2">
                    <LiveDuration
                        item=span
                        is_running=is_running
                        class="text-muted-foreground w-11 text-end text-xs"
                    />
                    <CallStatusMark status=status />
                </span>
            </div>
        </li>
    }
}

/// A small run of the agent, playing beside the hero: the plan ticks while
/// two tools are called and their results unfold, under the ink of a run in
/// progress. Clicking in it lets the run end; Replay starts it again.
#[component]
pub fn LiveRun() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let run = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let root = session.node_ref;
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let status = Memo::new(move |_| run.with(|run| run.status));
    let is_running = Signal::derive(move || status.get() == RunStatus::Running);
    let run_word = Signal::derive(move || run_word_of(status.get()).to_string());
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let message = Signal::derive(move || {
        let announcement = announcement_of(status.get());
        spoken_unless(is_autoplaying.get(), announcement).to_string()
    });
    let title = Memo::new(move |_| run.with(|run| run.title.clone()));
    let group_label = move || format!("Run of {}: {}", AGENT.name, title.get());
    let span = Signal::derive(move || run.with(RunSnapshot::timespan));
    let plan = Signal::derive(move || run.with(|run| run.plan.clone()));
    let calls = Signal::derive(move || run.with(|run| run.calls.clone()));
    let step_ids = move || plan.with(|plan| step_ids_of(plan));
    let list = use_presence_list(calls, key_of_call, PresenceMode::Sync);
    use_kept_height(root);

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=root
                class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-h-[21rem] w-full flex-col rounded-2xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <div
                    role="group"
                    aria-label=group_label
                    class="bg-foreground/[0.03] relative isolate flex flex-1 flex-col gap-3 rounded-[calc(var(--radius-2xl)-0.375rem)] p-4"
                >
                    <Wash color="var(--info)" is_shown=is_running />
                    <div class="flex items-center gap-2.5">
                        <MeshTile seed=AGENT.name color=AGENT_COLOR size=MeshTileSize::Lg />
                        <div class="flex min-w-0 flex-1 flex-col">
                            <p class="truncate text-[13px] font-medium">{AGENT.name}</p>
                            <p class="text-muted-foreground truncate text-xs">{title}</p>
                        </div>
                        <div class="flex shrink-0 flex-col items-end text-xs">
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
                    <ol aria-label="Plan" class="flex flex-col">
                        <For each=step_ids key=|step_id| step_id.clone() let:step_id>
                            <PlanRow step_id=step_id plan=plan />
                        </For>
                    </ol>
                    <ul aria-label="Tool calls" class="flex flex-col">
                        <For each=move || list.rows() key=|row| row.key.clone() let:row>
                            <CallItem
                                fallback=row.item
                                calls=calls
                                presence=row.presence
                                motion=presence
                            />
                        </For>
                    </ul>
                </div>
                <div class="flex min-h-9 items-center justify-between gap-2 ps-2.5 pe-1">
                    <span class="text-muted-foreground text-xs">"Illustrative run"</span>
                    <ReplayButton is_shown=can_replay on_replay=session.restart />
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
