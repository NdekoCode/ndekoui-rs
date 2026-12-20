use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BrainIcon, ChevronDownIcon, CircleDashedIcon};
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::use_kept_height::use_kept_height;
use crate::components::agent_run::{
    AddedUsage, CallStatus, PlanStep, PlanStepPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus,
    StepStatus, ToolCall, ToolCallPatch, elapsed_of, format_duration,
};
use crate::components::motion_presets::EASE_OUT_STRONG;
use crate::components::words::{noun_of, words_of};
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::call_status::CallStatusMark;
use crate::components::chat_motion::{Fold, Swap};
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::live_duration::{ClockGate, LiveDuration};
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;
use crate::components::streamed_text::StreamedWords;

use self::parts::in_view::use_in_view;
use self::parts::lab_tile::LabTile;
use self::parts::labs::LabId;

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

/// The reader's choice to open or close the fold, for the phase of the
/// run it was made in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpenChoice {
    phase: u64,
    is_open: bool,
}

/// Whether the run thinks, and how many times that changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ThinkingPhase {
    is_thinking: bool,
    number: u64,
}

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

/// Whether the fold is open: the reader's choice of this phase, else open
/// while the run thinks.
fn open_of(choice: Option<OpenChoice>, phase: u64, is_thinking: bool) -> bool {
    let Some(choice) = choice else {
        return is_thinking;
    };
    if choice.phase != phase {
        return is_thinking;
    }
    choice.is_open
}

/// The phase after `phase` for a run that thinks or not: a new one each
/// time that changes.
fn next_phase_of(phase: ThinkingPhase, is_thinking: bool) -> ThinkingPhase {
    if phase.is_thinking == is_thinking {
        return phase;
    }
    let number = phase.number + 1;
    ThinkingPhase {
        is_thinking,
        number,
    }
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

fn kept_selector_of(mark: String) -> String {
    format!("[data-ndekoui-kept-height=\"{mark}\"]")
}

/// The mark of a step: a dashed circle once skipped, else its call mark.
#[component]
fn StepGlyph(status: StepStatus) -> Element {
    if status == StepStatus::Skipped {
        return rsx! {
            span { class: "inline-flex size-4 shrink-0",
                CircleDashedIcon { class: "text-muted-foreground size-4" }
                span { class: "sr-only", "Skipped" }
            }
        };
    }
    let call_status = call_status_of(status);
    rsx! {
        CallStatusMark { status: call_status }
    }
}

/// One source of the search, popping in as it is found.
#[component]
fn SiteTile(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let site = site_of(&call);
    rsx! {
        li {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if let Some(site) = site {
                CompanyMark { seed: site.site, size: CompanyMarkSize::Sm }
                span { class: "sr-only", "{site.site}" }
            }
        }
    }
}

/// The sources the search has found, and how many.
#[component]
fn SearchRow(calls: Vec<ToolCall>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let tile_motion = tile_motion_of(should_reduce_motion());
    let rows = use_presence_list(
        &calls,
        |call: &ToolCall| call.id.clone(),
        PresenceMode::Sync,
    );
    let list_rows = rows.rows();
    let count = calls.len();
    let count_value = count as f64;
    let noun = noun_of(count, "source", None);
    rsx! {
        span { class: "flex min-w-0 flex-wrap items-center gap-1.5 ps-6",
            ul {
                "aria-label": "Sources found",
                class: "flex items-center gap-1",
                for row in list_rows {
                    SiteTile {
                        key: "{row.key}",
                        call: row.item,
                        presence: row.presence,
                        motion: tile_motion,
                    }
                }
            }
            span { class: "text-muted-foreground text-xs",
                MotionNumber { value: count_value }
                " {noun}"
            }
        }
    }
}

/// The tool a step calls, with how long it has run.
#[component]
fn ToolRow(call: ToolCall) -> Element {
    let is_running = call.status == CallStatus::Running;
    rsx! {
        span { class: "flex min-w-0 items-baseline gap-2 ps-6 text-xs",
            span { class: "text-muted-foreground shrink-0 font-mono", "{call.tool}" }
            span { class: "text-foreground/80 min-w-0 truncate", "{call.label}" }
            LiveDuration {
                item: call.timespan(),
                is_running,
                class: "text-muted-foreground ms-auto shrink-0",
            }
        }
    }
}

/// While it streams, the oldest lines fade under a mask so the newest one
/// stays in view.
#[component]
fn ReasoningRow(shown: usize, is_streaming: bool) -> Element {
    let frame_class = reasoning_frame_of(is_streaming);
    rsx! {
        div { class: "ps-6",
            div { class: frame_class,
                p {
                    StreamedWords {
                        words: words_of(REASONING),
                        shown,
                        is_streaming,
                        keeps_place: false,
                    }
                }
            }
        }
    }
}

/// One step of the thinking, with what it found under it.
#[component]
fn ThinkingStepRow(step_id: String, run: RunSnapshot) -> Element {
    let step = step_of(&run, &step_id);
    let site_calls = site_calls_of(&run);
    let tool_call = tool_call_of(&run);
    let compare_call = compare_call_of(&step, tool_call);
    let is_search = step.id == "search";
    let is_reason = step.id == "reason";
    let has_sites = !site_calls.is_empty();
    let shows_search = is_search && has_sites;
    let shown_reasoning = output_tokens_of(&run);
    let has_reasoning = shown_reasoning > 0;
    let shows_reasoning = is_reason && has_reasoning;
    let is_streaming = step.status == StepStatus::Running;
    let title = step_title_of(&step);
    rsx! {
        li { class: "flex flex-col gap-1.5",
            span { class: "flex items-center gap-2 text-[13px]",
                Swap { swap_key: step.status.name(), class: "size-4 shrink-0",
                    StepGlyph { status: step.status }
                }
                span { class: "min-w-0 truncate", "{title}" }
            }
            AnimatedSize {
                if shows_search {
                    SearchRow { calls: site_calls }
                }
                if let Some(call) = compare_call {
                    ToolRow { call }
                }
                if shows_reasoning {
                    ReasoningRow { shown: shown_reasoning, is_streaming }
                }
            }
        }
    }
}

/// The thinking of a model: a headline that says how long it thought, and
/// its steps under a fold that stays open while it thinks.
#[component]
fn ThinkingBlock(run: RunSnapshot, on_answer_now: EventHandler<()>) -> Element {
    let is_thinking = is_thinking_status(&run);
    let mut open_choice = use_signal(|| None::<OpenChoice>);
    let first_phase = ThinkingPhase {
        is_thinking,
        number: 0,
    };
    let mut phase = use_hook(|| CopyValue::new(first_phase));
    // A new phase of the run drops the reader's choice, as the React item
    // resets it while rendering.
    let next_phase = next_phase_of(*phase.peek(), is_thinking);
    phase.set(next_phase);
    let is_open = open_of(open_choice(), next_phase.number, is_thinking);
    let panel_id = use_id();
    let controls = panel_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let button_motion = button_motion_of(should_reduce_motion());
    let answer_presence = use_presence(is_thinking, button_motion);
    let headline = thought_words_of(&run);
    let headline_class = headline_class_of(is_thinking);
    let has_started = run.started_at.is_some();
    let shows_clock = is_thinking && has_started;
    let chevron_turn = chevron_turn_of(is_open);
    let chevron_class = cn(&[CHEVRON, chevron_turn]);
    let expanded = is_open.to_string();
    let step_ids = plan_ids_of(&run);
    let choice = OpenChoice {
        phase: next_phase.number,
        is_open: !is_open,
    };
    rsx! {
        div { class: BLOCK,
            div { class: "flex items-center gap-2",
                button {
                    r#type: "button",
                    "aria-expanded": expanded,
                    "aria-controls": controls,
                    onclick: move |_| open_choice.set(Some(choice)),
                    class: HEADER_BUTTON,
                    BrainIcon { class: "text-muted-foreground size-4 shrink-0" }
                    span { class: headline_class,
                        WordRoll { text: headline }
                    }
                    if shows_clock {
                        LiveDuration {
                            item: run.timespan(),
                            is_running: is_thinking,
                            class: "text-muted-foreground text-xs",
                        }
                    }
                    ChevronDownIcon { class: chevron_class }
                }
                if answer_presence.is_mounted() {
                    span {
                        class: "flex",
                        style: answer_presence.style(),
                        "data-ndekoui-presence": answer_presence.mark(),
                        onmounted: move |event| answer_presence.on_mounted(event),
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_answer_now.call(()),
                            "Answer now"
                        }
                    }
                }
            }
            Fold { open: is_open, id: panel_id,
                ol { class: "flex flex-col gap-2.5 px-2 pt-1.5 pb-2",
                    for id in step_ids {
                        ThinkingStepRow {
                            key: "{id}",
                            step_id: id.clone(),
                            run: run.clone(),
                        }
                    }
                }
            }
        }
    }
}

/// Follows whether a share of the piece shows, once its root carries the
/// mark its kept height gives it after mount.
#[component]
fn ViewWatch(selector: String, is_in_view: Signal<bool>) -> Element {
    let seen = use_in_view(selector, IN_VIEW_AMOUNT);
    let mut shown = is_in_view;
    use_effect(move || shown.set(seen()));
    rsx! {}
}

/// A model that thinks before it answers: it searches, compares and
/// reasons in a fold that closes once it answers, and can be asked to
/// answer at once.
#[component]
pub fn Answer04() -> Element {
    let mut is_cut = use_signal(|| false);
    let is_in_view = use_signal(|| false);
    let kept = use_kept_height();
    let in_view = is_in_view();
    let cut = is_cut();
    let is_thinking_active = in_view && !cut;
    let thinking_options = RunScriptOptions {
        is_active: is_thinking_active,
        ..RunScriptOptions::new(thinking_run())
    };
    let thinking = use_run_script(thinking_script(), thinking_options);
    let has_ended = has_thinking_ended(&thinking.snapshot);
    let is_answer_active = in_view && has_ended;
    let answer_options = RunScriptOptions {
        is_active: is_answer_active,
        ..RunScriptOptions::new(answer_run())
    };
    let answer = use_run_script(answer_script(), answer_options);
    let answer_shown = output_tokens_of(&answer.snapshot);
    let is_answering = answer.snapshot.status == RunStatus::Running;
    let has_answer = answer_shown > 0;
    let announcement = announcement_of(&thinking.snapshot, &answer.snapshot);
    let thinking_store = thinking.store.clone();
    let answer_now = move |()| {
        let snapshot = thinking_store.snapshot();
        let unfinished = snapshot.plan.iter().filter(|step| is_unfinished(step));
        for step in unfinished {
            thinking_store.dispatch(step_event(&step.id, StepStatus::Skipped));
        }
        let running_calls = snapshot
            .calls
            .iter()
            .filter(|call| call.status == CallStatus::Running);
        for call in running_calls {
            thinking_store.dispatch(call_done_event(&call.id));
        }
        thinking_store.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
        is_cut.set(true);
    };
    let restart_thinking = thinking.restart;
    let restart_answer = answer.restart;
    let replay = move |()| {
        is_cut.set(false);
        restart_thinking.call(());
        restart_answer.call(());
    };
    let watched = kept.mark().map(kept_selector_of);
    rsx! {
        div {
            class: ROOT,
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| kept.on_mounted(event),
            div { class: "flex justify-end",
                p { class: QUESTION_BUBBLE, "{QUESTION}" }
            }
            div { class: "flex items-start gap-2.5",
                LabTile { lab: LabId::Anthropic, class: "mt-1.5" }
                div { class: "flex min-w-0 flex-1 flex-col gap-3",
                    ClockGate { is_active: is_in_view,
                        ThinkingBlock {
                            run: thinking.snapshot.clone(),
                            on_answer_now: answer_now,
                        }
                    }
                    AnimatedSize {
                        if has_answer {
                            p { class: "text-sm leading-relaxed",
                                StreamedWords {
                                    words: words_of(ANSWER),
                                    shown: answer_shown,
                                    is_streaming: is_answering,
                                    keeps_place: false,
                                }
                            }
                        }
                    }
                }
            }
            div { class: "-mt-2 flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: answer.is_finished,
                    on_replay: replay,
                    label: "Ask again",
                }
            }
            LiveRegion { message: announcement }
            if let Some(selector) = watched {
                ViewWatch { selector, is_in_view }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
