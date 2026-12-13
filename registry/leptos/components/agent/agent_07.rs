use leptos::ev;
use leptos::html::{Div, Section};
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CheckIcon, ChevronsUpDownIcon, ListCollapseIcon, PauseIcon, PlayIcon, StopIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::progress::percent_length;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus,
    RiskLevel, RunAgent, RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus, SeriesSlot,
    Timespan, ToolCall, ToolCallPatch, elapsed_of, format_duration, series_color_of,
};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::agent_status::{AgentStatusDot, AgentStatusSize};
use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::cost_figure::CostFigure;
use super::parts::crew::coder;
use super::parts::demo::DECIDE_AFTER_MS;
use super::parts::focus_later::focus_later;
use super::parts::keyed_height::KeyedHeight;
use super::parts::tool_tile::{ToolTile, ToolTileSize};

/// Where the monitor stands, as a person reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MonitorMode {
    Idle,
    Running,
    Waiting,
    Paused,
    Stopped,
    Done,
    Failed,
}

const MODES: [MonitorMode; 7] = [
    MonitorMode::Idle,
    MonitorMode::Running,
    MonitorMode::Waiting,
    MonitorMode::Paused,
    MonitorMode::Stopped,
    MonitorMode::Done,
    MonitorMode::Failed,
];

impl MonitorMode {
    const fn word(self) -> &'static str {
        match self {
            Self::Idle => "Not started",
            Self::Running => "Running",
            Self::Waiting => "Waiting on you",
            Self::Paused => "Paused",
            Self::Stopped => "Stopped",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Paused => "paused",
            Self::Stopped => "stopped",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    const fn dot(self) -> AgentState {
        match self {
            Self::Idle | Self::Paused | Self::Stopped => AgentState::Idle,
            Self::Running => AgentState::Running,
            Self::Waiting => AgentState::Waiting,
            Self::Done => AgentState::Done,
            Self::Failed => AgentState::Failed,
        }
    }
}

fn mode_words() -> Vec<String> {
    let words = MODES.into_iter().map(|mode| mode.word().to_string());
    words.collect()
}

const WAITING_TINT: &str = "background-color:color-mix(in oklab, var(--warning) 14%, transparent)";

const FAILED_TINT: &str =
    "background-color:color-mix(in oklab, var(--destructive) 12%, transparent)";

/// A ticking duration keeps its width, so nothing beside it shifts ten
/// times a second.
const TICKING_TIME: &str = "inline-block min-w-8";

const MONITOR: &str =
    "bg-card hairline-ring ring-border relative rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The fold toggle, which keeps the focus when a control beside it leaves.
const TOGGLE_SELECTOR: &str = "[data-monitor-toggle]";

fn monitor_mode_of(status: RunStatus, is_paused: bool) -> MonitorMode {
    match status {
        RunStatus::Cancelled => return MonitorMode::Stopped,
        RunStatus::Done => return MonitorMode::Done,
        RunStatus::Failed => return MonitorMode::Failed,
        _ => {}
    }
    if is_paused {
        return MonitorMode::Paused;
    }
    match status {
        RunStatus::Waiting => MonitorMode::Waiting,
        RunStatus::Running => MonitorMode::Running,
        _ => MonitorMode::Idle,
    }
}

fn is_ended_mode(mode: MonitorMode) -> bool {
    matches!(
        mode,
        MonitorMode::Done | MonitorMode::Stopped | MonitorMode::Failed
    )
}

fn is_ticking_in(mode: MonitorMode) -> bool {
    matches!(mode, MonitorMode::Running | MonitorMode::Waiting)
}

fn is_open_call(call: &ToolCall) -> bool {
    matches!(call.status, CallStatus::Running | CallStatus::Waiting)
}

fn is_finished_call(call: &ToolCall) -> bool {
    matches!(call.status, CallStatus::Done | CallStatus::Failed)
}

/// The step the agent is on: the last one still open.
fn current_call_of(calls: &[ToolCall]) -> Option<ToolCall> {
    let open = calls.iter().rfind(|call| is_open_call(call));
    open.cloned()
}

fn pending_approval_for(
    approvals: &[ApprovalRequest],
    call: Option<&ToolCall>,
) -> Option<ApprovalRequest> {
    let call = call?;
    let found = approvals.iter().find(|approval| {
        let is_for_call = approval.id == call.id;
        let is_pending = approval.status == ApprovalStatus::Pending;
        is_for_call && is_pending
    });
    found.cloned()
}

fn finished_duration_of(call: &ToolCall) -> String {
    let end = call.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(call.timespan(), end);
    format_duration(elapsed)
}

fn lower_first(text: &str) -> String {
    let mut letters = text.chars();
    let Some(first) = letters.next() else {
        return String::new();
    };
    let lowered: String = first.to_lowercase().collect();
    let rest = letters.as_str();
    format!("{lowered}{rest}")
}

/// A step on the strip.
#[derive(Clone, Debug, PartialEq)]
struct StripPart {
    key: String,
    /// Where the part starts on the strip and how much of it is its own,
    /// both from 0 to 1.
    start: f64,
    share: f64,
    is_open: bool,
    /// Its colour or its hatch, as inline style.
    look: String,
}

/// The strip is drawn one step ahead and travels there at a constant
/// speed, so one transition plays per step and no part is ever laid out
/// again. `GROW` below lasts exactly as long.
const GROW_STEP_MS: u32 = 1000;

const MIN_PART_SHARE: f64 = 0.012;

const GROW: &str = "transition-transform duration-1000 ease-linear motion-reduce:transition-none";

const GLIDE: &str =
    "transition-transform duration-300 ease-(--ease-in-out-strong) motion-reduce:transition-none";

const PART_FRAME: &str = "absolute inset-0 translate-x-(--part-at) overflow-hidden";

const PART_FILL: &str = "absolute inset-0 translate-x-(--fill-at)";

/// Without motion nothing travels, so nothing is drawn ahead of the
/// present.
fn lead_of(is_ticking: bool, should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    if is_ticking {
        return f64::from(GROW_STEP_MS);
    }
    0.0
}

fn travel_of(is_ticking: bool) -> &'static str {
    if is_ticking {
        return GROW;
    }
    GLIDE
}

fn waiting_part() -> String {
    let stripes = hatch_of("var(--warning)", 60.0);
    format!("{WAITING_TINT};background-image:{stripes}")
}

fn failed_part() -> String {
    let stripes = hatch_of("var(--destructive)", 55.0);
    format!("{FAILED_TINT};background-image:{stripes}")
}

fn solid_part_of(call: &ToolCall, series: SeriesSlot, is_current: bool) -> String {
    let color = series_color_of(series);
    if call.status == CallStatus::Failed {
        return failed_part();
    }
    if is_current {
        return format!("background-color:{color}");
    }
    format!("background-color:color-mix(in oklab, {color} 42%, transparent)")
}

fn is_gate_call(call: &ToolCall, approvals: &[ApprovalRequest]) -> bool {
    approvals.iter().any(|approval| approval.id == call.id)
}

/// A step that waited on a person keeps its hatch after the decision: the
/// wait stays in the history.
fn part_look_of(
    call: &ToolCall,
    approvals: &[ApprovalRequest],
    series: SeriesSlot,
    current: Option<&ToolCall>,
) -> String {
    if is_gate_call(call, approvals) {
        return waiting_part();
    }
    let current_id = current.map(|shown| shown.id.as_str());
    let is_current = current_id == Some(call.id.as_str());
    solid_part_of(call, series, is_current)
}

fn first_start_of(calls: &[ToolCall]) -> Option<f64> {
    calls.iter().find_map(|call| call.started_at)
}

fn last_moment_of(calls: &[ToolCall], reach: f64) -> f64 {
    let mut last: Option<f64> = None;
    for call in calls {
        let has_started = call.started_at.is_some();
        if !has_started {
            continue;
        }
        let end = call.ended_at.unwrap_or(reach);
        let previous = last.unwrap_or(end);
        last = Some(previous.max(end));
    }
    last.unwrap_or(reach)
}

/// Where the strip stops: the present while the agent works, the end of its
/// last step once it rests. A run that ended keeps the times it was given,
/// which can be far from the clock of the page.
fn strip_end_of(calls: &[ToolCall], reach: f64, is_ticking: bool) -> f64 {
    if is_ticking {
        return reach;
    }
    last_moment_of(calls, reach)
}

/// Every step sits where it happened in time. While the run fits in the
/// window, a finished part never moves and the open one only grows; a
/// longer run takes the whole strip and every part gives way.
fn strip_parts_of(
    calls: &[ToolCall],
    approvals: &[ApprovalRequest],
    series: SeriesSlot,
    current: Option<&ToolCall>,
    reach: f64,
    end: f64,
    window_ms: f64,
) -> Vec<StripPart> {
    let first_start = first_start_of(calls);
    let origin = first_start.unwrap_or(reach);
    let lived = end - origin;
    let longest = lived.max(window_ms);
    let whole = longest.max(1.0);
    let mut parts = Vec::new();
    for call in calls {
        let Some(started_at) = call.started_at else {
            continue;
        };
        let since_origin = (started_at - origin).max(0.0);
        let elapsed = elapsed_of(call.timespan(), reach);
        let share = elapsed / whole;
        let part = StripPart {
            key: call.id.clone(),
            start: since_origin / whole,
            share: share.max(MIN_PART_SHARE),
            is_open: is_open_call(call),
            look: part_look_of(call, approvals, series, current),
        };
        parts.push(part);
    }
    parts
}

/// A part is a window on the strip with its fill behind it: the window ends
/// where the part ends and the fill starts where it starts, so only what
/// both cover shows. The places are custom properties read by a class: a
/// place written inline would win over the starting style a part is born
/// from.
fn frame_style_of(part: &StripPart) -> String {
    let end = part.start + part.share;
    let offset = (end - 1.0) * 100.0;
    let born_at = (part.start - 1.0) * 100.0;
    let part_at = percent_length(offset);
    let part_born = percent_length(born_at);
    format!("--part-at:{part_at};--part-born:{part_born}")
}

fn fill_style_of(part: &StripPart) -> String {
    let offset = (1.0 - part.share) * 100.0;
    let fill_at = percent_length(offset);
    format!("{};--fill-at:{fill_at}", part.look)
}

fn boundary_style_of(part: &StripPart) -> String {
    let offset = part.start * 100.0;
    let along = percent_length(offset);
    format!("transform:translateX({along})")
}

/// A step that is open starts from nothing, so it is seen growing from its
/// first frame.
fn frame_birth_of(is_open: bool) -> &'static str {
    if is_open {
        return "starting:translate-x-(--part-born)";
    }
    ""
}

fn fill_birth_of(is_open: bool) -> &'static str {
    if is_open {
        return "starting:translate-x-full";
    }
    ""
}

fn later_parts_of(parts: &[StripPart]) -> Vec<StripPart> {
    let later = parts.get(1..).unwrap_or_default();
    later.to_vec()
}

fn part_with_key(parts: &[StripPart], key: &str, fallback: &StripPart) -> StripPart {
    let found = parts.iter().find(|part| part.key == key);
    found.unwrap_or(fallback).clone()
}

fn summary_of(mode: MonitorMode, finished_count: usize) -> String {
    let steps = count_of(finished_count, "step", None);
    match mode {
        MonitorMode::Done => format!("Done after {steps}"),
        MonitorMode::Stopped => format!("Stopped by you after {steps}"),
        MonitorMode::Failed => format!("Failed after {steps}"),
        MonitorMode::Idle => "Waits for its first step".to_string(),
        _ => "Thinking about the next step".to_string(),
    }
}

fn step_title_of(call: &ToolCall, pending: Option<&ApprovalRequest>) -> String {
    let Some(pending) = pending else {
        return call.label.clone();
    };
    pending.title.clone()
}

fn cost_note_of(is_ended: bool) -> &'static str {
    if is_ended {
        return "in total";
    }
    "so far"
}

fn note_of(call: &ToolCall) -> String {
    if call.status == CallStatus::Failed {
        let error = call.error.clone();
        return error.unwrap_or_default();
    }
    String::new()
}

fn failed_tone_of(is_failed: bool) -> &'static str {
    if is_failed {
        return "text-muted-foreground";
    }
    ""
}

fn newest_finished_of(calls: &[ToolCall]) -> Vec<ToolCall> {
    let finished = calls.iter().filter(|call| is_finished_call(call));
    let newest_first = finished.rev();
    newest_first.cloned().collect()
}

fn finished_count_of(calls: &[ToolCall]) -> usize {
    let finished = calls.iter().filter(|call| is_finished_call(call));
    finished.count()
}

fn pause_label_of(is_paused: bool, name: &str) -> String {
    if is_paused {
        return format!("Resume {name}");
    }
    format!("Pause {name}")
}

fn fold_label_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "Unfold the monitor";
    }
    "Fold the monitor into a bar"
}

fn can_pause_in(mode: MonitorMode) -> bool {
    matches!(mode, MonitorMode::Running | MonitorMode::Paused)
}

fn can_stop_in(mode: MonitorMode) -> bool {
    let can_pause = can_pause_in(mode);
    let is_waiting = mode == MonitorMode::Waiting;
    can_pause || is_waiting
}

fn cost_of(agent: &RunAgent) -> f64 {
    agent.cost_usd.unwrap_or(0.0)
}

/// What the monitor shows below its toggle: the bar or the whole card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Look {
    Bar,
    Card,
}

fn look_of(is_folded: bool) -> Look {
    if is_folded {
        return Look::Bar;
    }
    Look::Card
}

fn fold_glyph_of(is_folded: bool) -> AnyView {
    if is_folded {
        return view! { <ChevronsUpDownIcon /> }.into_any();
    }
    view! { <ListCollapseIcon /> }.into_any()
}

fn pause_glyph_of(is_paused: bool) -> AnyView {
    if is_paused {
        return view! { <PlayIcon /> }.into_any();
    }
    view! { <PauseIcon /> }.into_any()
}

fn expanded_of(is_folded: bool) -> String {
    let is_expanded = !is_folded;
    is_expanded.to_string()
}

/// What the agent is on, kept whole so a step that leaves keeps its look.
#[derive(Clone, Debug, PartialEq)]
struct StepView {
    key: String,
    agent_name: String,
    mode: MonitorMode,
    current: Option<ToolCall>,
    pending: Option<ApprovalRequest>,
    finished_count: usize,
}

fn step_key_of(
    current: Option<&ToolCall>,
    pending: Option<&ApprovalRequest>,
    mode: MonitorMode,
) -> String {
    let current_key = current.map_or("rest", |call| call.id.as_str());
    let pending_key = pending.map_or("free", |approval| approval.id.as_str());
    format!("{current_key}-{pending_key}-{}", mode.name())
}

/// The step that waits on a person, and the request it waits on.
#[derive(Clone, Debug, PartialEq)]
struct Ask {
    call: ToolCall,
    approval: ApprovalRequest,
}

fn asks_of(current: Option<ToolCall>, pending: Option<ApprovalRequest>) -> Vec<Ask> {
    let Some(call) = current else {
        return Vec::new();
    };
    let Some(approval) = pending else {
        return Vec::new();
    };
    vec![Ask { call, approval }]
}

fn first_agent_of(run: &RunSnapshot) -> RunAgent {
    let Some(first) = run.agents.first() else {
        return RunAgent::default();
    };
    first.clone()
}

/// A coding agent at work, watched as it goes: its step, the request it
/// waits on, a strip of its steps in time and the ones it finished. Pause,
/// stop or fold it.
#[component]
pub fn Agent07() -> impl IntoView {
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let agent = Signal::derive(move || state.with(|current| first_agent_of(&current.run)));
    let calls = Signal::derive(move || state.with(|current| current.run.calls.clone()));
    let status = Signal::derive(move || state.with(|current| current.run.status));
    let approvals = Signal::derive(move || state.with(|current| current.run.approvals.clone()));
    let is_paused = Signal::derive(move || state.with(|current| current.is_paused));
    let can_replay = Signal::derive(move || {
        let is_ended = state.with(|current| current.run.ended_at.is_some());
        let is_person_left = !is_autoplaying.get();
        is_ended && is_person_left
    });
    let spoken = Signal::derive(move || {
        let announcement = state.with(|current| announcement_of(&current.run, current.is_paused));
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let change_pause =
        Callback::new(move |should_pause: bool| act.run(pause_action_of(should_pause)));
    let allow =
        Callback::new(move |approval_id: String| act.run(MonitorAction::Allow(approval_id)));
    let deny = Callback::new(move |approval_id: String| act.run(MonitorAction::Deny(approval_id)));
    let stop = Callback::new(move |()| act.run(MonitorAction::Stop));
    let is_allow_pressed = Signal::derive(move || pressed.get() == Some("allow"));
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[31.5rem] w-full max-w-[30rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <AgentMonitor
                    agent=agent
                    calls=calls
                    status=status
                    approvals=approvals
                    is_paused=is_paused
                    on_pause_change=change_pause
                    on_stop=stop
                    on_allow=allow
                    on_deny=deny
                    window_ms=WINDOW_MS
                    is_allow_pressed=is_allow_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-between gap-2 px-1">
                <span class="text-muted-foreground text-xs">"Costs are illustrative"</span>
                <ReplayButton is_shown=can_replay on_replay=session.restart />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

/// An agent at work, watched as it goes. The demonstration always passes
/// every option, so the ones it never sets are left out.
#[component]
fn AgentMonitor(
    agent: Signal<RunAgent>,
    /// The agent's steps in order. An approval that gates a step shares
    /// its id.
    calls: Signal<Vec<ToolCall>>,
    status: Signal<RunStatus>,
    approvals: Signal<Vec<ApprovalRequest>>,
    is_paused: Signal<bool>,
    on_pause_change: Callback<bool>,
    on_stop: Callback<()>,
    on_allow: Callback<String>,
    on_deny: Callback<String>,
    /// How much time the strip spans from the first step. While the run
    /// fits in it a finished part never moves and the open one only grows.
    window_ms: f64,
    /// Shows Allow held down, for a demonstration that presses it.
    is_allow_pressed: Signal<bool>,
) -> impl IntoView {
    let is_folded = RwSignal::new(false);
    let root_ref = NodeRef::<Section>::new();
    let body_id = use_id();
    let mode = Memo::new(move |_| monitor_mode_of(status.get(), is_paused.get()));
    let current = Memo::new(move |_| calls.with(|all| current_call_of(all)));
    let pending = Memo::new(move |_| {
        let shown = current.get();
        approvals.with(|all| pending_approval_for(all, shown.as_ref()))
    });
    let section_label = move || agent.with(|current| format!("{} at work", current.name));
    let fold_label = move || fold_label_of(is_folded.get());
    let expanded = move || expanded_of(is_folded.get());
    let folded_key = Signal::derive(move || is_folded.get().to_string());
    let fold_glyph = move || fold_glyph_of(is_folded.get());
    let keep_focus = move || {
        let root = root_ref.get_untracked();
        focus_later(root.map(Into::into), TOGGLE_SELECTOR.to_string());
    };
    let toggle_folded =
        Callback::new(move |_: ev::MouseEvent| is_folded.update(|folded| *folded = !*folded));
    let toggle_pause = Callback::new(move |_: ev::MouseEvent| {
        let is_pausing = !is_paused.get_untracked();
        on_pause_change.run(is_pausing);
    });
    let stop = Callback::new(move |_: ev::MouseEvent| {
        on_stop.run(());
        keep_focus();
    });
    let allow = Callback::new(move |approval_id: String| {
        on_allow.run(approval_id);
        keep_focus();
    });
    let deny = Callback::new(move |approval_id: String| {
        on_deny.run(approval_id);
        keep_focus();
    });
    let look = Signal::derive(move || look_of(is_folded.get()));
    let looks = use_swap(look, |shown: &Look| *shown);
    let fade = Signal::derive(fade_presence);
    let controls_id = body_id.clone();
    let body_id = StoredValue::new(body_id);
    view! {
        <section node_ref=root_ref aria-label=section_label class=MONITOR>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-expanded=expanded
                attr:aria-controls=controls_id
                attr:aria-label=fold_label
                on_click=toggle_folded
                attr:data-monitor-toggle="true"
                class="text-muted-foreground absolute end-2.5 top-2.5 z-10"
            >
                <Swap swap_key=folded_key>{fold_glyph}</Swap>
            </Button>
            <KeyedHeight change_key=folded_key>
                <div class="relative">
                    <For each=move || looks.rows() key=|row| row.key let:row>
                        {
                            let body_id = body_id.get_value();
                            match row.item {
                                Look::Bar => {
                                    view! {
                                        <MonitorBar
                                            presence=row.presence
                                            motion=fade
                                            agent=agent
                                            mode=mode
                                            current=current
                                        />
                                    }
                                        .into_any()
                                }
                                Look::Card => {
                                    view! {
                                        <MonitorCard
                                            body_id=body_id
                                            presence=row.presence
                                            motion=fade
                                            agent=agent
                                            mode=mode
                                            current=current
                                            pending=pending
                                            is_paused=is_paused
                                            calls=calls
                                            approvals=approvals
                                            window_ms=window_ms
                                            is_allow_pressed=is_allow_pressed
                                            on_toggle_pause=toggle_pause
                                            on_stop=stop
                                            on_allow=allow
                                            on_deny=deny
                                        />
                                    }
                                        .into_any()
                                }
                            }
                        }
                    </For>
                </div>
            </KeyedHeight>
        </section>
    }
    .into_any()
}

/// The words of the bar after the name: the step and its time, or where
/// the agent stands.
fn bar_step_of(current: Option<ToolCall>, mode: MonitorMode, is_ticking: Signal<bool>) -> AnyView {
    let Some(call) = current else {
        let word = lower_first(mode.word());
        return view! {
            {word}
            ", "
        }
        .into_any();
    };
    let label = lower_first(&call.label);
    let timespan = call.timespan();
    view! {
        {label}
        ", "
        <LiveDuration item=timespan is_running=is_ticking />
        ", "
    }
    .into_any()
}

/// The monitor folded into one line.
#[component]
fn MonitorBar(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    agent: Signal<RunAgent>,
    mode: Memo<MonitorMode>,
    current: Memo<Option<ToolCall>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let is_ticking = Signal::derive(move || is_ticking_in(mode.get()));
    let dot = Signal::derive(move || mode.get().dot());
    let name = move || agent.with(|shown| shown.name.clone());
    let cost = Signal::derive(move || agent.with(cost_of));
    let step = move || bar_step_of(current.get(), mode.get(), is_ticking);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <div class="flex min-h-11 items-center gap-2.5 py-2 ps-3.5 pe-12">
                <AgentStatusDot status=dot />
                <p class="min-w-0 flex-1 truncate text-[13px] leading-5">
                    <span class="font-medium">{name}</span>
                    ", "
                    {step}
                    <CostFigure usd=cost />
                </p>
            </div>
        </div>
    }
}

/// A control as an icon, named by its tooltip.
#[component]
fn IconAction(
    #[prop(into)] label: Signal<String>,
    on_click: Callback<ev::MouseEvent>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[look.as_str(), "text-muted-foreground", class]);
    let aria_label = move || label.get();
    view! {
        <Tooltip>
            <TooltipTrigger class=classes attr:aria-label=aria_label on_click=on_click>
                {children()}
            </TooltipTrigger>
            <TooltipContent>{move || label.get()}</TooltipContent>
        </Tooltip>
    }
}

/// The whole monitor: the agent, its step and spend, the request it waits
/// on, the strip of its steps and the ones it finished.
#[component]
fn MonitorCard(
    body_id: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    agent: Signal<RunAgent>,
    mode: Memo<MonitorMode>,
    current: Memo<Option<ToolCall>>,
    pending: Memo<Option<ApprovalRequest>>,
    is_paused: Signal<bool>,
    calls: Signal<Vec<ToolCall>>,
    approvals: Signal<Vec<ApprovalRequest>>,
    window_ms: f64,
    is_allow_pressed: Signal<bool>,
    on_toggle_pause: Callback<ev::MouseEvent>,
    on_stop: Callback<ev::MouseEvent>,
    on_allow: Callback<String>,
    on_deny: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let fade = Signal::derive(fade_presence);
    let shown = agent.get_untracked();
    let name = shown.name.clone();
    let tile_name = shown.name.clone();
    let model = shown.model.clone();
    let series = shown.series;
    let is_ticking = Signal::derive(move || is_ticking_in(mode.get()));
    let dot = Signal::derive(move || mode.get().dot());
    let word = Signal::derive(move || mode.get().word().to_string());
    let shows_pause = Memo::new(move |_| can_pause_in(mode.get()));
    let shows_stop = Memo::new(move |_| can_stop_in(mode.get()));
    let pause_name = shown.name.clone();
    let pause_label = Signal::derive(move || pause_label_of(is_paused.get(), &pause_name));
    let stop_label = format!("Stop {}", shown.name);
    let paused_key = Signal::derive(move || is_paused.get().to_string());
    let pause_glyph = move || pause_glyph_of(is_paused.get());
    let pause_action = move || {
        let is_shown = shows_pause.get();
        is_shown.then(|| {
            view! {
                <IconAction label=pause_label on_click=on_toggle_pause>
                    <Swap swap_key=paused_key>{pause_glyph}</Swap>
                </IconAction>
            }
        })
    };
    let stop_action = move || {
        let label = stop_label.clone();
        let is_shown = shows_stop.get();
        is_shown.then(|| {
            view! {
                <IconAction label=label on_click=on_stop class="hover:text-destructive-ink">
                    <StopIcon />
                </IconAction>
            }
        })
    };
    let step_name = shown.name.clone();
    let step = Memo::new(move |_| {
        let shown_mode = mode.get();
        let shown_current = current.get();
        let shown_pending = pending.get();
        let finished_count = calls.with(|all| finished_count_of(all));
        let key = step_key_of(shown_current.as_ref(), shown_pending.as_ref(), shown_mode);
        StepView {
            key,
            agent_name: step_name.clone(),
            mode: shown_mode,
            current: shown_current,
            pending: shown_pending,
            finished_count,
        }
    });
    let steps = use_swap(step, |shown: &StepView| shown.key.clone());
    let asks = Memo::new(move |_| asks_of(current.get(), pending.get()));
    let ask_rows = use_presence_list(
        asks,
        |ask: &Ask| ask.approval.id.clone(),
        PresenceMode::Sync,
    );
    let cost = Signal::derive(move || agent.with(cost_of));
    let is_ended = Signal::derive(move || is_ended_mode(mode.get()));
    view! {
        <div id=body_id class="flex flex-col gap-4 p-4" style=move || presence.style() node_ref=presence.node()>
            <header class="flex items-center gap-3 pe-9">
                <AgentTile name=tile_name series=series size=AgentTileSize::Lg />
                <div class="min-w-0 flex-1">
                    <p class="flex items-baseline gap-2">
                        <span class="text-sm font-medium">{name}</span>
                        <span class="text-muted-foreground truncate text-xs">{model}</span>
                    </p>
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <AgentStatusDot status=dot size=AgentStatusSize::Sm />
                        <WordRoll text=word labels=mode_words() />
                    </p>
                </div>
                <div class="flex items-center">{pause_action}{stop_action}</div>
            </header>
            <div>
                <div class="flex items-start gap-3">
                    <div class="relative min-w-0 flex-1">
                        <For each=move || steps.rows() key=|row| row.key.clone() let:row>
                            <StepRow step=row.item presence=row.presence motion=fade />
                        </For>
                    </div>
                    <MonitorFigure usd=cost is_ended=is_ended />
                </div>
                <For each=move || ask_rows.rows() key=|row| row.key.clone() let:row>
                    <AskRow
                        ask=row.item
                        presence=row.presence
                        motion=row_motion
                        is_allow_pressed=is_allow_pressed
                        on_allow=on_allow
                        on_deny=on_deny
                    />
                </For>
            </div>
            <TimeStrip
                calls=calls
                approvals=approvals
                series=series
                current=current
                is_ticking=is_ticking
                window_ms=window_ms
            />
            <FinishedSteps calls=calls />
        </div>
    }
    .into_any()
}

/// The line over the step's title: the request, or the tool and its time.
fn step_line_of(
    agent_name: &str,
    current: &ToolCall,
    is_asking: bool,
    is_ticking: bool,
) -> AnyView {
    if is_asking {
        let text = format!("{agent_name} needs your OK");
        return view! { <p class="text-warning-foreground text-xs leading-5">{text}</p> }
            .into_any();
    }
    let tool = current.tool.clone();
    let timespan = current.timespan();
    view! {
        <p class="text-muted-foreground flex items-baseline gap-2 text-xs leading-5">
            <span class="font-mono">{tool}</span>
            <LiveDuration item=timespan is_running=is_ticking class=TICKING_TIME />
        </p>
    }
    .into_any()
}

/// What the agent is on: the step that runs, the request that waits, or a
/// line on where it stands.
fn step_identity_of(step: StepView) -> AnyView {
    let Some(current) = step.current else {
        let summary = summary_of(step.mode, step.finished_count);
        return view! { <p class="flex min-h-11 items-center text-[15px] leading-6 font-medium">{summary}</p> }
            .into_any();
    };
    let is_ticking = is_ticking_in(step.mode);
    let is_asking = step.pending.is_some();
    let title = step_title_of(&current, step.pending.as_ref());
    let line = step_line_of(&step.agent_name, &current, is_asking, is_ticking);
    let tool = current.tool.clone();
    view! {
        <div class="flex min-h-11 items-start gap-3">
            <ToolTile tool=tool size=ToolTileSize::Lg />
            <div class="min-w-0 flex-1">
                {line}
                <p class="text-[15px] leading-6 font-medium text-balance">{title}</p>
            </div>
        </div>
    }
    .into_any()
}

/// A step, entering, at rest or leaving.
#[component]
fn StepRow(step: StepView, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! { <div style=move || presence.style() node_ref=presence.node()>{step_identity_of(step)}</div> }
}

/// The figure of the monitor: what the agent has spent. It stays in place
/// while the steps change beside it, so it rolls once each time a step
/// ends, and a last time when the run does.
#[component]
fn MonitorFigure(usd: Signal<f64>, is_ended: Signal<bool>) -> impl IntoView {
    let note = move || cost_note_of(is_ended.get());
    view! {
        <div class="shrink-0 text-end">
            <CostFigure usd=usd class="text-2xl leading-8 font-medium" />
            <p class="text-muted-foreground text-xs">{note}</p>
        </div>
    }
}

/// The command a step asks to run, with Allow and Deny.
#[component]
fn AskRow(
    ask: Ask,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    is_allow_pressed: Signal<bool>,
    on_allow: Callback<String>,
    on_deny: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let asked = ask.approval.command.clone();
    let command = asked.unwrap_or_else(|| ask.call.label.clone());
    let shown_command = command.clone();
    let waiting_since = Timespan {
        started_at: ask.approval.requested_at,
        ended_at: None,
    };
    let detail = ask.approval.detail.clone();
    let detail_line =
        detail.map(|text| view! { <p class="text-muted-foreground text-xs leading-5">{text}</p> });
    let allow_id = ask.approval.id.clone();
    let deny_id = ask.approval.id.clone();
    let allow = Callback::new(move |_: ev::MouseEvent| on_allow.run(allow_id.clone()));
    let deny = Callback::new(move |_: ev::MouseEvent| on_deny.run(deny_id.clone()));
    let allow_class = Signal::derive(move || pressed_solid_of(is_allow_pressed.get()).to_string());
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex flex-col gap-3 pt-3">
                <div class="bg-foreground/[0.04] flex items-start gap-2 rounded-lg py-2 ps-3 pe-1.5">
                    <code class="min-w-0 flex-1 py-0.5 font-mono text-xs leading-5 break-all">
                        <span aria-hidden="true" class="text-muted-foreground select-none">
                            "$ "
                        </span>
                        {shown_command}
                    </code>
                    <CopyButton text=command label="Copy the command" />
                </div>
                {detail_line}
                <div class="flex flex-wrap items-center gap-2">
                    <Button r#type="button" size=ButtonSize::Sm on_click=allow class=allow_class>
                        <CheckIcon />
                        "Allow"
                    </Button>
                    <Button r#type="button" size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=deny>
                        "Deny"
                    </Button>
                    <span class="text-muted-foreground ms-auto text-xs">
                        "Waiting " <LiveDuration item=waiting_since is_running=true class=TICKING_TIME />
                    </span>
                </div>
            </div>
        </div>
    }
    .into_any()
}

/// The steps the agent finished, the newest first.
#[component]
fn FinishedSteps(calls: Signal<Vec<ToolCall>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let newest_first = Memo::new(move |_| calls.with(|all| newest_finished_of(all)));
    let has_none = Memo::new(move |_| newest_first.with(Vec::is_empty));
    let empty_line = move || {
        let is_empty = has_none.get();
        is_empty.then(|| view! { <p class="text-muted-foreground text-xs leading-6">"Each step lands here when it ends"</p> })
    };
    let rows = use_presence_list(
        newest_first,
        |call: &ToolCall| call.id.clone(),
        PresenceMode::Sync,
    );
    view! {
        <div class="flex flex-col gap-1">
            <p class="text-muted-foreground text-xs font-medium">"Finished steps"</p>
            {empty_line}
            <ol aria-label="Finished steps" class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <FinishedStep call=row.item presence=row.presence motion=motion />
                </For>
            </ol>
        </div>
    }
}

/// A finished step, entering or leaving.
#[component]
fn FinishedStep(
    call: ToolCall,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let is_failed = call.status == CallStatus::Failed;
    let label_class = cn(&["truncate text-[13px] leading-6", failed_tone_of(is_failed)]);
    let note = note_of(&call);
    let has_note = !note.is_empty();
    let note_line =
        has_note.then(move || view! { <p class="text-destructive-ink text-xs">{note}</p> });
    let duration = finished_duration_of(&call);
    let tool = call.tool.clone();
    let label = call.label.clone();
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-start gap-3 py-1">
                <ToolTile tool=tool size=ToolTileSize::Sm />
                <div class="min-w-0 flex-1">
                    <p class=label_class>{label}</p>
                    {note_line}
                </div>
                <span class="text-muted-foreground shrink-0 text-xs leading-6 tabular-nums">{duration}</span>
            </div>
        </li>
    }
}

/// The steps of the agent along time, each in its colour, a wait hatched.
#[component]
fn TimeStrip(
    calls: Signal<Vec<ToolCall>>,
    approvals: Signal<Vec<ApprovalRequest>>,
    series: SeriesSlot,
    current: Memo<Option<ToolCall>>,
    is_ticking: Signal<bool>,
    window_ms: f64,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let now = use_live_now(u64::from(GROW_STEP_MS), is_ticking);
    let parts = Memo::new(move |_| {
        let ticking = is_ticking.get();
        let lead = lead_of(ticking, should_reduce_motion.get());
        let reach = now.get() + lead;
        let shown = current.get();
        let all_approvals = approvals.get();
        calls.with(|all| {
            let end = strip_end_of(all, reach, ticking);
            strip_parts_of(
                all,
                &all_approvals,
                series,
                shown.as_ref(),
                reach,
                end,
                window_ms,
            )
        })
    });
    let later_parts = Memo::new(move |_| parts.with(|all| later_parts_of(all)));
    let travel = Signal::derive(move || travel_of(is_ticking.get()));
    view! {
        <div aria-hidden="true" class="bg-foreground/[0.05] relative h-1.5 overflow-hidden rounded-full">
            <For each=move || parts.get() key=|part| part.key.clone() let:part>
                <StripFrame fallback=part parts=parts travel=travel />
            </For>
            <For each=move || later_parts.get() key=|part| part.key.clone() let:part>
                <StripBoundary fallback=part parts=later_parts travel=travel />
            </For>
        </div>
    }
}

/// A part of the strip: a window that ends where the step ends, and the
/// fill behind it that starts where it starts.
#[component]
fn StripFrame(
    fallback: StripPart,
    parts: Memo<Vec<StripPart>>,
    travel: Signal<&'static str>,
) -> impl IntoView {
    let key = fallback.key.clone();
    let part = Memo::new(move |_| parts.with(|all| part_with_key(all, &key, &fallback)));
    let frame_class = move || {
        let birth = part.with(|shown| frame_birth_of(shown.is_open));
        cn(&[PART_FRAME, travel.get(), birth])
    };
    let frame_style = move || part.with(frame_style_of);
    let fill_class = move || {
        let birth = part.with(|shown| fill_birth_of(shown.is_open));
        cn(&[PART_FILL, travel.get(), birth])
    };
    let fill_style = move || part.with(fill_style_of);
    view! {
        <span class=frame_class style=frame_style>
            <span class=fill_class style=fill_style></span>
        </span>
    }
}

/// The line between a part and the one before it.
#[component]
fn StripBoundary(
    fallback: StripPart,
    parts: Memo<Vec<StripPart>>,
    travel: Signal<&'static str>,
) -> impl IntoView {
    let key = fallback.key.clone();
    let part = Memo::new(move |_| parts.with(|all| part_with_key(all, &key, &fallback)));
    let boundary_class = move || cn(&["absolute inset-0", travel.get()]);
    let boundary_style = move || part.with(boundary_style_of);
    view! {
        <span class=boundary_class style=boundary_style>
            <span class="bg-card absolute inset-y-0 -left-px w-0.5"></span>
        </span>
    }
}

const GATE_ID: &str = "tests-ask";

const ALLOWED_RUN_ID: &str = "tests-repeat";

const COMMAND: &str = "pnpm test checkout.spec.ts --repeat 20";

const CODER_ID: &str = "coder";

/// The run takes about seventeen seconds with its approval, so every step
/// fits in a strip that never moves.
const WINDOW_MS: f64 = 18_000.0;

const LOOP_AFTER_MS: f64 = 3000.0;

fn gate() -> ApprovalRequest {
    ApprovalRequest {
        id: GATE_ID.to_string(),
        title: "Run the checkout tests 20 times".to_string(),
        risk: RiskLevel::Low,
        agent_id: Some(CODER_ID.to_string()),
        command: Some(COMMAND.to_string()),
        detail: Some(
            "It runs in the sandbox and writes only the test report. About 30 seconds.".to_string(),
        ),
        ..ApprovalRequest::default()
    }
}

fn initial_run() -> RunSnapshot {
    let agent = RunAgent {
        parent_id: None,
        cost_usd: Some(0.0),
        ..coder()
    };
    RunSnapshot {
        id: "coder-monitor".to_string(),
        title: "Fix the flaky checkout test".to_string(),
        agents: vec![agent],
        ..RunSnapshot::default()
    }
}

fn started(id: &str, tool: &str, label: &str) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        tool: tool.to_string(),
        label: label.to_string(),
        status: CallStatus::Running,
        agent_id: Some(CODER_ID.to_string()),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn call_updated(id: &str, patch: ToolCallPatch) -> RunEvent {
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn finished(id: &str, label: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        label: Some(label.to_string()),
        ..ToolCallPatch::default()
    };
    call_updated(id, patch)
}

fn agent_updated(patch: RunAgentPatch) -> RunEvent {
    RunEvent::AgentUpdated {
        id: CODER_ID.to_string(),
        patch,
    }
}

fn spent(cost_usd: f64) -> RunEvent {
    let patch = RunAgentPatch {
        cost_usd: Some(cost_usd),
        ..RunAgentPatch::default()
    };
    agent_updated(patch)
}

fn agent_status(status: AgentState) -> RunEvent {
    let patch = RunAgentPatch {
        status: Some(status),
        ..RunAgentPatch::default()
    };
    agent_updated(patch)
}

/// What the monitor shows, as the script and the person move it.
#[derive(Clone, Debug, PartialEq)]
struct MonitorState {
    run: RunSnapshot,
    is_paused: bool,
    paused_at: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum MonitorAction {
    Events(RunBatch),
    Pause,
    Resume,
    Allow(String),
    Deny(String),
    Stop,
}

type MonitorStep = SessionStep<MonitorState, MonitorAction>;

fn initial() -> MonitorState {
    MonitorState {
        run: initial_run(),
        is_paused: false,
        paused_at: 0.0,
    }
}

fn with_events(state: &MonitorState, events: Vec<RunEvent>, now: f64) -> MonitorState {
    let run = apply_batch_at(&state.run, &batch_of(events), now);
    MonitorState {
        run,
        ..state.clone()
    }
}

/// The time spent paused is not the step's: its start moves forward by as
/// much when the agent resumes.
fn with_resume(state: &MonitorState, now: f64) -> MonitorState {
    let resumed = MonitorState {
        is_paused: false,
        ..state.clone()
    };
    let current = current_call_of(&state.run.calls);
    let Some(current) = current else {
        return resumed;
    };
    let Some(started_at) = current.started_at else {
        return resumed;
    };
    let paused_for = now - state.paused_at;
    let patch = ToolCallPatch {
        started_at: Some(started_at + paused_for),
        ..ToolCallPatch::default()
    };
    let shifted = call_updated(&current.id, patch);
    with_events(&resumed, vec![shifted], now)
}

fn with_allow(state: &MonitorState, approval_id: &str, now: f64) -> MonitorState {
    let resolution = RunEvent::ApprovalResolved {
        id: approval_id.to_string(),
        decision: ApprovalDecision::Approved,
        scope: None,
    };
    let events = vec![
        resolution,
        finished(GATE_ID, "You allowed the 20 test runs"),
        started(
            ALLOWED_RUN_ID,
            "shell",
            "Running the checkout tests 20 times",
        ),
    ];
    with_events(state, events, now)
}

fn with_deny(state: &MonitorState, approval_id: &str, now: f64) -> MonitorState {
    let resolution = RunEvent::ApprovalResolved {
        id: approval_id.to_string(),
        decision: ApprovalDecision::Denied,
        scope: None,
    };
    let refused = ToolCallPatch {
        status: Some(CallStatus::Failed),
        label: Some("Did not run the tests 20 times".to_string()),
        error: Some("Denied by you".to_string()),
        ..ToolCallPatch::default()
    };
    let events = vec![resolution, call_updated(GATE_ID, refused)];
    with_events(state, events, now)
}

fn with_stop(state: &MonitorState, now: f64) -> MonitorState {
    let current = current_call_of(&state.run.calls);
    let mut events = Vec::new();
    if let Some(current) = current {
        let stopped = ToolCallPatch {
            status: Some(CallStatus::Failed),
            error: Some("Stopped by you".to_string()),
            ..ToolCallPatch::default()
        };
        events.push(call_updated(&current.id, stopped));
    }
    events.push(agent_status(AgentState::Idle));
    events.push(RunEvent::RunFinished(RunOutcome::Cancelled));
    let stopped = with_events(state, events, now);
    MonitorState {
        is_paused: false,
        ..stopped
    }
}

fn apply_at(state: &MonitorState, action: &MonitorAction, now: f64) -> MonitorState {
    match action {
        MonitorAction::Pause => MonitorState {
            is_paused: true,
            paused_at: now,
            ..state.clone()
        },
        MonitorAction::Resume => with_resume(state, now),
        MonitorAction::Allow(approval_id) => with_allow(state, approval_id, now),
        MonitorAction::Deny(approval_id) => with_deny(state, approval_id, now),
        MonitorAction::Stop => with_stop(state, now),
        MonitorAction::Events(events) => {
            let run = apply_batch_at(&state.run, events, now);
            MonitorState {
                run,
                ..state.clone()
            }
        }
    }
}

/// Times are stamped when an action lands, as a backend would stream it.
fn reducer(state: &MonitorState, action: &MonitorAction) -> MonitorState {
    apply_at(state, action, now_ms())
}

fn landing(after: f64, events: Vec<RunEvent>) -> MonitorStep {
    let action = MonitorAction::Events(batch_of(events));
    SessionStep::new(after, action)
}

fn is_gate_decided(state: &MonitorState) -> bool {
    let calls = &state.run.calls;
    let gate = calls.iter().find(|call| call.id == GATE_ID);
    let is_waiting = gate.is_some_and(|call| call.status == CallStatus::Waiting);
    !is_waiting
}

/// The agent's steps wait while a person paused it, and for good once the
/// run is stopped.
fn is_held(state: &MonitorState) -> bool {
    let is_stopped = state.run.status == RunStatus::Cancelled;
    state.is_paused || is_stopped
}

fn pause_action_of(should_pause: bool) -> MonitorAction {
    if should_pause {
        return MonitorAction::Pause;
    }
    MonitorAction::Resume
}

fn script() -> Vec<MonitorStep> {
    let asking = ToolCallPatch {
        status: Some(CallStatus::Waiting),
        ..ToolCallPatch::default()
    };
    let allow = MonitorAction::Allow(GATE_ID.to_string());
    vec![
        landing(
            500.0,
            vec![
                RunEvent::RunStarted { title: None },
                agent_status(AgentState::Running),
            ],
        ),
        landing(
            300.0,
            vec![started(
                "read-spec",
                "read_file",
                "Reading checkout.spec.ts",
            )],
        ),
        landing(
            1300.0,
            vec![finished("read-spec", "Read checkout.spec.ts"), spent(0.004)],
        ),
        landing(
            400.0,
            vec![started("run-tests", "shell", "Running the checkout tests")],
        ),
        landing(
            2600.0,
            vec![
                finished("run-tests", "Ran the checkout tests: 1 of 12 failed"),
                spent(0.011),
            ],
        ),
        landing(
            500.0,
            vec![started("read-mock", "read_file", "Reading payment-mock.ts")],
        ),
        landing(
            1100.0,
            vec![finished("read-mock", "Read payment-mock.ts"), spent(0.016)],
        ),
        landing(
            400.0,
            vec![started(
                "edit-mock",
                "edit_file",
                "Raising the payment timeout to 8s",
            )],
        ),
        landing(
            1500.0,
            vec![
                finished("edit-mock", "Raised the payment timeout to 8s"),
                spent(0.024),
            ],
        ),
        landing(
            400.0,
            vec![
                started(GATE_ID, "shell", "Asking to run the tests 20 times"),
                call_updated(GATE_ID, asking),
                RunEvent::ApprovalRequested(gate()),
            ],
        ),
        SessionStep::new(DECIDE_AFTER_MS, allow)
            .by(StepBy::Person)
            .press("allow")
            .answered_when(is_gate_decided),
        landing(
            3000.0,
            vec![
                finished(
                    ALLOWED_RUN_ID,
                    "Ran the checkout tests 20 times: all passed",
                ),
                spent(0.031),
            ],
        ),
        landing(
            500.0,
            vec![started(
                "changelog",
                "edit_file",
                "Writing the fix into CHANGELOG.md",
            )],
        ),
        landing(
            1200.0,
            vec![
                finished("changelog", "Wrote the fix into CHANGELOG.md"),
                spent(0.035),
            ],
        ),
        landing(300.0, vec![started("commit", "git", "Committing the fix")]),
        landing(
            900.0,
            vec![
                finished(
                    "commit",
                    "Committed \u{201c}Raise the payment mock timeout\u{201d}",
                ),
                spent(0.038),
                agent_status(AgentState::Done),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
    ]
}

fn session_config() -> SessionConfig<MonitorState, MonitorAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_at);
    let config = SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS);
    config.hold_while(is_held)
}

fn announcement_of(run: &RunSnapshot, is_paused: bool) -> String {
    let mode = monitor_mode_of(run.status, is_paused);
    let current = current_call_of(&run.calls);
    let word = mode.word();
    let name = coder().name;
    let Some(current) = current else {
        return format!("{name}: {word}");
    };
    format!("{name}: {word}. {}", current.label)
}
