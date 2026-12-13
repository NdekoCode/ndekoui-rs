use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BrainIcon, ChevronDownIcon, CircleDashedIcon};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};

use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{
    AddedUsage, CallStatus, PlanStep, PlanStepPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus,
    StepStatus, ToolCall, ToolCallPatch, elapsed_of, format_duration,
};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::words::{noun_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::streamed_text::StreamedWords;

use super::parts::in_view::use_in_view;
use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;

const SEARCH_TOOL: &str = "web_search";

const IN_VIEW_AMOUNT: f64 = 0.3;

const BLOCK: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-1.5";

const HEADER_BUTTON: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex h-8 min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-lg px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const HEADLINE: &str = "min-w-0 truncate font-medium";

const CHEVRON: &str = "text-muted-foreground ms-auto size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const REASONING_FRAME: &str =
    "text-muted-foreground flex flex-col justify-end text-[13px] leading-relaxed";

const STREAMING_FRAME: &str =
    "max-h-[4.6lh] overflow-hidden [mask-image:linear-gradient(to_bottom,transparent,black_45%)]";

const ROOT: &str = "bg-card hairline-ring ring-border flex w-full max-w-[34rem] flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const QUESTION_BUBBLE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] max-w-[85%] rounded-xl px-3.5 py-2 text-sm leading-relaxed text-balance";

const QUESTION: &str = "Which supplier is cheapest for 50 pallets a month?";

/// A site the search found, known by the id of its call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ThinkingSite {
    id: &'static str,
    site: &'static str,
}

const SITES: [ThinkingSite; 5] = [
    ThinkingSite {
        id: "brightmoor",
        site: "brightmoor-supply.example",
    },
    ThinkingSite {
        id: "harbourline",
        site: "harbourline-freight.example",
    },
    ThinkingSite {
        id: "northgate",
        site: "northgate-freight.example",
    },
    ThinkingSite {
        id: "palletwatch",
        site: "palletwatch.example",
    },
    ThinkingSite {
        id: "freightdesk",
        site: "freightdesk.example",
    },
];

const REASONING: &str = "Fifty pallets a month sits above the 40 pallet line, so Brightmoor bills its flat 18.40 EUR. Harbourline still uses tiers, and 50 pallets land in tier two at 15.60 EUR. Northgate quotes 17.10 EUR flat but adds a 60 EUR monthly fee, which comes to 1.20 EUR on each of the 50 pallets. Harbourline stays the cheapest, Northgate and Brightmoor end up close.";

const ANSWER: &str = "Harbourline is the cheapest for 50 pallets a month, at 780 EUR. Northgate comes to 915 EUR once its monthly fee is added, and Brightmoor to 920 EUR with its flat fee of 18.40 EUR per pallet.";

const SITE_MS: u64 = 340;

const REASON_WORD_MS: u64 = 60;

const ANSWER_WORD_MS: u64 = 45;

const TILE_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

const BUTTON_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const TILE_ENTER: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        ..Target::NONE
    },
    transition: TILE_TRANSITION,
    delay: 0.0,
    exit_transition: TILE_TRANSITION,
    exit_delay: 0.0,
};

const FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

const BUTTON_ENTER: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.95),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.95),
        ..Target::NONE
    },
    transition: BUTTON_TRANSITION,
    delay: 0.0,
    exit_transition: BUTTON_TRANSITION,
    exit_delay: 0.0,
};

fn tile_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    TILE_ENTER
}

fn button_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    BUTTON_ENTER
}

/// The call mark a step shows, for every status but skipped.
fn call_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Running => CallStatus::Running,
        StepStatus::Done => CallStatus::Done,
        StepStatus::Failed => CallStatus::Failed,
        StepStatus::Upcoming | StepStatus::Skipped => CallStatus::Queued,
    }
}

fn is_thinking_status(run: &RunSnapshot) -> bool {
    let is_idle = run.status == RunStatus::Idle;
    let is_running = run.status == RunStatus::Running;
    is_idle || is_running
}

fn site_calls_of(run: &RunSnapshot) -> Vec<ToolCall> {
    let found = run.calls.iter().filter(|call| call.tool == SEARCH_TOOL);
    found.cloned().collect()
}

fn tool_call_of(run: &RunSnapshot) -> Option<ToolCall> {
    let found = run.calls.iter().find(|call| call.tool != SEARCH_TOOL);
    found.cloned()
}

fn site_of(call: &ToolCall) -> Option<ThinkingSite> {
    SITES.into_iter().find(|site| site.id == call.id)
}

fn thought_words_of(run: &RunSnapshot) -> String {
    if is_thinking_status(run) {
        return "Thinking".to_string();
    }
    let started = run.started_at.unwrap_or(0.0);
    let end = run.ended_at.unwrap_or(started);
    let elapsed = elapsed_of(run.timespan(), end);
    let duration = format_duration(elapsed);
    if run.status == RunStatus::Cancelled {
        return format!("Thought for {duration}, answered early");
    }
    format!("Thought for {duration}")
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn headline_class_of(is_thinking: bool) -> String {
    if is_thinking {
        return cn(&[HEADLINE, "animate-pulse"]);
    }
    HEADLINE.to_string()
}

fn step_title_of(step: &PlanStep) -> String {
    if step.id != "search" {
        return step.title.clone();
    }
    if step.status == StepStatus::Running {
        return "Searching".to_string();
    }
    "Searched".to_string()
}

fn compare_call_of(step: &PlanStep, call: Option<ToolCall>) -> Option<ToolCall> {
    if step.id != "compare" {
        return None;
    }
    call
}

fn reasoning_frame_of(is_streaming: bool) -> String {
    if is_streaming {
        return cn(&[REASONING_FRAME, STREAMING_FRAME]);
    }
    REASONING_FRAME.to_string()
}

fn step_of(run: &RunSnapshot, id: &str) -> PlanStep {
    let found = run.plan.iter().find(|step| step.id == id);
    found.cloned().unwrap_or_default()
}

fn plan_ids_of(run: &RunSnapshot) -> Vec<String> {
    run.plan.iter().map(|step| step.id.clone()).collect()
}

fn output_tokens_of(run: &RunSnapshot) -> usize {
    let tokens = run.usage.output_tokens;
    tokens as usize
}

fn step_event(id: &str, status: StepStatus) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    };
    RunEvent::StepUpdated {
        id: id.to_string(),
        patch,
    }
}

fn call_done_event(id: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn token_event() -> RunEvent {
    let added = AddedUsage {
        output_tokens: Some(1.0),
        ..AddedUsage::default()
    };
    RunEvent::UsageAdded(added)
}

fn script_step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn plan_step_of(id: &str, title: &str) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        ..PlanStep::default()
    }
}

fn thinking_run() -> RunSnapshot {
    let plan = vec![
        plan_step_of("question", "Read the question"),
        plan_step_of("search", "Search"),
        plan_step_of("compare", "Compare the price lists"),
        plan_step_of("reason", "Work out the cheapest"),
    ];
    RunSnapshot {
        id: "thinking".to_string(),
        title: "Thinking".to_string(),
        plan,
        ..RunSnapshot::default()
    }
}

fn answer_run() -> RunSnapshot {
    RunSnapshot {
        id: "answer".to_string(),
        title: "Answer".to_string(),
        ..RunSnapshot::default()
    }
}

fn site_call_of(site: ThinkingSite) -> ToolCall {
    ToolCall {
        id: site.id.to_string(),
        tool: SEARCH_TOOL.to_string(),
        label: site.site.to_string(),
        status: CallStatus::Done,
        ..ToolCall::default()
    }
}

fn compare_call() -> ToolCall {
    let input = vec![
        ("pallets".to_string(), JsonValue::Number(50.0)),
        ("suppliers".to_string(), JsonValue::Number(3.0)),
    ];
    ToolCall {
        id: "compare".to_string(),
        tool: "compare_prices".to_string(),
        label: "Compared 3 price lists for 50 pallets".to_string(),
        status: CallStatus::Running,
        input: Some(input),
        ..ToolCall::default()
    }
}

fn thinking_script() -> Vec<RunScriptStep> {
    let started = RunEvent::RunStarted { title: None };
    let mut steps = vec![
        script_step(400, started),
        script_step(0, step_event("question", StepStatus::Running)),
        script_step(500, step_event("question", StepStatus::Done)),
        script_step(0, step_event("search", StepStatus::Running)),
    ];
    for site in SITES {
        let call = site_call_of(site);
        steps.push(script_step(SITE_MS, RunEvent::CallStarted(call)));
    }
    steps.push(script_step(200, step_event("search", StepStatus::Done)));
    steps.push(script_step(0, step_event("compare", StepStatus::Running)));
    steps.push(script_step(0, RunEvent::CallStarted(compare_call())));
    steps.push(script_step(1300, call_done_event("compare")));
    steps.push(script_step(0, step_event("compare", StepStatus::Done)));
    steps.push(script_step(0, step_event("reason", StepStatus::Running)));
    let reasoning_words = words_of(REASONING);
    for _ in &reasoning_words {
        steps.push(script_step(REASON_WORD_MS, token_event()));
    }
    steps.push(script_step(0, step_event("reason", StepStatus::Done)));
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    steps.push(script_step(0, finished));
    steps
}

fn answer_script() -> Vec<RunScriptStep> {
    let started = RunEvent::RunStarted { title: None };
    let mut steps = vec![script_step(250, started)];
    let answer_words = words_of(ANSWER);
    for _ in &answer_words {
        steps.push(script_step(ANSWER_WORD_MS, token_event()));
    }
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    steps.push(script_step(0, finished));
    steps
}

fn has_thinking_ended(run: &RunSnapshot) -> bool {
    let is_done = run.status == RunStatus::Done;
    let is_cancelled = run.status == RunStatus::Cancelled;
    is_done || is_cancelled
}

fn running_step_id_of(run: &RunSnapshot) -> Option<String> {
    let running = run
        .plan
        .iter()
        .find(|step| step.status == StepStatus::Running);
    running.map(|step| step.id.clone())
}

fn announcement_of(thinking: &RunSnapshot, answer: &RunSnapshot) -> String {
    if answer.status == RunStatus::Done {
        return "Answer ready".to_string();
    }
    if answer.status == RunStatus::Running {
        let thought = thought_words_of(thinking);
        return format!("{thought}. Answering");
    }
    let running = running_step_id_of(thinking);
    if running.as_deref() == Some("search") {
        return "Searching sources".to_string();
    }
    if running.as_deref() == Some("reason") {
        return "Reasoning".to_string();
    }
    if thinking.status == RunStatus::Running {
        return "Thinking".to_string();
    }
    String::new()
}

fn is_unfinished(step: &PlanStep) -> bool {
    let is_upcoming = step.status == StepStatus::Upcoming;
    let is_running = step.status == StepStatus::Running;
    is_upcoming || is_running
}

/// The mark of a step: a dashed circle once skipped, else its call mark.
#[component]
fn StepGlyph(status: Signal<StepStatus>) -> impl IntoView {
    let is_skipped = move || status.get() == StepStatus::Skipped;
    let call_status = Signal::derive(move || call_status_of(status.get()));
    let mark = move || view! { <CallStatusMark status=call_status /> };
    view! {
        <Show when=is_skipped fallback=mark>
            <span class="inline-flex size-4 shrink-0">
                <CircleDashedIcon class="text-muted-foreground size-4" />
                <span class="sr-only">"Skipped"</span>
            </span>
        </Show>
    }
}

/// One source of the search, popping in as it is found.
#[component]
fn SiteTile(
    call: ToolCall,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let site = site_of(&call);
    let tile = site.map(|site| {
        view! {
            <CompanyMark seed=site.site size=CompanyMarkSize::Sm />
            <span class="sr-only">{site.site}</span>
        }
    });
    view! {
        <li class="flex" style=move || presence.style() node_ref=presence.node()>
            {tile}
        </li>
    }
}

/// The sources the search has found, and how many.
#[component]
fn SearchRow(calls: Signal<Vec<ToolCall>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let tile_motion = Signal::derive(move || tile_motion_of(should_reduce_motion.get()));
    let rows = use_presence_list(calls, |call: &ToolCall| call.id.clone(), PresenceMode::Sync);
    let count = Signal::derive(move || calls.with(Vec::len));
    let count_value = Signal::derive(move || count.get() as f64);
    let noun = move || noun_of(count.get(), "source", None);
    view! {
        <span class="flex min-w-0 flex-wrap items-center gap-1.5 ps-6">
            <ul aria-label="Sources found" class="flex items-center gap-1">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <SiteTile call=row.item presence=row.presence motion=tile_motion />
                </For>
            </ul>
            <span class="text-muted-foreground text-xs">
                <MotionNumber value=count_value />
                " "
                {noun}
            </span>
        </span>
    }
}

/// The tool a step calls, with how long it has run.
#[component]
fn ToolRow(call: Signal<ToolCall>) -> impl IntoView {
    let is_running = Signal::derive(move || call.with(|call| call.status == CallStatus::Running));
    let timespan = Signal::derive(move || call.with(ToolCall::timespan));
    let tool = move || call.with(|call| call.tool.clone());
    let label = move || call.with(|call| call.label.clone());
    view! {
        <span class="flex min-w-0 items-baseline gap-2 ps-6 text-xs">
            <span class="text-muted-foreground shrink-0 font-mono">{tool}</span>
            <span class="text-foreground/80 min-w-0 truncate">{label}</span>
            <LiveDuration
                item=timespan
                is_running=is_running
                class="text-muted-foreground ms-auto shrink-0"
            />
        </span>
    }
}

/// While it streams, the oldest lines fade under a mask so the newest one
/// stays in view.
#[component]
fn ReasoningRow(shown: Signal<usize>, is_streaming: Signal<bool>) -> impl IntoView {
    let frame_class = move || reasoning_frame_of(is_streaming.get());
    view! {
        <div class="ps-6">
            <div class=frame_class>
                <p>
                    <StreamedWords
                        words=words_of(REASONING)
                        shown=shown
                        is_streaming=is_streaming
                        keeps_place=false
                    />
                </p>
            </div>
        </div>
    }
}

/// One step of the thinking, with what it found under it.
#[component]
fn ThinkingStepRow(step_id: String, run: Signal<RunSnapshot>) -> impl IntoView {
    let id = StoredValue::new(step_id);
    let step = Signal::derive(move || run.with(|run| id.with_value(|id| step_of(run, id))));
    let status = Signal::derive(move || step.with(|step| step.status));
    let status_key = Signal::derive(move || status.get().name().to_string());
    let title = move || step.with(step_title_of);
    let site_calls = Signal::derive(move || run.with(site_calls_of));
    let compare_call = Signal::derive(move || {
        let call = run.with(tool_call_of);
        step.with(|step| compare_call_of(step, call))
    });
    let has_compare_call = move || compare_call.with(Option::is_some);
    let shown_compare_call = Signal::derive(move || compare_call.get().unwrap_or_default());
    let shown_reasoning = Signal::derive(move || run.with(output_tokens_of));
    let shows_search = move || {
        let is_search = id.with_value(|id| id == "search");
        let has_sites = site_calls.with(|calls| !calls.is_empty());
        is_search && has_sites
    };
    let shows_reasoning = move || {
        let is_reason = id.with_value(|id| id == "reason");
        let has_reasoning = shown_reasoning.get() > 0;
        is_reason && has_reasoning
    };
    let is_streaming = Signal::derive(move || status.get() == StepStatus::Running);
    view! {
        <li class="flex flex-col gap-1.5">
            <span class="flex items-center gap-2 text-[13px]">
                <Swap swap_key=status_key class="size-4 shrink-0">
                    <StepGlyph status=status />
                </Swap>
                <span class="min-w-0 truncate">{title}</span>
            </span>
            <AnimatedSize>
                <Show when=shows_search>
                    <SearchRow calls=site_calls />
                </Show>
                <Show when=has_compare_call>
                    <ToolRow call=shown_compare_call />
                </Show>
                <Show when=shows_reasoning>
                    <ReasoningRow shown=shown_reasoning is_streaming=is_streaming />
                </Show>
            </AnimatedSize>
        </li>
    }
}

/// The thinking of a model: a headline that says how long it thought, and
/// its steps under a fold that stays open while it thinks.
#[component]
fn ThinkingBlock(run: Signal<RunSnapshot>, on_answer_now: Callback<()>) -> impl IntoView {
    let is_thinking = Memo::new(move |_| run.with(is_thinking_status));
    let open_choice = RwSignal::new(None::<bool>);
    let was_thinking = StoredValue::new(is_thinking.get_untracked());
    // A new phase of the run drops the reader's choice, as the React item
    // resets it while rendering.
    ImmediateEffect::new_scoped(move || {
        let thinking_now = is_thinking.get();
        let thinking_before = was_thinking.get_value();
        if thinking_now == thinking_before {
            return;
        }
        was_thinking.set_value(thinking_now);
        open_choice.set(None);
    });
    let is_open = Signal::derive(move || {
        let choice = open_choice.get();
        let thinking = is_thinking.get();
        choice.unwrap_or(thinking)
    });
    let panel_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let button_motion = Signal::derive(move || button_motion_of(should_reduce_motion.get()));
    let answer_presence = use_presence(is_thinking, button_motion);
    let headline = Signal::derive(move || run.with(thought_words_of));
    let headline_class = move || headline_class_of(is_thinking.get());
    let shows_clock = move || {
        let thinking = is_thinking.get();
        let has_started = run.with(|run| run.started_at.is_some());
        thinking && has_started
    };
    let run_timespan = Signal::derive(move || run.with(RunSnapshot::timespan));
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let expanded = move || is_open.get().to_string();
    let toggle = move |_| {
        let was_open = is_open.get_untracked();
        open_choice.set(Some(!was_open));
    };
    let step_ids = move || run.with(plan_ids_of);
    view! {
        <div class=BLOCK>
            <div class="flex items-center gap-2">
                <button
                    type="button"
                    aria-expanded=expanded
                    aria-controls=panel_id.clone()
                    on:click=toggle
                    class=HEADER_BUTTON
                >
                    <BrainIcon class="text-muted-foreground size-4 shrink-0" />
                    <span class=headline_class>
                        <WordRoll text=headline />
                    </span>
                    <Show when=shows_clock>
                        <LiveDuration
                            item=run_timespan
                            is_running=is_thinking
                            class="text-muted-foreground text-xs"
                        />
                    </Show>
                    <ChevronDownIcon class=chevron_class />
                </button>
                <Show when=move || answer_presence.is_mounted()>
                    <span
                        class="flex"
                        style=move || answer_presence.style()
                        node_ref=answer_presence.node()
                    >
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=move |_| on_answer_now.run(())
                        >
                            "Answer now"
                        </Button>
                    </span>
                </Show>
            </div>
            <Fold open=is_open id=panel_id>
                <ol class="flex flex-col gap-2.5 px-2 pt-1.5 pb-2">
                    <For each=step_ids key=|id| id.clone() let:id>
                        <ThinkingStepRow step_id=id run=run />
                    </For>
                </ol>
            </Fold>
        </div>
    }
}

/// A model that thinks before it answers: it searches, compares and
/// reasons in a fold that closes once it answers, and can be asked to
/// answer at once.
#[component]
pub fn Answer04() -> impl IntoView {
    let is_cut = RwSignal::new(false);
    let root_ref = NodeRef::<Div>::new();
    let is_in_view = use_in_view(root_ref, IN_VIEW_AMOUNT);
    let is_thinking_active = Signal::derive(move || {
        let in_view = is_in_view.get();
        let cut = is_cut.get();
        in_view && !cut
    });
    let thinking_options = RunScriptOptions {
        is_active: is_thinking_active,
        ..RunScriptOptions::new(thinking_run())
    };
    let thinking = use_run_script(thinking_script(), thinking_options);
    let thinking_snapshot = thinking.snapshot;
    let is_answer_active = Signal::derive(move || {
        let in_view = is_in_view.get();
        let has_ended = thinking_snapshot.with(has_thinking_ended);
        in_view && has_ended
    });
    let answer_options = RunScriptOptions {
        is_active: is_answer_active,
        ..RunScriptOptions::new(answer_run())
    };
    let answer = use_run_script(answer_script(), answer_options);
    let answer_snapshot = answer.snapshot;
    let answer_shown = Signal::derive(move || answer_snapshot.with(output_tokens_of));
    let is_answering =
        Signal::derive(move || answer_snapshot.with(|run| run.status == RunStatus::Running));
    let has_answer = move || answer_shown.get() > 0;
    let announcement = Signal::derive(move || {
        let thought = thinking_snapshot.get();
        answer_snapshot.with(|answered| announcement_of(&thought, answered))
    });
    let thinking_store = StoredValue::new(thinking.store.clone());
    let answer_now = Callback::new(move |()| {
        let store = thinking_store.get_value();
        let snapshot = store.snapshot();
        let unfinished = snapshot.plan.iter().filter(|step| is_unfinished(step));
        for step in unfinished {
            store.dispatch(step_event(&step.id, StepStatus::Skipped));
        }
        let running_calls = snapshot
            .calls
            .iter()
            .filter(|call| call.status == CallStatus::Running);
        for call in running_calls {
            store.dispatch(call_done_event(&call.id));
        }
        store.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
        is_cut.set(true);
    });
    let restart_thinking = thinking.restart;
    let restart_answer = answer.restart;
    let replay = Callback::new(move |()| {
        is_cut.set(false);
        restart_thinking.run(());
        restart_answer.run(());
    });
    use_kept_height(root_ref);
    view! {
        <div node_ref=root_ref class=ROOT>
            <div class="flex justify-end">
                <p class=QUESTION_BUBBLE>{QUESTION}</p>
            </div>
            <div class="flex items-start gap-2.5">
                <LabTile lab=LabId::Anthropic class="mt-1.5" />
                <div class="flex min-w-0 flex-1 flex-col gap-3">
                    <ClockGate is_active=is_in_view>
                        <ThinkingBlock run=thinking_snapshot on_answer_now=answer_now />
                    </ClockGate>
                    <AnimatedSize>
                        <Show when=has_answer>
                            <p class="text-sm leading-relaxed">
                                <StreamedWords
                                    words=words_of(ANSWER)
                                    shown=answer_shown
                                    is_streaming=is_answering
                                    keeps_place=false
                                />
                            </p>
                        </Show>
                    </AnimatedSize>
                </div>
            </div>
            <div class="-mt-2 flex h-7 items-center justify-end">
                <ReplayButton is_shown=answer.is_finished on_replay=replay label="Ask again" />
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}
