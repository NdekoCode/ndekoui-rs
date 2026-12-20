use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, HandIcon};
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::use_is_narrow::use_is_narrow;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus,
    RiskLevel, RunAgent, RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus, SeriesSlot,
    ToolCall, ToolCallPatch, pending_approvals_of, series_color_of,
};
use crate::components::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::hatch::hatch_of;
use crate::components::motion_presets::fade_presence;
use crate::components::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, batch_of, reduce_batch, resting_of,
};
use crate::components::button::{Button, ButtonSize};
use crate::components::chat_motion::Swap;
use crate::components::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::live_region::LiveRegion;
use crate::components::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger, Side,
};
use crate::components::replay_button::ReplayButton;
use crate::components::tooltip::{Align, Tooltip, TooltipContent, TooltipTrigger};

use self::parts::agent_status::{AgentStatusDot, AgentStatusSize, pulsing_ids_of, status_word_of};
use self::parts::agent_tile::{AgentTile, AgentTileSize};
use self::parts::crew::{RUN_TITLE, coder, planner, researcher, reviewer, writer};
use self::parts::demo::DECIDE_AFTER_MS;

/// A crew drawn as lanes along one clock: each task a bar in its agent's
/// lane, each hand-off a curve between lanes, and a request to approve on
/// the lane that waits for it.
#[component]
pub fn Agent02() -> Element {
    let session = use_session(session_config());
    let run = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let is_ended = run.ended_at.is_some();
    let has_started = run.started_at.is_some();
    let can_replay = is_ended && !is_autoplaying;
    let is_live = is_live_run(&run);
    let announcement = announcement_of(&run);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let pressed_approval_id = pressed.map(str::to_string);
    let timespan = run.timespan();
    let title = run.title.clone();
    let kept = use_kept_height();
    let approve =
        EventHandler::new(move |approval_id: String| session.act(approved_batch_of(&approval_id)));
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[21.5rem] w-full max-w-[44rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                section {
                    "aria-label": "Agent lanes",
                    class: "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    header { class: "flex items-baseline justify-between gap-3",
                        h3 { class: "truncate text-sm font-medium", "{title}" }
                        span { class: "text-muted-foreground min-w-8 shrink-0 text-end text-xs",
                            if has_started {
                                LiveDuration { item: timespan, is_running: is_live }
                            }
                        }
                    }
                    AgentLanes {
                        run,
                        is_live,
                        on_approve: approve,
                        pressed_approval_id,
                    }
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |_| session.restart(),
                }
            }
            LiveRegion { message: spoken }
        }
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

/// One lane per agent along a shared clock. While the run fits in the
/// window the lanes fill from its start and no task moves; once it
/// outgrows it, the far edge is now and time drifts back.
#[component]
fn AgentLanes(
    run: RunSnapshot,
    is_live: bool,
    on_approve: EventHandler<String>,
    pressed_approval_id: Option<String>,
) -> Element {
    let shell = use_is_narrow(WIDE_REM);
    let orientation = orientation_of(!shell.is_narrow());
    let should_reduce_motion = use_prefers_reduced_motion();
    let now = use_live_now(GROW_STEP_MS, is_live);
    let lead = lead_of(is_live, should_reduce_motion());
    let reach = now() + lead;
    let frame = frame_of(run.started_at, run.ended_at, reach, DEMO_WINDOW_MS);
    let agents = run.agents.clone();
    let lane_count = agents.len();
    let visible_tasks = visible_tasks_of(&run.calls, frame);
    let pulsing_ids = pulsing_ids_of(&agents);
    let is_across = orientation == Orientation::Across;
    let is_down = orientation == Orientation::Down;
    let is_drifting = drift_of(frame) > 0.0;
    let shows_cover = !is_drifting;
    let shows_now_at_foot = is_down && is_drifting;
    let shows_ticks_from_start = is_across && shows_cover;
    let shows_ticks_back = is_across && is_drifting;
    let track_key = track_key_of(run.started_at, orientation);
    let viewport_style = viewport_style_of(orientation, lane_count);
    let track_class = cn(&["absolute inset-0", travel_of(is_live)]);
    let track_style = track_style_of(frame, orientation);
    let drift_class = cn(&["bg-foreground/45 absolute", drift_line_of(orientation)]);
    let start_word = start_word_of(DEMO_WINDOW_MS, is_drifting);
    let start_mark = since_start_word_of(DEMO_WINDOW_MS, 0.0);
    let third_mark = since_start_word_of(DEMO_WINDOW_MS, 1.0 / 3.0);
    let two_thirds_mark = since_start_word_of(DEMO_WINDOW_MS, 2.0 / 3.0);
    let end_mark = since_start_word_of(DEMO_WINDOW_MS, 1.0);
    let window_ago = ago_word_of(DEMO_WINDOW_MS, 1.0);
    let two_thirds_ago = ago_word_of(DEMO_WINDOW_MS, 2.0 / 3.0);
    let third_ago = ago_word_of(DEMO_WINDOW_MS, 1.0 / 3.0);
    rsx! {
        div {
            "data-ndekoui-narrow": shell.mark(),
            onmounted: move |event| shell.on_mounted(event),
            class: "flex flex-col gap-1.5",
            if is_down {
                div {
                    "aria-hidden": "true",
                    class: "grid",
                    style: grid_style_of(lane_count),
                    for agent in agents.iter() {
                        LaneLabel {
                            key: "{agent.id}",
                            agent: agent.clone(),
                            orientation,
                            is_still: !pulsing_ids.contains(&agent.id),
                        }
                    }
                }
            }
            div { class: "flex",
                if is_across {
                    div {
                        "aria-hidden": "true",
                        class: "flex w-28 shrink-0 flex-col pe-2",
                        for agent in agents.iter() {
                            LaneLabel {
                                key: "{agent.id}",
                                agent: agent.clone(),
                                orientation,
                                is_still: !pulsing_ids.contains(&agent.id),
                            }
                        }
                    }
                }
                div {
                    class: "bg-foreground/[0.025] dark:bg-foreground/[0.04] relative min-w-0 flex-1 overflow-hidden rounded-lg",
                    style: viewport_style,
                    for shown_key in [track_key] {
                        div {
                            key: "{shown_key}",
                            class: track_class.clone(),
                            style: track_style.clone(),
                            Connectors {
                                tasks: visible_tasks.clone(),
                                agents: agents.clone(),
                                frame,
                                orientation,
                            }
                            ul {
                                "aria-label": "Lanes",
                                class: "absolute inset-0",
                                for (index, agent) in agents.iter().enumerate() {
                                    Lane {
                                        key: "{agent.id}",
                                        agent: agent.clone(),
                                        index,
                                        lane_count,
                                        tasks: lane_tasks_of(&visible_tasks, frame, &agent.id),
                                        approvals: lane_approvals_of(&run.approvals, &agent.id),
                                        frame,
                                        orientation,
                                        is_live,
                                        on_approve,
                                        pressed_approval_id: pressed_approval_id.clone(),
                                    }
                                }
                            }
                            if shows_cover {
                                NowCover { frame, orientation, is_live }
                            }
                        }
                    }
                    if is_drifting {
                        span { "aria-hidden": "true", class: drift_class }
                    }
                    if is_down {
                        span {
                            "aria-hidden": "true",
                            class: "text-muted-foreground pointer-events-none absolute end-1.5 top-1 z-20 text-[10px] leading-3 tabular-nums",
                            "{start_word}"
                        }
                    }
                    if shows_now_at_foot {
                        span {
                            "aria-hidden": "true",
                            class: "text-foreground pointer-events-none absolute end-1.5 bottom-1 text-[10px] leading-3 font-medium",
                            "Now"
                        }
                    }
                }
            }
            if shows_ticks_from_start {
                div { "aria-hidden": "true", class: TICKS_CLASS,
                    span { "{start_mark}" }
                    span { "{third_mark}" }
                    span { "{two_thirds_mark}" }
                    span { "{end_mark}" }
                }
            }
            if shows_ticks_back {
                div { "aria-hidden": "true", class: TICKS_CLASS,
                    span { "{window_ago}" }
                    span { "{two_thirds_ago}" }
                    span { "{third_ago}" }
                    span { class: "text-foreground font-medium", "Now" }
                }
            }
        }
    }
}

/// The name, picture and status of the agent a lane belongs to.
#[component]
fn LaneLabel(agent: RunAgent, orientation: Orientation, is_still: bool) -> Element {
    let name = agent.name.clone();
    if orientation == Orientation::Down {
        return rsx! {
            span { class: "flex min-w-0 flex-col items-center gap-1 px-0.5",
                span { class: "relative",
                    AgentTile {
                        name: name.clone(),
                        series: agent.series,
                        size: AgentTileSize::Sm,
                    }
                    AgentStatusDot {
                        status: agent.status,
                        size: AgentStatusSize::Sm,
                        is_still,
                        class: "ring-card absolute -end-0.5 -bottom-0.5 rounded-full ring-2",
                    }
                }
                span { class: "text-muted-foreground w-full truncate text-center text-[10px] leading-3",
                    "{name}"
                }
            }
        };
    }
    let height = px_of(LANE_PX);
    rsx! {
        span {
            class: "flex min-w-0 items-center gap-2",
            style: "height:{height}",
            AgentTile {
                name: name.clone(),
                series: agent.series,
                size: AgentTileSize::Sm,
            }
            span { class: "min-w-0 flex-1 truncate text-xs", "{name}" }
            AgentStatusDot {
                status: agent.status,
                size: AgentStatusSize::Sm,
                is_still,
            }
        }
    }
}

/// The hand-offs between lanes, as curves from the end of one task to the
/// start of the one it handed to.
#[component]
fn Connectors(
    tasks: Vec<ToolCall>,
    agents: Vec<RunAgent>,
    frame: Frame,
    orientation: Orientation,
) -> Element {
    let connectors = connectors_of(&tasks, &agents, frame);
    let drawn = connectors
        .iter()
        .map(|connector| drawn_of(connector, orientation));
    let drawn: Vec<(String, String, String)> = drawn.collect();
    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": view_box_of(orientation, agents.len()),
            "preserveAspectRatio": "none",
            class: "pointer-events-none absolute inset-0 size-full overflow-visible",
            for (key, path, stroke) in drawn {
                path {
                    key: "{key}",
                    "d": path,
                    "fill": "none",
                    "stroke-width": "1.25",
                    "stroke-opacity": "0.55",
                    "vector-effect": "non-scaling-stroke",
                    style: stroke,
                }
            }
        }
    }
}

/// One agent's lane: its tasks, the stripes of a request that waits, and
/// the marker of each request.
#[component]
fn Lane(
    agent: RunAgent,
    index: usize,
    lane_count: usize,
    tasks: Vec<ToolCall>,
    approvals: Vec<ApprovalRequest>,
    frame: Frame,
    orientation: Orientation,
    is_live: bool,
    on_approve: EventHandler<String>,
    pressed_approval_id: Option<String>,
) -> Element {
    let style = lane_style_of(orientation, index, lane_count);
    let status_word = status_word_of(agent.status);
    let tasks_label = format!("Tasks of {}", agent.name);
    rsx! {
        li { class: "absolute", style,
            span { class: "sr-only",
                "{agent.name}"
                ", "
                "{status_word}"
            }
            ul { "aria-label": tasks_label,
                for task in tasks.iter() {
                    li { key: "{task.id}",
                        TaskBar {
                            task: task.clone(),
                            agent_name: agent.name.clone(),
                            series: agent.series,
                            frame,
                            orientation,
                            is_live,
                        }
                    }
                }
            }
            for approval in approvals.iter() {
                WaitingHatch {
                    key: "{approval.id}-hatch",
                    approval: approval.clone(),
                    frame,
                    orientation,
                }
            }
            for approval in approvals.iter() {
                ApprovalMarker {
                    key: "{approval.id}",
                    is_pressed: pressed_approval_id.as_deref() == Some(approval.id.as_str()),
                    approval: approval.clone(),
                    agent_name: agent.name.clone(),
                    series: agent.series,
                    frame,
                    orientation,
                    on_approve,
                }
            }
        }
    }
}

/// A task as a bar from its start to its end, or to now while it runs; its
/// tooltip names it and counts its time.
#[component]
fn TaskBar(
    task: ToolCall,
    agent_name: String,
    series: SeriesSlot,
    frame: Frame,
    orientation: Orientation,
    is_live: bool,
) -> Element {
    let label = format!("{}, {agent_name}", task.label);
    let style = bar_style_of(&task, series, frame, orientation);
    let class = cn(&[BAR_CLASS, bar_inset_of(orientation)]);
    let is_running = task.status == CallStatus::Running;
    let is_ticking = is_running && is_live;
    let is_across = orientation == Orientation::Across;
    let task_label = task.label.clone();
    rsx! {
        Tooltip {
            TooltipTrigger { class, aria_label: label, style,
                if is_across {
                    span { class: "text-foreground/80 truncate px-2 text-[11px] leading-none font-medium",
                        "{task_label}"
                    }
                }
            }
            TooltipContent { align: Align::Start,
                span { class: "block", "{task.label}" }
                span { class: "text-muted-foreground block font-normal tabular-nums",
                    LiveDuration { item: task.timespan(), is_running: is_ticking }
                    if is_running {
                        ", still running"
                    }
                }
            }
        }
    }
}

/// The stripes behind a lane while its request waits.
#[component]
fn WaitingHatch(approval: ApprovalRequest, frame: Frame, orientation: Orientation) -> Element {
    let class = cn(&[
        "pointer-events-none absolute rounded-md",
        bar_inset_of(orientation),
    ]);
    let style = hatch_style_of(&approval, frame, orientation);
    rsx! {
        span { "aria-hidden": "true", class, style }
    }
}

/// The marker of a request on its lane: a hand while it waits, a check
/// once approved. It opens the request to approve it.
#[component]
fn ApprovalMarker(
    approval: ApprovalRequest,
    agent_name: String,
    series: SeriesSlot,
    frame: Frame,
    orientation: Orientation,
    is_pressed: bool,
    on_approve: EventHandler<String>,
) -> Element {
    let pending = is_pending(&approval);
    let label = marker_label_of(&approval, &agent_name);
    let tone = marker_tone_of(pending);
    let quiet = pressed_quiet_of(is_pressed);
    let class = cn(&[MARKER_CLASS, tone, quiet]);
    let style = marker_style_of(&approval, frame, orientation);
    let swap_key = status_key_of(&approval);
    let cards = use_swap(&approval, status_key_of);
    let rows = cards.rows();
    rsx! {
        Popover {
            PopoverTrigger { class, aria_label: label, style,
                Swap { swap_key,
                    if pending {
                        HandIcon {}
                    }
                    if !pending {
                        CheckIcon {}
                    }
                }
            }
            PopoverContent { side: Side::Top, class: "w-64 p-3",
                div { class: "relative",
                    for row in rows {
                        ApprovalCard {
                            key: "{row.key}",
                            approval: row.item,
                            presence: row.presence,
                            motion: fade_presence(),
                            agent_name: agent_name.clone(),
                            series,
                            on_approve,
                        }
                    }
                }
            }
        }
    }
}

/// The request at one status, fading in over the last one.
#[component]
fn ApprovalCard(
    approval: ApprovalRequest,
    presence: PresenceRow,
    motion: PresenceMotion,
    agent_name: String,
    series: SeriesSlot,
    on_approve: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let pending = is_pending(&approval);
    let approval_id = approval.id.clone();
    rsx! {
        div {
            class: "flex flex-col gap-2.5",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            PopoverTitle { class: "flex items-center gap-2 text-[13px] leading-5",
                AgentTile {
                    name: agent_name.clone(),
                    series,
                    size: AgentTileSize::Sm,
                }
                "{agent_name}"
                " asks you first"
            }
            PopoverDescription { class: "text-foreground text-[13px] leading-5", "{approval.title}" }
            if let Some(detail) = approval.detail.clone() {
                p { class: "text-muted-foreground text-xs leading-5", "{detail}" }
            }
            if pending {
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_approve.call(approval_id.clone()),
                    class: "self-start",
                    CheckIcon {}
                    "Approve"
                }
            }
            if !pending {
                p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    CheckIcon { class: "text-success-foreground size-3.5" }
                    "Approved by you"
                }
            }
        }
    }
}

/// What lies ahead of now, drawn as the surface of the lanes: it hides the
/// part of an open task that has not been lived yet and its edge is the
/// now line. Moving this one cover fills every lane, so no bar is resized
/// while it grows.
#[component]
fn NowCover(frame: Frame, orientation: Orientation, is_live: bool) -> Element {
    let class = cn(&["bg-card absolute inset-0 z-10", travel_of(is_live)]);
    let style = cover_style_of(frame, orientation);
    let line = cn(&["bg-foreground/45 absolute", now_line_of(orientation)]);
    rsx! {
        span { "aria-hidden": "true", class, style,
            span { class: "bg-foreground/[0.025] dark:bg-foreground/[0.04] absolute inset-0" }
            span { class: line }
            if is_live {
                span { class: "text-foreground absolute top-1 left-1.5 text-[10px] leading-3 font-medium",
                    "Now"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
