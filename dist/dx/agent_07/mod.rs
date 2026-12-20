use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CheckIcon, ChevronsUpDownIcon, ListCollapseIcon, PauseIcon, PlayIcon, StopIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::progress::percent_length;
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus,
    RiskLevel, RunAgent, RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus, SeriesSlot,
    Timespan, ToolCall, ToolCallPatch, elapsed_of, format_duration, series_color_of,
};
use crate::components::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::hatch::hatch_of;
use crate::components::motion_presets::{fade_presence, row_presence_of};
use crate::components::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::chat_motion::Swap;
use crate::components::copy_button::CopyButton;
use crate::components::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use self::parts::agent_status::{AgentStatusDot, AgentStatusSize};
use self::parts::agent_tile::{AgentTile, AgentTileSize};
use self::parts::cost_figure::CostFigure;
use self::parts::crew::coder;
use self::parts::demo::DECIDE_AFTER_MS;
use self::parts::focus_later::focus_later;
use self::parts::keyed_height::KeyedHeight;
use self::parts::tool_tile::{ToolTile, ToolTileSize};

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

fn fold_glyph_of(is_folded: bool) -> Element {
    if is_folded {
        return rsx! {
            ChevronsUpDownIcon {}
        };
    }
    rsx! {
        ListCollapseIcon {}
    }
}

fn pause_glyph_of(is_paused: bool) -> Element {
    if is_paused {
        return rsx! {
            PlayIcon {}
        };
    }
    rsx! {
        PauseIcon {}
    }
}

const CARD: &str = "flex flex-col gap-4 p-4";

fn frame_class_of(part: &StripPart, travel: &str) -> String {
    let birth = frame_birth_of(part.is_open);
    cn(&[PART_FRAME, travel, birth])
}

fn fill_class_of(part: &StripPart, travel: &str) -> String {
    let birth = fill_birth_of(part.is_open);
    cn(&[PART_FILL, travel, birth])
}

fn boundary_class_of(travel: &str) -> String {
    cn(&["absolute inset-0", travel])
}

/// A coding agent at work, watched as it goes: its step, the request it
/// waits on, a strip of its steps in time and the ones it finished. Pause,
/// stop or fold it.
#[component]
pub fn Agent07() -> Element {
    let session = use_session(session_config());
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let run = state.run.clone();
    let agent = first_agent_of(&run);
    let is_ended = run.ended_at.is_some();
    let can_replay = is_ended && !is_autoplaying;
    let announcement = announcement_of(&run, state.is_paused);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let is_allow_pressed = pressed == Some("allow");
    let kept = use_kept_height();
    let change_pause =
        EventHandler::new(move |should_pause: bool| session.act(pause_action_of(should_pause)));
    let allow = EventHandler::new(move |approval_id: String| {
        session.act(MonitorAction::Allow(approval_id))
    });
    let deny =
        EventHandler::new(move |approval_id: String| session.act(MonitorAction::Deny(approval_id)));
    let stop = EventHandler::new(move |()| session.act(MonitorAction::Stop));
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[31.5rem] w-full max-w-[30rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                AgentMonitor {
                    agent,
                    calls: run.calls.clone(),
                    status: run.status,
                    approvals: run.approvals.clone(),
                    is_paused: state.is_paused,
                    on_pause_change: change_pause,
                    on_stop: stop,
                    on_allow: allow,
                    on_deny: deny,
                    window_ms: WINDOW_MS,
                    is_allow_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-between gap-2 px-1",
                span { class: "text-muted-foreground text-xs", "Costs are illustrative" }
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |_| session.restart(),
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// An agent at work, watched as it goes. The demonstration always passes
/// every option, so the ones it never sets are left out.
#[component]
fn AgentMonitor(
    agent: RunAgent,
    /// The agent's steps in order. An approval that gates a step shares
    /// its id.
    calls: Vec<ToolCall>,
    status: RunStatus,
    approvals: Vec<ApprovalRequest>,
    is_paused: bool,
    on_pause_change: EventHandler<bool>,
    on_stop: EventHandler<()>,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
    /// How much time the strip spans from the first step. While the run
    /// fits in it a finished part never moves and the open one only grows.
    window_ms: f64,
    /// Shows Allow held down, for a demonstration that presses it.
    is_allow_pressed: bool,
) -> Element {
    let mut is_folded = use_signal(|| false);
    let folded = is_folded();
    let body_id = use_id();
    let mode = monitor_mode_of(status, is_paused);
    let current = current_call_of(&calls);
    let pending = pending_approval_for(&approvals, current.as_ref());
    let section_label = format!("{} at work", agent.name);
    let fold_label = fold_label_of(folded);
    let expanded = expanded_of(folded);
    let folded_key = folded.to_string();
    let toggle_folded = move |_: MouseEvent| is_folded.set(!folded);
    let toggle_pause = EventHandler::new(move |_: MouseEvent| on_pause_change.call(!is_paused));
    let stop = EventHandler::new(move |_: MouseEvent| {
        on_stop.call(());
        focus_later(TOGGLE_SELECTOR.to_string());
    });
    let allow = EventHandler::new(move |approval_id: String| {
        on_allow.call(approval_id);
        focus_later(TOGGLE_SELECTOR.to_string());
    });
    let deny = EventHandler::new(move |approval_id: String| {
        on_deny.call(approval_id);
        focus_later(TOGGLE_SELECTOR.to_string());
    });
    let look = look_of(folded);
    let looks = use_swap(&look, |shown: &Look| *shown);
    let look_rows = looks.rows();
    let fade = fade_presence();
    rsx! {
        section { "aria-label": section_label, class: MONITOR,
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                "aria-expanded": expanded,
                "aria-controls": body_id.clone(),
                "aria-label": fold_label,
                onclick: toggle_folded,
                "data-monitor-toggle": "true",
                class: "text-muted-foreground absolute end-2.5 top-2.5 z-10",
                Swap { swap_key: folded_key.clone(), {fold_glyph_of(folded)} }
            }
            KeyedHeight { change_key: folded_key,
                div { class: "relative",
                    for row in look_rows {
                        MonitorLook {
                            key: "{row.key:?}",
                            look: row.item,
                            presence: row.presence,
                            motion: fade,
                            body_id: body_id.clone(),
                            agent: agent.clone(),
                            mode,
                            current: current.clone(),
                            pending: pending.clone(),
                            is_paused,
                            calls: calls.clone(),
                            approvals: approvals.clone(),
                            window_ms,
                            is_allow_pressed,
                            on_toggle_pause: toggle_pause,
                            on_stop: stop,
                            on_allow: allow,
                            on_deny: deny,
                        }
                    }
                }
            }
        }
    }
}

/// The bar or the whole card, entering, at rest or leaving.
#[component]
fn MonitorLook(
    look: Look,
    presence: PresenceRow,
    motion: PresenceMotion,
    body_id: String,
    agent: RunAgent,
    mode: MonitorMode,
    current: Option<ToolCall>,
    pending: Option<ApprovalRequest>,
    is_paused: bool,
    calls: Vec<ToolCall>,
    approvals: Vec<ApprovalRequest>,
    window_ms: f64,
    is_allow_pressed: bool,
    on_toggle_pause: EventHandler<MouseEvent>,
    on_stop: EventHandler<MouseEvent>,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_card = look == Look::Card;
    let card_id = is_card.then_some(body_id);
    let card_class = is_card.then_some(CARD);
    rsx! {
        div {
            id: card_id,
            class: card_class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_card {
                MonitorCard {
                    agent: agent.clone(),
                    mode,
                    current: current.clone(),
                    pending: pending.clone(),
                    is_paused,
                    calls: calls.clone(),
                    approvals: approvals.clone(),
                    window_ms,
                    is_allow_pressed,
                    on_toggle_pause,
                    on_stop,
                    on_allow,
                    on_deny,
                }
            } else {
                MonitorBar {
                    agent: agent.clone(),
                    mode,
                    current: current.clone(),
                }
            }
        }
    }
}

/// The words of the bar after the name: the step and its time, or where
/// the agent stands.
fn bar_step_of(current: Option<ToolCall>, mode: MonitorMode, is_ticking: bool) -> Element {
    let Some(call) = current else {
        let word = lower_first(mode.word());
        return rsx! {
            "{word}"
            ", "
        };
    };
    let label = lower_first(&call.label);
    rsx! {
        "{label}"
        ", "
        LiveDuration { item: call.timespan(), is_running: is_ticking }
        ", "
    }
}

/// The monitor folded into one line.
#[component]
fn MonitorBar(agent: RunAgent, mode: MonitorMode, current: Option<ToolCall>) -> Element {
    let is_ticking = is_ticking_in(mode);
    let cost = cost_of(&agent);
    let step = bar_step_of(current, mode, is_ticking);
    rsx! {
        div { class: "flex min-h-11 items-center gap-2.5 py-2 ps-3.5 pe-12",
            AgentStatusDot { status: mode.dot() }
            p { class: "min-w-0 flex-1 truncate text-[13px] leading-5",
                span { class: "font-medium", "{agent.name}" }
                ", "
                {step}
                CostFigure { usd: cost }
            }
        }
    }
}

/// A control as an icon, named by its tooltip.
#[component]
fn IconAction(
    #[props(into)] label: String,
    onclick: EventHandler<MouseEvent>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        look.as_str(),
        "text-muted-foreground",
        caller_classes.as_str(),
    ]);
    rsx! {
        Tooltip {
            TooltipTrigger { class: classes, aria_label: label.clone(), onclick, {children} }
            TooltipContent { "{label}" }
        }
    }
}

/// The whole monitor: the agent, its step and spend, the request it waits
/// on, the strip of its steps and the ones it finished.
#[component]
fn MonitorCard(
    agent: RunAgent,
    mode: MonitorMode,
    current: Option<ToolCall>,
    pending: Option<ApprovalRequest>,
    is_paused: bool,
    calls: Vec<ToolCall>,
    approvals: Vec<ApprovalRequest>,
    window_ms: f64,
    is_allow_pressed: bool,
    on_toggle_pause: EventHandler<MouseEvent>,
    on_stop: EventHandler<MouseEvent>,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let fade = fade_presence();
    let is_ticking = is_ticking_in(mode);
    let shows_pause = can_pause_in(mode);
    let shows_stop = can_stop_in(mode);
    let pause_label = pause_label_of(is_paused, &agent.name);
    let stop_label = format!("Stop {}", agent.name);
    let paused_key = is_paused.to_string();
    let model = agent.model.clone().unwrap_or_default();
    let finished_count = finished_count_of(&calls);
    let key = step_key_of(current.as_ref(), pending.as_ref(), mode);
    let step = StepView {
        key,
        agent_name: agent.name.clone(),
        mode,
        current: current.clone(),
        pending: pending.clone(),
        finished_count,
    };
    let steps = use_swap(&step, |shown: &StepView| shown.key.clone());
    let step_rows = steps.rows();
    let asks = asks_of(current.clone(), pending);
    let ask_list = use_presence_list(
        &asks,
        |ask: &Ask| ask.approval.id.clone(),
        PresenceMode::Sync,
    );
    let ask_rows = ask_list.rows();
    let cost = cost_of(&agent);
    let is_ended = is_ended_mode(mode);
    rsx! {
        header { class: "flex items-center gap-3 pe-9",
            AgentTile {
                name: agent.name.clone(),
                series: agent.series,
                size: AgentTileSize::Lg,
            }
            div { class: "min-w-0 flex-1",
                p { class: "flex items-baseline gap-2",
                    span { class: "text-sm font-medium", "{agent.name}" }
                    span { class: "text-muted-foreground truncate text-xs", "{model}" }
                }
                p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    AgentStatusDot { status: mode.dot(), size: AgentStatusSize::Sm }
                    WordRoll { text: mode.word(), labels: mode_words() }
                }
            }
            div { class: "flex items-center",
                if shows_pause {
                    IconAction { label: pause_label, onclick: on_toggle_pause,
                        Swap { swap_key: paused_key, {pause_glyph_of(is_paused)} }
                    }
                }
                if shows_stop {
                    IconAction {
                        label: stop_label,
                        onclick: on_stop,
                        class: "hover:text-destructive-ink",
                        StopIcon {}
                    }
                }
            }
        }
        div {
            div { class: "flex items-start gap-3",
                div { class: "relative min-w-0 flex-1",
                    for row in step_rows {
                        StepRow {
                            key: "{row.key}",
                            step: row.item,
                            presence: row.presence,
                            motion: fade,
                        }
                    }
                }
                MonitorFigure { usd: cost, is_ended }
            }
            for row in ask_rows {
                AskRow {
                    key: "{row.key}",
                    ask: row.item,
                    presence: row.presence,
                    motion: row_motion,
                    is_allow_pressed,
                    on_allow,
                    on_deny,
                }
            }
        }
        TimeStrip {
            calls: calls.clone(),
            approvals,
            series: agent.series,
            current,
            is_ticking,
            window_ms,
        }
        FinishedSteps { calls }
    }
}

/// The line over the step's title: the request, or the tool and its time.
fn step_line_of(
    agent_name: &str,
    current: &ToolCall,
    is_asking: bool,
    is_ticking: bool,
) -> Element {
    if is_asking {
        return rsx! {
            p { class: "text-warning-foreground text-xs leading-5", "{agent_name} needs your OK" }
        };
    }
    rsx! {
        p { class: "text-muted-foreground flex items-baseline gap-2 text-xs leading-5",
            span { class: "font-mono", "{current.tool}" }
            LiveDuration {
                item: current.timespan(),
                is_running: is_ticking,
                class: TICKING_TIME,
            }
        }
    }
}

/// What the agent is on: the step that runs, the request that waits, or a
/// line on where it stands.
fn step_identity_of(step: StepView) -> Element {
    let Some(current) = step.current else {
        let summary = summary_of(step.mode, step.finished_count);
        return rsx! {
            p { class: "flex min-h-11 items-center text-[15px] leading-6 font-medium",
                "{summary}"
            }
        };
    };
    let is_ticking = is_ticking_in(step.mode);
    let is_asking = step.pending.is_some();
    let title = step_title_of(&current, step.pending.as_ref());
    let line = step_line_of(&step.agent_name, &current, is_asking, is_ticking);
    rsx! {
        div { class: "flex min-h-11 items-start gap-3",
            ToolTile { tool: current.tool.clone(), size: ToolTileSize::Lg }
            div { class: "min-w-0 flex-1",
                {line}
                p { class: "text-[15px] leading-6 font-medium text-balance", "{title}" }
            }
        }
    }
}

/// A step, entering, at rest or leaving.
#[component]
fn StepRow(step: StepView, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let identity = step_identity_of(step);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {identity}
        }
    }
}

/// The figure of the monitor: what the agent has spent. It stays in place
/// while the steps change beside it, so it rolls once each time a step
/// ends, and a last time when the run does.
#[component]
fn MonitorFigure(usd: f64, is_ended: bool) -> Element {
    let note = cost_note_of(is_ended);
    rsx! {
        div { class: "shrink-0 text-end",
            CostFigure { usd, class: "text-2xl leading-8 font-medium" }
            p { class: "text-muted-foreground text-xs", "{note}" }
        }
    }
}

/// The command a step asks to run, with Allow and Deny.
#[component]
fn AskRow(
    ask: Ask,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_allow_pressed: bool,
    on_allow: EventHandler<String>,
    on_deny: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let asked = ask.approval.command.clone();
    let command = asked.unwrap_or_else(|| ask.call.label.clone());
    let waiting_since = Timespan {
        started_at: ask.approval.requested_at,
        ended_at: None,
    };
    let allow_id = ask.approval.id.clone();
    let deny_id = ask.approval.id.clone();
    let allow_class = pressed_solid_of(is_allow_pressed).to_string();
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-col gap-3 pt-3",
                div { class: "bg-foreground/[0.04] flex items-start gap-2 rounded-lg py-2 ps-3 pe-1.5",
                    code { class: "min-w-0 flex-1 py-0.5 font-mono text-xs leading-5 break-all",
                        span {
                            "aria-hidden": "true",
                            class: "text-muted-foreground select-none",
                            "$ "
                        }
                        "{command}"
                    }
                    CopyButton { text: command.clone(), label: "Copy the command" }
                }
                if let Some(detail) = ask.approval.detail.clone() {
                    p { class: "text-muted-foreground text-xs leading-5", "{detail}" }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_: MouseEvent| on_allow.call(allow_id.clone()),
                        class: allow_class,
                        CheckIcon {}
                        "Allow"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_: MouseEvent| on_deny.call(deny_id.clone()),
                        "Deny"
                    }
                    span { class: "text-muted-foreground ms-auto text-xs",
                        "Waiting "
                        LiveDuration {
                            item: waiting_since,
                            is_running: true,
                            class: TICKING_TIME,
                        }
                    }
                }
            }
        }
    }
}

/// The steps the agent finished, the newest first.
#[component]
fn FinishedSteps(calls: Vec<ToolCall>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let newest_first = newest_finished_of(&calls);
    let has_finished = !newest_first.is_empty();
    let list = use_presence_list(
        &newest_first,
        |call: &ToolCall| call.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        div { class: "flex flex-col gap-1",
            p { class: "text-muted-foreground text-xs font-medium", "Finished steps" }
            if !has_finished {
                p { class: "text-muted-foreground text-xs leading-6",
                    "Each step lands here when it ends"
                }
            }
            ol { "aria-label": "Finished steps", class: "flex flex-col",
                for row in rows {
                    FinishedStep {
                        key: "{row.key}",
                        call: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}

/// A finished step, entering or leaving.
#[component]
fn FinishedStep(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_failed = call.status == CallStatus::Failed;
    let label_class = cn(&["truncate text-[13px] leading-6", failed_tone_of(is_failed)]);
    let note = note_of(&call);
    let has_note = !note.is_empty();
    let duration = finished_duration_of(&call);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-start gap-3 py-1",
                ToolTile { tool: call.tool.clone(), size: ToolTileSize::Sm }
                div { class: "min-w-0 flex-1",
                    p { class: label_class, "{call.label}" }
                    if has_note {
                        p { class: "text-destructive-ink text-xs", "{note}" }
                    }
                }
                span { class: "text-muted-foreground shrink-0 text-xs leading-6 tabular-nums",
                    "{duration}"
                }
            }
        }
    }
}

/// The steps of the agent along time, each in its colour, a wait hatched.
#[component]
fn TimeStrip(
    calls: Vec<ToolCall>,
    approvals: Vec<ApprovalRequest>,
    series: SeriesSlot,
    current: Option<ToolCall>,
    is_ticking: bool,
    window_ms: f64,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let now = use_live_now(u64::from(GROW_STEP_MS), is_ticking);
    let lead = lead_of(is_ticking, should_reduce_motion());
    let reach = now() + lead;
    let end = strip_end_of(&calls, reach, is_ticking);
    let parts = strip_parts_of(
        &calls,
        &approvals,
        series,
        current.as_ref(),
        reach,
        end,
        window_ms,
    );
    let later_parts = later_parts_of(&parts);
    let travel = travel_of(is_ticking);
    rsx! {
        div {
            "aria-hidden": "true",
            class: "bg-foreground/[0.05] relative h-1.5 overflow-hidden rounded-full",
            for part in parts {
                span {
                    key: "{part.key}",
                    class: frame_class_of(&part, travel),
                    style: frame_style_of(&part),
                    span {
                        class: fill_class_of(&part, travel),
                        style: fill_style_of(&part),
                    }
                }
            }
            for part in later_parts {
                span {
                    key: "{part.key}",
                    class: boundary_class_of(travel),
                    style: boundary_style_of(&part),
                    span { class: "bg-card absolute inset-y-0 -left-px w-0.5" }
                }
            }
        }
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

/// The parts this component shares with others of its category.
pub mod parts;
