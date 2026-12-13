use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, HandIcon};
use ndekoui_leptos::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus,
    RiskLevel, RunAgent, RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus, SeriesSlot,
    ToolCall, ToolCallPatch, pending_approvals_of, series_color_of,
};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, batch_of, reduce_batch, resting_of,
};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger, Side,
};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tooltip::{Align, Tooltip, TooltipContent, TooltipTrigger};

use super::parts::agent_status::{AgentStatusDot, AgentStatusSize, pulsing_ids_of, status_word_of};
use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::{RUN_TITLE, coder, planner, researcher, reviewer, writer};
use super::parts::demo::DECIDE_AFTER_MS;

/// A crew drawn as lanes along one clock: each task a bar in its agent's
/// lane, each hand-off a curve between lanes, and a request to approve on
/// the lane that waits for it.
#[component]
pub fn Agent02() -> impl IntoView {
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let title = move || state.with(|run| run.title.clone());
    let timespan = Signal::derive(move || state.with(RunSnapshot::timespan));
    let is_live = Signal::derive(move || state.with(is_live_run));
    let has_started = Memo::new(move |_| state.with(|run| run.started_at.is_some()));
    let can_replay = Signal::derive(move || {
        let is_ended = state.with(|run| run.ended_at.is_some());
        let is_person_left = !is_autoplaying.get();
        is_ended && is_person_left
    });
    let spoken = Signal::derive(move || {
        let said = state.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &said).to_string()
    });
    let approve =
        Callback::new(move |approval_id: String| act.run(approved_batch_of(&approval_id)));
    let pressed_approval_id = Signal::derive(move || pressed.get().map(str::to_string));
    let duration = move || {
        let is_shown = has_started.get();
        is_shown.then(|| view! { <LiveDuration item=timespan is_running=is_live /> })
    };
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[21.5rem] w-full max-w-[44rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <section
                    aria-label="Agent lanes"
                    class="bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
                >
                    <header class="flex items-baseline justify-between gap-3">
                        <h3 class="truncate text-sm font-medium">{title}</h3>
                        <span class="text-muted-foreground min-w-8 shrink-0 text-end text-xs">{duration}</span>
                    </header>
                    <AgentLanes run=state is_live=is_live on_approve=approve pressed_approval_id=pressed_approval_id />
                </section>
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=session.restart />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

/// Under this width the lanes stand side by side and time runs down: 560px
/// at the default root size.
const WIDE_REM: f64 = 35.0;

const LANE_PX: f64 = 44.0;

const DOWN_HEIGHT_PX: f64 = 300.0;

/// The demonstration takes about sixteen seconds with its approval: the
/// whole run fits, so no lane ever moves.
const DEMO_WINDOW_MS: f64 = 18_000.0;

/// Tasks that left the window a moment ago stay mounted while the lagging
/// track carries them out.
const KEEP_MS: f64 = 2500.0;

/// The now line is drawn one step ahead and travels there at a constant
/// speed, so one transition plays per step. `GROW` below lasts exactly as
/// long.
const GROW_STEP_MS: u64 = 1000;

const GROW: &str = "transition-transform duration-1000 ease-linear motion-reduce:transition-none";

const GLIDE: &str =
    "transition-transform duration-300 ease-(--ease-in-out-strong) motion-reduce:transition-none";

const LOOP_AFTER_MS: f64 = 3000.0;

const MARKER_CLASS: &str = "surface-raised focus-visible:ring-ring absolute z-20 flex size-5 cursor-pointer items-center justify-center rounded-md transition-[scale,background-color] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 focus-visible:ring-offset-1 active:scale-[0.97] [&_svg]:size-3";

const BAR_CLASS: &str = "focus-visible:ring-ring/40 absolute flex min-w-1 cursor-default items-center overflow-hidden rounded-md text-start outline-none focus-visible:z-10 focus-visible:ring-[3px]";

const TICKS_CLASS: &str =
    "text-muted-foreground ms-28 flex justify-between text-[11px] tabular-nums";

const SEND_ID: &str = "send";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Orientation {
    Across,
    Down,
}

fn orientation_of(is_wide: bool) -> Orientation {
    if is_wide {
        return Orientation::Across;
    }
    Orientation::Down
}

/// Without motion nothing travels, so nothing is drawn ahead of the present.
fn lead_of(is_live: bool, should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    if is_live {
        return GROW_STEP_MS as f64;
    }
    0.0
}

fn travel_of(is_live: bool) -> &'static str {
    if is_live {
        return GROW;
    }
    GLIDE
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    origin: f64,
    time: f64,
    window_ms: f64,
}

/// The frame of the lanes: the end of the run, or the present drawn ahead,
/// seen from the start of the run.
fn frame_of(started_at: Option<f64>, ended_at: Option<f64>, reach: f64, window_ms: f64) -> Frame {
    let time = ended_at.unwrap_or(reach);
    let origin = started_at.unwrap_or(time);
    Frame {
        origin,
        time,
        window_ms,
    }
}

/// Where a moment sits on the track, in percent of the window from the
/// start of the run.
fn along_of(frame: Frame, time: f64) -> f64 {
    let offset = time - frame.origin;
    let ratio = offset / frame.window_ms;
    ratio * 100.0
}

fn span_of(frame: Frame, from: f64, to: f64) -> f64 {
    let span = to - from;
    let ratio = span / frame.window_ms;
    ratio * 100.0
}

fn lived_of(frame: Frame) -> f64 {
    let lived = frame.time - frame.origin;
    lived.max(0.0)
}

/// How far the run has outgrown the window, in percent of it. While the
/// run fits, nothing drifts.
fn drift_of(frame: Frame) -> f64 {
    let lived = lived_of(frame);
    let overflow = (lived - frame.window_ms).max(0.0);
    let ratio = overflow / frame.window_ms;
    ratio * 100.0
}

/// Where the now line stands in the window, in percent. It stops at the
/// far edge once the lanes drift.
fn now_share_of(frame: Frame) -> f64 {
    let lived = lived_of(frame);
    let shown = lived.min(frame.window_ms);
    let ratio = shown / frame.window_ms;
    ratio * 100.0
}

/// A length in pixels as React writes a number in a style: `0` bare.
fn px_of(value: f64) -> String {
    let number = number_text(value);
    if value == 0.0 {
        return number;
    }
    format!("{number}px")
}

fn shift_of(orientation: Orientation, share: f64) -> String {
    let share = number_text(share);
    if orientation == Orientation::Down {
        return format!("transform:translateY({share}%)");
    }
    format!("transform:translateX({share}%)")
}

fn track_style_of(frame: Frame, orientation: Orientation) -> String {
    let drift = drift_of(frame);
    let back = 0.0 - drift;
    shift_of(orientation, back)
}

fn cover_style_of(frame: Frame, orientation: Orientation) -> String {
    let share = now_share_of(frame);
    shift_of(orientation, share)
}

fn place_of(orientation: Orientation, start: f64, size: f64) -> String {
    let start = number_text(start);
    let size = number_text(size);
    if orientation == Orientation::Down {
        return format!("top:{start}%;height:{size}%");
    }
    format!("left:{start}%;width:{size}%")
}

/// What is still open (a running task, a request that waits) is drawn to
/// the end of the window after the one being filled. The cover ahead of
/// the now line hides the part not lived yet, so its growing end is the
/// now line itself, and its own box changes once per window instead of
/// once per tick.
fn open_end_of(frame: Frame) -> f64 {
    let lived = lived_of(frame);
    let windows_lived = (lived / frame.window_ms).floor();
    let windows_drawn = windows_lived + 2.0;
    frame.origin + windows_drawn * frame.window_ms
}

fn end_of(task: &ToolCall, frame: Frame) -> f64 {
    let open_end = open_end_of(frame);
    task.ended_at.unwrap_or(open_end)
}

fn is_in_window(task: &ToolCall, frame: Frame) -> bool {
    let end = end_of(task, frame);
    let window_start = frame.time - frame.window_ms - KEEP_MS;
    end >= window_start
}

fn tint_of(task: &ToolCall) -> u32 {
    if task.status == CallStatus::Running {
        return 20;
    }
    13
}

fn start_edge_of(orientation: Orientation, color: &str) -> String {
    if orientation == Orientation::Down {
        return format!("inset 0 2px 0 {color}");
    }
    format!("inset 2px 0 0 {color}")
}

fn bar_look_of(task: &ToolCall, series: SeriesSlot, orientation: Orientation) -> String {
    let color = series_color_of(series);
    let tint = tint_of(task);
    let start_edge = start_edge_of(orientation, color);
    let background = format!("background-color:color-mix(in oklab, {color} {tint}%, transparent)");
    let shadow = format!(
        "box-shadow:{start_edge}, inset 0 0 0 var(--hairline) color-mix(in oklab, {color} 40%, transparent)"
    );
    format!("{background};{shadow}")
}

fn bar_place_of(task: &ToolCall, frame: Frame, orientation: Orientation) -> String {
    let start = task.started_at.unwrap_or(frame.time);
    let end = end_of(task, frame);
    let along = along_of(frame, start);
    let size = span_of(frame, start, end);
    place_of(orientation, along, size)
}

/// The place and the color of a task's bar, as one style.
fn bar_style_of(
    task: &ToolCall,
    series: SeriesSlot,
    frame: Frame,
    orientation: Orientation,
) -> String {
    let place = bar_place_of(task, frame, orientation);
    let look = bar_look_of(task, series, orientation);
    format!("{place};{look}")
}

fn lane_style_of(orientation: Orientation, index: usize, count: usize) -> String {
    if orientation == Orientation::Down {
        let share = 100.0 / count as f64;
        let left = index as f64 * share;
        let left = number_text(left);
        let share = number_text(share);
        return format!("left:{left}%;width:{share}%;top:0;bottom:0");
    }
    let top = index as f64 * LANE_PX;
    let top = px_of(top);
    let height = px_of(LANE_PX);
    format!("top:{top};height:{height};left:0;right:0")
}

const fn bar_inset_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Across => "inset-y-2",
        Orientation::Down => "inset-x-1.5",
    }
}

const fn now_line_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Across => "inset-y-0 left-0 w-px",
        Orientation::Down => "inset-x-0 top-0 h-px",
    }
}

const fn drift_line_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Across => "inset-y-0 right-0 w-px",
        Orientation::Down => "inset-x-0 bottom-0 h-px",
    }
}

/// The stripes of a request that waits, from its asking to its answer.
fn hatch_style_of(approval: &ApprovalRequest, frame: Frame, orientation: Orientation) -> String {
    let start = approval.requested_at.unwrap_or(frame.time);
    let open_end = open_end_of(frame);
    let end = approval.resolved_at.unwrap_or(open_end);
    let along = along_of(frame, start);
    let size = span_of(frame, start, end);
    let place = place_of(orientation, along, size);
    let stripes = hatch_of("var(--warning)", 60.0);
    format!(
        "{place};background-color:color-mix(in oklab, var(--warning) 16%, transparent);background-image:{stripes}"
    )
}

fn marker_place_of(orientation: Orientation, along: f64) -> String {
    let along = number_text(along);
    if orientation == Orientation::Down {
        return format!("top:{along}%;left:2px;transform:translateY(-50%)");
    }
    format!("left:{along}%;top:2px;transform:translateX(-50%)")
}

fn marker_style_of(approval: &ApprovalRequest, frame: Frame, orientation: Orientation) -> String {
    let requested_at = approval.requested_at.unwrap_or(frame.time);
    let along = along_of(frame, requested_at);
    marker_place_of(orientation, along)
}

fn is_pending(approval: &ApprovalRequest) -> bool {
    approval.status == ApprovalStatus::Pending
}

fn marker_tone_of(is_pending: bool) -> &'static str {
    if is_pending {
        return "text-warning-foreground";
    }
    "text-success-foreground"
}

fn marker_label_of(approval: &ApprovalRequest, agent_name: &str) -> String {
    if is_pending(approval) {
        return format!(
            "{agent_name} waits for your approval: {}. Open to approve",
            approval.title
        );
    }
    format!("Approved by you: {}", approval.title)
}

fn status_key_of(approval: &ApprovalRequest) -> String {
    format!("{:?}", approval.status)
}

/// A hand-off from a task in one lane to the task it started in another.
#[derive(Clone, Debug, PartialEq)]
struct Connector {
    key: String,
    from_lane: usize,
    from_along: f64,
    to_lane: usize,
    to_along: f64,
    series: SeriesSlot,
}

fn lane_of(agents: &[RunAgent], agent_id: Option<&String>) -> Option<usize> {
    let agent_id = agent_id?;
    agents.iter().position(|agent| &agent.id == agent_id)
}

fn connector_of(
    task: &ToolCall,
    tasks: &[ToolCall],
    agents: &[RunAgent],
    frame: Frame,
) -> Option<Connector> {
    let parent_id = task.parent_id.as_ref()?;
    let parent = tasks.iter().find(|candidate| &candidate.id == parent_id)?;
    let to_lane = lane_of(agents, task.agent_id.as_ref())?;
    let from_lane = lane_of(agents, parent.agent_id.as_ref())?;
    let is_handoff = from_lane != to_lane;
    if !is_handoff {
        return None;
    }
    let from_agent = &agents[from_lane];
    let parent_end = parent.ended_at.or(parent.started_at);
    let handed_at = parent_end.unwrap_or(frame.time);
    let taken_at = task.started_at.unwrap_or(frame.time);
    let connector = Connector {
        key: task.id.clone(),
        from_lane,
        from_along: along_of(frame, handed_at),
        to_lane,
        to_along: along_of(frame, taken_at),
        series: from_agent.series,
    };
    Some(connector)
}

fn connectors_of(tasks: &[ToolCall], agents: &[RunAgent], frame: Frame) -> Vec<Connector> {
    let found = tasks
        .iter()
        .filter_map(|task| connector_of(task, tasks, agents, frame));
    found.collect()
}

/// SVG units: 10 per percent of the window along time, 100 per lane across.
fn path_of(connector: &Connector, orientation: Orientation) -> String {
    let from_along = connector.from_along * 10.0;
    let to_along = connector.to_along * 10.0;
    let from_across = connector.from_lane as f64 * 100.0 + 50.0;
    let to_across = connector.to_lane as f64 * 100.0 + 50.0;
    let distance = to_along - from_along;
    let halfway = distance / 2.0;
    let bend = halfway.max(60.0);
    let from_bend = number_text(from_along + bend);
    let to_bend = number_text(to_along - bend);
    let from_along = number_text(from_along);
    let to_along = number_text(to_along);
    let from_across = number_text(from_across);
    let to_across = number_text(to_across);
    if orientation == Orientation::Down {
        return format!(
            "M {from_across} {from_along} C {from_across} {from_bend}, {to_across} {to_bend}, {to_across} {to_along}"
        );
    }
    format!(
        "M {from_along} {from_across} C {from_bend} {from_across}, {to_bend} {to_across}, {to_along} {to_across}"
    )
}

fn view_box_of(orientation: Orientation, lane_count: usize) -> String {
    let across = lane_count * 100;
    if orientation == Orientation::Down {
        return format!("0 0 {across} 1000");
    }
    format!("0 0 1000 {across}")
}

fn stroke_style_of(series: SeriesSlot) -> String {
    let color = series_color_of(series);
    format!("stroke:{color}")
}

/// A connector as drawn: its key, its curve and its stroke.
fn drawn_of(connector: &Connector, orientation: Orientation) -> (String, String, String) {
    let path = path_of(connector, orientation);
    let stroke = stroke_style_of(connector.series);
    (connector.key.clone(), path, stroke)
}

fn seconds_of(window_ms: f64, share: f64) -> f64 {
    let milliseconds = window_ms * share;
    (milliseconds / 1000.0).round()
}

/// While the run fits in the window the marks count from its start.
fn since_start_word_of(window_ms: f64, share: f64) -> String {
    let seconds = seconds_of(window_ms, share);
    format!("{seconds}s")
}

/// Once the lanes drift, the far edge is now and the marks count back
/// from it.
fn ago_word_of(window_ms: f64, share: f64) -> String {
    let seconds = seconds_of(window_ms, share);
    format!("{seconds}s ago")
}

fn start_word_of(window_ms: f64, is_drifting: bool) -> String {
    if is_drifting {
        return ago_word_of(window_ms, 1.0);
    }
    since_start_word_of(window_ms, 0.0)
}

fn viewport_style_of(orientation: Orientation, lane_count: usize) -> String {
    if orientation == Orientation::Down {
        let height = px_of(DOWN_HEIGHT_PX);
        return format!("height:{height}");
    }
    let height = lane_count as f64 * LANE_PX;
    let height = px_of(height);
    format!("height:{height}")
}

fn grid_style_of(lane_count: usize) -> String {
    format!("grid-template-columns:repeat({lane_count}, minmax(0, 1fr))")
}

fn track_key_of(started_at: Option<f64>, orientation: Orientation) -> String {
    let started = started_at.map(number_text);
    let started = started.unwrap_or_else(|| "idle".to_string());
    format!("{started}-{orientation:?}")
}

fn agent_named<'a>(agents: &'a [RunAgent], agent_id: &str) -> Option<&'a RunAgent> {
    agents.iter().find(|agent| agent.id == agent_id)
}

fn lane_tasks_of(tasks: &[ToolCall], frame: Frame, agent_id: &str) -> Vec<ToolCall> {
    let in_lane = tasks.iter().filter(|task| {
        let is_in_lane = task.agent_id.as_deref() == Some(agent_id);
        is_in_lane && is_in_window(task, frame)
    });
    in_lane.cloned().collect()
}

fn lane_approvals_of(approvals: &[ApprovalRequest], agent_id: &str) -> Vec<ApprovalRequest> {
    let in_lane = approvals
        .iter()
        .filter(|approval| approval.agent_id.as_deref() == Some(agent_id));
    in_lane.cloned().collect()
}

fn visible_tasks_of(tasks: &[ToolCall], frame: Frame) -> Vec<ToolCall> {
    let visible = tasks.iter().filter(|task| is_in_window(task, frame));
    visible.cloned().collect()
}

fn lanes() -> Vec<RunAgent> {
    vec![planner(), researcher(), coder(), writer(), reviewer()]
}

fn send_approval() -> ApprovalRequest {
    ApprovalRequest {
        id: SEND_ID.to_string(),
        title: "Send the credit request to accounts@brightmoor-supply.example".to_string(),
        risk: RiskLevel::Medium,
        status: ApprovalStatus::Pending,
        agent_id: Some("writer".to_string()),
        detail: Some("186 words, the comparison attached. It asks for $1,840.20 back.".to_string()),
        ..ApprovalRequest::default()
    }
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "brightmoor-lanes".to_string(),
        title: RUN_TITLE.to_string(),
        agents: lanes(),
        ..RunSnapshot::default()
    }
}

fn begin(id: &str, agent_id: &str, label: &str, parent_id: Option<&str>) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        tool: "task".to_string(),
        label: label.to_string(),
        status: CallStatus::Running,
        agent_id: Some(agent_id.to_string()),
        parent_id: parent_id.map(str::to_string),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn finish(id: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn agent_to(id: &str, status: AgentState) -> RunEvent {
    let patch = RunAgentPatch {
        status: Some(status),
        ..RunAgentPatch::default()
    };
    RunEvent::AgentUpdated {
        id: id.to_string(),
        patch,
    }
}

fn approved_batch_of(approval_id: &str) -> RunBatch {
    let resolved = RunEvent::ApprovalResolved {
        id: approval_id.to_string(),
        decision: ApprovalDecision::Approved,
        scope: None,
    };
    batch_of(vec![resolved, agent_to("writer", AgentState::Running)])
}

fn has_decided(run: &RunSnapshot) -> bool {
    let pending = pending_approvals_of(run);
    pending.is_empty()
}

fn script() -> Vec<RunStep> {
    let approve = SessionStep::new(DECIDE_AFTER_MS, approved_batch_of(SEND_ID))
        .by(StepBy::Person)
        .press(SEND_ID)
        .answered_when(has_decided);
    vec![
        batch(
            500.0,
            vec![
                RunEvent::RunStarted { title: None },
                agent_to("planner", AgentState::Running),
                begin("split", "planner", "Split the review into tasks", None),
            ],
        ),
        batch(1700.0, vec![finish("split")]),
        batch(
            250.0,
            vec![
                begin(
                    "collect",
                    "researcher",
                    "Collect 14 price lists",
                    Some("split"),
                ),
                agent_to("researcher", AgentState::Running),
            ],
        ),
        batch(
            350.0,
            vec![begin("track", "planner", "Track the agents", None)],
        ),
        batch(3200.0, vec![finish("collect")]),
        batch(
            250.0,
            vec![
                begin(
                    "compare",
                    "coder",
                    "Compare invoices with prices",
                    Some("collect"),
                ),
                agent_to("coder", AgentState::Running),
            ],
        ),
        batch(
            450.0,
            vec![begin(
                "terms",
                "researcher",
                "Read the contract terms",
                None,
            )],
        ),
        batch(
            1700.0,
            vec![finish("terms"), agent_to("researcher", AgentState::Done)],
        ),
        batch(
            1100.0,
            vec![finish("compare"), agent_to("coder", AgentState::Done)],
        ),
        batch(
            250.0,
            vec![
                begin(
                    "draft",
                    "writer",
                    "Draft the credit request",
                    Some("compare"),
                ),
                agent_to("writer", AgentState::Running),
            ],
        ),
        batch(1900.0, vec![finish("draft")]),
        batch(
            250.0,
            vec![
                begin("check", "reviewer", "Check the figures", Some("draft")),
                agent_to("reviewer", AgentState::Running),
            ],
        ),
        batch(
            250.0,
            vec![
                begin(SEND_ID, "writer", "Send the email", None),
                agent_to("writer", AgentState::Waiting),
                RunEvent::ApprovalRequested(send_approval()),
            ],
        ),
        approve,
        batch(
            900.0,
            vec![finish(SEND_ID), agent_to("writer", AgentState::Done)],
        ),
        batch(
            700.0,
            vec![finish("check"), agent_to("reviewer", AgentState::Done)],
        ),
        batch(
            500.0,
            vec![
                finish("track"),
                agent_to("planner", AgentState::Done),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
    ]
}

fn session_config() -> SessionConfig<RunSnapshot, RunBatch> {
    let first = initial_run();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_batch_at);
    SessionConfig::new(reduce_batch, first, resting, steps, LOOP_AFTER_MS)
}

fn is_live_run(run: &RunSnapshot) -> bool {
    let is_running = run.status == RunStatus::Running;
    let is_waiting = run.status == RunStatus::Waiting;
    is_running || is_waiting
}

fn announcement_of(run: &RunSnapshot) -> String {
    let pending = pending_approvals_of(run);
    if let Some(first) = pending.first() {
        return format!("Writer waits for your approval: {}", first.title);
    }
    if run.status == RunStatus::Done {
        return "All lanes are done".to_string();
    }
    let mut running = run
        .calls
        .iter()
        .filter(|call| call.status == CallStatus::Running);
    let Some(latest) = running.next_back() else {
        return String::new();
    };
    let agent_id = latest.agent_id.as_deref().unwrap_or_default();
    let agent = agent_named(&run.agents, agent_id);
    let name = agent.map(|agent| agent.name.as_str());
    let name = name.unwrap_or("An agent");
    format!("{name} started: {}", latest.label)
}

/// An agent of the run, followed by its id.
fn agent_signal(run: Signal<RunSnapshot>, agent_id: String) -> Signal<RunAgent> {
    Signal::derive(move || {
        let found = run.with(|current| agent_named(&current.agents, &agent_id).cloned());
        found.unwrap_or_default()
    })
}

/// A task of the run, followed by its id, keeping its last look once it
/// leaves.
fn task_signal(run: Signal<RunSnapshot>, first: ToolCall) -> Signal<ToolCall> {
    Signal::derive(move || {
        let found = run.with(|current| {
            current
                .calls
                .iter()
                .find(|call| call.id == first.id)
                .cloned()
        });
        found.unwrap_or_else(|| first.clone())
    })
}

/// A request of the run, followed by its id.
fn approval_signal(run: Signal<RunSnapshot>, first: ApprovalRequest) -> Signal<ApprovalRequest> {
    Signal::derive(move || {
        let found = run.with(|current| {
            current
                .approvals
                .iter()
                .find(|approval| approval.id == first.id)
                .cloned()
        });
        found.unwrap_or_else(|| first.clone())
    })
}

fn agent_ids_of(run: Signal<RunSnapshot>) -> Vec<(usize, String)> {
    run.with(|current| {
        let ids = current.agents.iter().map(|agent| agent.id.clone());
        ids.enumerate().collect()
    })
}

/// One lane per agent along a shared clock. While the run fits in the
/// window the lanes fill from its start and no task moves; once it
/// outgrows it, the far edge is now and time drifts back.
#[component]
fn AgentLanes(
    run: Signal<RunSnapshot>,
    is_live: Signal<bool>,
    on_approve: Callback<String>,
    pressed_approval_id: Signal<Option<String>>,
) -> impl IntoView {
    let shell = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(shell, WIDE_REM);
    let orientation = Memo::new(move |_| orientation_of(!is_narrow.get()));
    let should_reduce_motion = use_prefers_reduced_motion();
    let now = use_live_now(GROW_STEP_MS, is_live);
    let frame = Signal::derive(move || {
        let lead = lead_of(is_live.get(), should_reduce_motion.get());
        let reach = now.get() + lead;
        run.with(|current| frame_of(current.started_at, current.ended_at, reach, DEMO_WINDOW_MS))
    });
    let lane_count = Memo::new(move |_| run.with(|current| current.agents.len()));
    let is_down = Memo::new(move |_| orientation.get() == Orientation::Down);
    let is_across = Memo::new(move |_| orientation.get() == Orientation::Across);
    let is_drifting = Memo::new(move |_| drift_of(frame.get()) > 0.0);
    let track_key =
        Memo::new(move |_| run.with(|current| track_key_of(current.started_at, orientation.get())));
    let pulsing_ids = Memo::new(move |_| run.with(|current| pulsing_ids_of(&current.agents)));
    let labels = move |shown: Orientation| {
        view! {
            <For each=move || agent_ids_of(run) key=|(_, agent_id)| agent_id.clone() let:entry>
                <LaneLabel
                    agent=agent_signal(run, entry.1.clone())
                    orientation=shown
                    is_still=Signal::derive(move || !pulsing_ids.with(|ids| ids.contains(&entry.1)))
                />
            </For>
        }
    };
    let down_labels = move || {
        let is_shown = is_down.get();
        is_shown.then(|| {
            view! {
                <div aria-hidden="true" class="grid" style=move || grid_style_of(lane_count.get())>
                    {labels(Orientation::Down)}
                </div>
            }
        })
    };
    let across_labels = move || {
        let is_shown = is_across.get();
        is_shown.then(|| {
            view! {
                <div aria-hidden="true" class="flex w-28 shrink-0 flex-col pe-2">
                    {labels(Orientation::Across)}
                </div>
            }
        })
    };
    let track = move || {
        track_key.track();
        let shown = orientation.get_untracked();
        view! {
            <Track
                run=run
                frame=frame
                orientation=shown
                is_live=is_live
                is_drifting=is_drifting
                on_approve=on_approve
                pressed_approval_id=pressed_approval_id
            />
        }
    };
    let drift_line = move || {
        let is_shown = is_drifting.get();
        let line = drift_line_of(orientation.get());
        let class = cn(&["bg-foreground/45 absolute", line]);
        is_shown.then(|| view! { <span aria-hidden="true" class=class></span> })
    };
    let start_word = move || {
        let is_shown = is_down.get();
        let word = start_word_of(DEMO_WINDOW_MS, is_drifting.get());
        is_shown.then(|| {
            view! {
                <span
                    aria-hidden="true"
                    class="text-muted-foreground pointer-events-none absolute end-1.5 top-1 z-20 text-[10px] leading-3 tabular-nums"
                >
                    {word}
                </span>
            }
        })
    };
    let now_at_foot = move || {
        let shows_now_at_foot = is_down.get() && is_drifting.get();
        shows_now_at_foot.then(|| {
            view! {
                <span
                    aria-hidden="true"
                    class="text-foreground pointer-events-none absolute end-1.5 bottom-1 text-[10px] leading-3 font-medium"
                >
                    "Now"
                </span>
            }
        })
    };
    let ticks_from_start = move || {
        let shows_ticks = is_across.get() && !is_drifting.get();
        shows_ticks.then(|| {
            view! {
                <div aria-hidden="true" class=TICKS_CLASS>
                    <span>{since_start_word_of(DEMO_WINDOW_MS, 0.0)}</span>
                    <span>{since_start_word_of(DEMO_WINDOW_MS, 1.0 / 3.0)}</span>
                    <span>{since_start_word_of(DEMO_WINDOW_MS, 2.0 / 3.0)}</span>
                    <span>{since_start_word_of(DEMO_WINDOW_MS, 1.0)}</span>
                </div>
            }
        })
    };
    let ticks_back = move || {
        let shows_ticks = is_across.get() && is_drifting.get();
        shows_ticks.then(|| {
            view! {
                <div aria-hidden="true" class=TICKS_CLASS>
                    <span>{ago_word_of(DEMO_WINDOW_MS, 1.0)}</span>
                    <span>{ago_word_of(DEMO_WINDOW_MS, 2.0 / 3.0)}</span>
                    <span>{ago_word_of(DEMO_WINDOW_MS, 1.0 / 3.0)}</span>
                    <span class="text-foreground font-medium">"Now"</span>
                </div>
            }
        })
    };
    view! {
        <div node_ref=shell class="flex flex-col gap-1.5">
            {down_labels}
            <div class="flex">
                {across_labels}
                <div
                    class="bg-foreground/[0.025] dark:bg-foreground/[0.04] relative min-w-0 flex-1 overflow-hidden rounded-lg"
                    style=move || viewport_style_of(orientation.get(), lane_count.get())
                >
                    {track}
                    {drift_line}
                    {start_word}
                    {now_at_foot}
                </div>
            </div>
            {ticks_from_start}
            {ticks_back}
        </div>
    }
    .into_any()
}

/// The name, picture and status of the agent a lane belongs to.
#[component]
fn LaneLabel(
    agent: Signal<RunAgent>,
    orientation: Orientation,
    is_still: Signal<bool>,
) -> impl IntoView {
    let name = agent.with_untracked(|current| current.name.clone());
    let series = agent.with_untracked(|current| current.series);
    let status = Signal::derive(move || agent.with(|current| current.status));
    if orientation == Orientation::Down {
        return view! {
            <span class="flex min-w-0 flex-col items-center gap-1 px-0.5">
                <span class="relative">
                    <AgentTile name=name.clone() series=series size=AgentTileSize::Sm />
                    <AgentStatusDot
                        status=status
                        size=AgentStatusSize::Sm
                        is_still=is_still
                        class="ring-card absolute -end-0.5 -bottom-0.5 rounded-full ring-2"
                    />
                </span>
                <span class="text-muted-foreground w-full truncate text-center text-[10px] leading-3">{name}</span>
            </span>
        }
        .into_any();
    }
    let height = px_of(LANE_PX);
    view! {
        <span class="flex min-w-0 items-center gap-2" style=format!("height:{height}")>
            <AgentTile name=name.clone() series=series size=AgentTileSize::Sm />
            <span class="min-w-0 flex-1 truncate text-xs">{name}</span>
            <AgentStatusDot status=status size=AgentStatusSize::Sm is_still=is_still />
        </span>
    }
    .into_any()
}

/// What moves with time: the lanes, their hand-offs and the cover ahead
/// of now. It is drawn again when the run starts over or the lanes turn,
/// so neither glides.
#[component]
fn Track(
    run: Signal<RunSnapshot>,
    frame: Signal<Frame>,
    orientation: Orientation,
    is_live: Signal<bool>,
    is_drifting: Memo<bool>,
    on_approve: Callback<String>,
    pressed_approval_id: Signal<Option<String>>,
) -> impl IntoView {
    let class = move || cn(&["absolute inset-0", travel_of(is_live.get())]);
    let style = move || track_style_of(frame.get(), orientation);
    let cover = move || {
        let shows_cover = !is_drifting.get();
        shows_cover
            .then(|| view! { <NowCover frame=frame orientation=orientation is_live=is_live /> })
    };
    view! {
        <div class=class style=style>
            <Connectors run=run frame=frame orientation=orientation />
            <ul aria-label="Lanes" class="absolute inset-0">
                <For each=move || agent_ids_of(run) key=|(_, agent_id)| agent_id.clone() let:entry>
                    <Lane
                        run=run
                        agent_id=entry.1
                        index=entry.0
                        frame=frame
                        orientation=orientation
                        is_live=is_live
                        on_approve=on_approve
                        pressed_approval_id=pressed_approval_id
                    />
                </For>
            </ul>
            {cover}
        </div>
    }
    .into_any()
}

/// The hand-offs between lanes, as curves from the end of one task to the
/// start of the one it handed to.
#[component]
fn Connectors(
    run: Signal<RunSnapshot>,
    frame: Signal<Frame>,
    orientation: Orientation,
) -> impl IntoView {
    let view_box = move || run.with(|current| view_box_of(orientation, current.agents.len()));
    let drawn = move || {
        let current_frame = frame.get();
        run.with(|current| {
            let visible = visible_tasks_of(&current.calls, current_frame);
            let connectors = connectors_of(&visible, &current.agents, current_frame);
            let drawn = connectors
                .iter()
                .map(|connector| drawn_of(connector, orientation));
            drawn.collect::<Vec<_>>()
        })
    };
    view! {
        <svg
            aria-hidden="true"
            viewBox=view_box
            preserveAspectRatio="none"
            class="pointer-events-none absolute inset-0 size-full overflow-visible"
        >
            <For each=drawn key=|(key, path, _)| (key.clone(), path.clone()) let:connector>
                <path
                    d=connector.1
                    fill="none"
                    stroke-width="1.25"
                    stroke-opacity="0.55"
                    vector-effect="non-scaling-stroke"
                    style=connector.2
                ></path>
            </For>
        </svg>
    }
}

/// One agent's lane: its tasks, the stripes of a request that waits, and
/// the marker of each request.
#[component]
fn Lane(
    run: Signal<RunSnapshot>,
    agent_id: String,
    index: usize,
    frame: Signal<Frame>,
    orientation: Orientation,
    is_live: Signal<bool>,
    on_approve: Callback<String>,
    pressed_approval_id: Signal<Option<String>>,
) -> impl IntoView {
    let agent = agent_signal(run, agent_id.clone());
    let name = agent.with_untracked(|current| current.name.clone());
    let series = agent.with_untracked(|current| current.series);
    let style = move || run.with(|current| lane_style_of(orientation, index, current.agents.len()));
    let status_word = move || agent.with(|current| status_word_of(current.status));
    let tasks_label = format!("Tasks of {name}");
    let tasks_of_id = agent_id.clone();
    let tasks =
        move || run.with(|current| lane_tasks_of(&current.calls, frame.get(), &tasks_of_id));
    let hatches_of_id = agent_id.clone();
    let hatches = move || run.with(|current| lane_approvals_of(&current.approvals, &hatches_of_id));
    let markers = move || run.with(|current| lane_approvals_of(&current.approvals, &agent_id));
    let marker_name = StoredValue::new(name.clone());
    let bar_name = StoredValue::new(name.clone());
    view! {
        <li class="absolute" style=style>
            <span class="sr-only">{name}", "{status_word}</span>
            <ul aria-label=tasks_label>
                <For each=tasks key=|task| task.id.clone() let:task>
                    <li>
                        <TaskBar
                            task=task_signal(run, task)
                            agent_name=bar_name.get_value()
                            series=series
                            frame=frame
                            orientation=orientation
                            is_live=is_live
                        />
                    </li>
                </For>
            </ul>
            <For each=hatches key=|approval| approval.id.clone() let:approval>
                <WaitingHatch approval=approval_signal(run, approval) frame=frame orientation=orientation />
            </For>
            <For each=markers key=|approval| approval.id.clone() let:approval>
                <ApprovalMarker
                    is_pressed=pressed_signal(pressed_approval_id, approval.id.clone())
                    approval=approval_signal(run, approval)
                    agent_name=marker_name.get_value()
                    series=series
                    frame=frame
                    orientation=orientation
                    on_approve=on_approve
                />
            </For>
        </li>
    }
    .into_any()
}

fn pressed_signal(
    pressed_approval_id: Signal<Option<String>>,
    approval_id: String,
) -> Signal<bool> {
    Signal::derive(move || {
        pressed_approval_id.with(|pressed| pressed.as_deref() == Some(approval_id.as_str()))
    })
}

/// A task as a bar from its start to its end, or to now while it runs; its
/// tooltip names it and counts its time.
#[component]
fn TaskBar(
    task: Signal<ToolCall>,
    agent_name: String,
    series: SeriesSlot,
    frame: Signal<Frame>,
    orientation: Orientation,
    is_live: Signal<bool>,
) -> impl IntoView {
    let label = move || task.with(|current| format!("{}, {agent_name}", current.label));
    let style =
        move || task.with(|current| bar_style_of(current, series, frame.get(), orientation));
    let class = cn(&[BAR_CLASS, bar_inset_of(orientation)]);
    let task_label = move || task.with(|current| current.label.clone());
    let is_running =
        Signal::derive(move || task.with(|current| current.status == CallStatus::Running));
    let is_ticking = Signal::derive(move || is_running.get() && is_live.get());
    let timespan = Signal::derive(move || task.with(ToolCall::timespan));
    let is_across = orientation == Orientation::Across;
    let inline_label = is_across.then(|| {
        view! { <span class="text-foreground/80 truncate px-2 text-[11px] leading-none font-medium">{task_label}</span> }
    });
    let still_running = move || is_running.get().then_some(", still running");
    view! {
        <Tooltip>
            <TooltipTrigger class=class attr:aria-label=label attr:style=style>
                {inline_label}
            </TooltipTrigger>
            <TooltipContent align=Align::Start>
                <span class="block">{task_label}</span>
                <span class="text-muted-foreground block font-normal tabular-nums">
                    <LiveDuration item=timespan is_running=is_ticking />
                    {still_running}
                </span>
            </TooltipContent>
        </Tooltip>
    }
}

/// The stripes behind a lane while its request waits.
#[component]
fn WaitingHatch(
    approval: Signal<ApprovalRequest>,
    frame: Signal<Frame>,
    orientation: Orientation,
) -> impl IntoView {
    let class = cn(&[
        "pointer-events-none absolute rounded-md",
        bar_inset_of(orientation),
    ]);
    let style = move || approval.with(|current| hatch_style_of(current, frame.get(), orientation));
    view! { <span aria-hidden="true" class=class style=style></span> }
}

fn marker_icon_of(is_pending: bool) -> AnyView {
    if is_pending {
        return view! { <HandIcon /> }.into_any();
    }
    view! { <CheckIcon /> }.into_any()
}

/// The marker of a request on its lane: a hand while it waits, a check
/// once approved. It opens the request to approve it.
#[component]
fn ApprovalMarker(
    approval: Signal<ApprovalRequest>,
    agent_name: String,
    series: SeriesSlot,
    frame: Signal<Frame>,
    orientation: Orientation,
    is_pressed: Signal<bool>,
    on_approve: Callback<String>,
) -> impl IntoView {
    let label_name = agent_name.clone();
    let label = move || approval.with(|current| marker_label_of(current, &label_name));
    let class = Signal::derive(move || {
        let pending = approval.with(is_pending);
        let tone = marker_tone_of(pending);
        let quiet = pressed_quiet_of(is_pressed.get());
        cn(&[MARKER_CLASS, tone, quiet])
    });
    let style = move || approval.with(|current| marker_style_of(current, frame.get(), orientation));
    let swap_key = Signal::derive(move || approval.with(status_key_of));
    let icon = move || {
        let pending = approval.with(is_pending);
        marker_icon_of(pending)
    };
    let cards = use_swap(approval, status_key_of);
    let motion = Signal::derive(fade_presence);
    let name = StoredValue::new(agent_name);
    view! {
        <Popover>
            <PopoverTrigger class=class attr:aria-label=label attr:style=style>
                <Swap swap_key=swap_key>{icon}</Swap>
            </PopoverTrigger>
            <PopoverContent side=Side::Top class="w-64 p-3">
                <div class="relative">
                    <For each=move || cards.rows() key=|row| row.key.clone() let:row>
                        <ApprovalCard
                            approval=row.item
                            presence=row.presence
                            motion=motion
                            agent_name=name.get_value()
                            series=series
                            on_approve=on_approve
                        />
                    </For>
                </div>
            </PopoverContent>
        </Popover>
    }
}

/// What the request asks, and its approve button or the word that it was
/// approved.
fn decision_of(is_pending: bool, approval_id: String, on_approve: Callback<String>) -> AnyView {
    if is_pending {
        let approve =
            Callback::new(move |_: leptos::ev::MouseEvent| on_approve.run(approval_id.clone()));
        return view! {
            <Button r#type="button" size=ButtonSize::Sm on_click=approve class="self-start">
                <CheckIcon />
                "Approve"
            </Button>
        }
        .into_any();
    }
    view! {
        <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
            <CheckIcon class=Signal::derive(|| "text-success-foreground size-3.5".to_string()) />
            "Approved by you"
        </p>
    }
    .into_any()
}

/// The request at one status, fading in over the last one.
#[component]
fn ApprovalCard(
    approval: ApprovalRequest,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    agent_name: String,
    series: SeriesSlot,
    on_approve: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let pending = is_pending(&approval);
    let detail = approval.detail.clone();
    let detail = detail
        .map(|detail| view! { <p class="text-muted-foreground text-xs leading-5">{detail}</p> });
    let decision = decision_of(pending, approval.id.clone(), on_approve);
    view! {
        <div class="flex flex-col gap-2.5" style=move || presence.style() node_ref=presence.node()>
            <PopoverTitle class="flex items-center gap-2 text-[13px] leading-5">
                <AgentTile name=agent_name.clone() series=series size=AgentTileSize::Sm />
                {agent_name}
                " asks you first"
            </PopoverTitle>
            <PopoverDescription class="text-foreground text-[13px] leading-5">{approval.title}</PopoverDescription>
            {detail}
            {decision}
        </div>
    }
}

/// What lies ahead of now, drawn as the surface of the lanes: it hides the
/// part of an open task that has not been lived yet and its edge is the
/// now line. Moving this one cover fills every lane, so no bar is resized
/// while it grows.
#[component]
fn NowCover(
    frame: Signal<Frame>,
    orientation: Orientation,
    is_live: Signal<bool>,
) -> impl IntoView {
    let class = move || cn(&["bg-card absolute inset-0 z-10", travel_of(is_live.get())]);
    let style = move || cover_style_of(frame.get(), orientation);
    let line = cn(&["bg-foreground/45 absolute", now_line_of(orientation)]);
    let now_word = move || {
        let is_shown = is_live.get();
        is_shown.then(|| {
            view! { <span class="text-foreground absolute top-1 left-1.5 text-[10px] leading-3 font-medium">"Now"</span> }
        })
    };
    view! {
        <span aria-hidden="true" class=class style=style>
            <span class="bg-foreground/[0.025] dark:bg-foreground/[0.04] absolute inset-0"></span>
            <span class=line></span>
            {now_word}
        </span>
    }
}
