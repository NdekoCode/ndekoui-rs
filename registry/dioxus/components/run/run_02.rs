use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SearchIcon, XIcon, ZoomOutIcon};
use ndekoui_dioxus::json::{JsonObject, JsonValue};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    AgentStatus, CallStatus, RunAgent, RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus,
    SeriesSlot, Timespan, ToolCall, ToolCallPatch, series_color_of,
};
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::lib::recipes::ControlSize;
use crate::components::lib::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, reduce_batch, resting_of,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::input::Input;
use crate::components::ui::json_view::JsonView;
use crate::components::ui::live_duration::{ClockGate, LiveDuration, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::toggle::{Toggle, ToggleSize, ToggleVariant};

use super::parts::scenario::{
    PAGE_ERROR, RUN_TITLE, email_input, email_output, members_of, page_input, page_output, planner,
    researcher, script_input, script_output, search_input, search_output, sheet_input,
    sheet_output, writer,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TraceKind {
    Agent,
    Call,
}

/// One bar of the waterfall: an agent or one of its calls. An agent's
/// status is read as a call's, `idle` being `queued`.
#[derive(Clone, Debug, PartialEq)]
struct TraceRow {
    id: String,
    kind: TraceKind,
    depth: usize,
    name: String,
    label: String,
    status: CallStatus,
    series: SeriesSlot,
    agent_name: String,
    started_at: f64,
    ended_at: Option<f64>,
    model: Option<String>,
    input: Option<JsonValue>,
    output: Option<JsonValue>,
    error: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct TraceNode {
    row: TraceRow,
    children: Vec<TraceNode>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TimeWindow {
    from: f64,
    to: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Filter {
    All,
    Errors,
    Slow,
}

impl Filter {
    const fn value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Errors => "errors",
            Self::Slow => "slow",
        }
    }

    /// `FILTER_WORD`: what the announcement calls the rows a filter keeps.
    const fn word(self) -> &'static str {
        match self {
            Self::All => "every call",
            Self::Errors => "errors",
            Self::Slow => "slow calls",
        }
    }
}

fn filter_of(value: &str) -> Filter {
    match value {
        "errors" => Filter::Errors,
        "slow" => Filter::Slow,
        _ => Filter::All,
    }
}

/// `FILTERS`.
fn filter_segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("errors", "Errors"),
        Segment::new("slow", "Slow"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Brush {
    start_x: f64,
    current_x: f64,
}

/// Where a bar starts and ends, in percent of the time window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BarSpan {
    start: f64,
    end: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LabelSide {
    After,
    Before,
    Inside,
}

impl LabelSide {
    /// `LABEL_LANE`.
    const fn lane(self) -> &'static str {
        match self {
            Self::After => "absolute inset-0 flex items-center justify-start ps-1.5",
            Self::Before => "absolute inset-0 flex items-center justify-end pe-1.5",
            Self::Inside => "absolute inset-0 flex items-center justify-end pe-1.5",
        }
    }

    /// The side as React keys the label with it.
    const fn name(self) -> &'static str {
        match self {
            Self::After => "after",
            Self::Before => "before",
            Self::Inside => "inside",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Reframe {
    window_key: String,
    at: Option<f64>,
}

/// `STATUS_WORD`.
const fn status_word_of(status: CallStatus) -> &'static str {
    match status {
        CallStatus::Queued => "queued",
        CallStatus::Running => "running",
        CallStatus::Waiting => "waiting on you",
        CallStatus::Done => "done",
        CallStatus::Failed => "failed",
    }
}

/// `RUN_STATUS_LOOK`: the word of the run's badge.
const fn status_label_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Not started",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

/// `RUN_STATUS_LOOK`: the tone of the run's badge.
const fn status_variant_of(status: RunStatus) -> BadgeVariant {
    match status {
        RunStatus::Done => BadgeVariant::Success,
        RunStatus::Failed => BadgeVariant::Destructive,
        _ => BadgeVariant::Secondary,
    }
}

const ORPHAN_SERIES: SeriesSlot = SeriesSlot::One;

/// Two dispatches in one tick can land a few milliseconds apart: one call
/// ending and the next starting.
const HANDOFF_SLACK_MS: f64 = 30.0;

const MIN_ZOOM_MS: f64 = 200.0;

const MIN_BRUSH_PX: f64 = 8.0;

const LIVE_MARGIN_MS: f64 = 1500.0;

/// A call that takes this long or more is slow.
const SLOW_AFTER_MS: f64 = 1500.0;

const HORIZONS: [f64; 9] = [
    2000.0, 3000.0, 4000.0, 5000.0, 6000.0, 8000.0, 10000.0, 12000.0, 15000.0,
];

const TICK_STEPS: [f64; 13] = [
    50.0, 100.0, 200.0, 250.0, 500.0, 1000.0, 2000.0, 2500.0, 5000.0, 10000.0, 15000.0, 30000.0,
    60000.0,
];

const MAX_TICKS: f64 = 5.0;

const INDENT_PX: f64 = 12.0;

/// A running bar and the playhead are drawn one step ahead and travel there
/// at a constant speed, so one transition plays per step. `GROW` below lasts
/// exactly as long.
const GROW_STEP_MS: u64 = 1000;

const MIN_BAR_PERCENT: f64 = 0.6;

const GROW: &str = "transition-transform duration-1000 ease-linear motion-reduce:transition-none";

const GLIDE: &str =
    "transition-transform duration-300 ease-(--ease-in-out-strong) motion-reduce:transition-none";

/// A bar is a clip that ends where the bar ends, holding a fill that starts
/// where the bar starts. Both move by transform and their offsets add up, so
/// the bar keeps its corners, its ring and its hatch while it grows.
const BAR_CLIP: &str = "absolute inset-0 my-auto h-2.5 overflow-hidden rounded-[3px]";

const BAR_FILL: &str = "absolute inset-0 rounded-[3px]";

/// A call that is running starts from nothing, so its bar is seen growing
/// from the first frame. A bar that arrives finished is drawn whole.
const CLIP_BIRTH: &str = "starting:[transform:translateX(var(--bar-closed))]";

const FILL_BIRTH: &str = "starting:[transform:translateX(100%)]";

const LABEL_BIRTH: &str = "starting:[transform:translateX(var(--label-from))]";

const FAILED_TINT: &str = "color-mix(in oklab, var(--destructive) 12%, transparent)";

const FAILED_RING: &str = "color-mix(in oklab, var(--destructive) 50%, transparent)";

const ROW_GRID: &str = "grid grid-cols-[7.5rem_1fr] @lg:grid-cols-[10rem_1fr]";

/// Where the time column of `ROW_GRID` starts, for what is drawn across
/// every row at once.
const TIME_COLUMN: &str = "start-[7.5rem] @lg:start-[10rem]";

const ROW_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 aria-expanded:bg-foreground/[0.03] h-8 w-full cursor-pointer items-center rounded-md text-start outline-none focus-visible:ring-[3px]";

const GRID_LINE: &str = "border-foreground/[0.05] hairline-l absolute inset-0";

const PLAYHEAD: &str = "absolute inset-0 starting:[transform:translateX(var(--playhead-from))]";

const PLAYHEAD_LANE: &str = "pointer-events-none absolute inset-y-0 end-0 overflow-hidden";

const AXIS: &str = "focus-visible:ring-ring/25 relative h-7 cursor-crosshair touch-none overflow-hidden rounded-md outline-none select-none focus-visible:ring-[3px]";

const AXIS_TICK: &str = "absolute inset-x-0 top-1.5 transition-[transform,opacity] duration-300 ease-(--ease-in-out-strong) motion-reduce:transition-none starting:opacity-0";

const TICK_LABEL: &str = "text-muted-foreground absolute start-0 top-0 text-[11px] tabular-nums";

const SECTION: &str = "bg-card hairline-ring ring-border @container flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-4";

/// The demonstration's height for the waterfall, kept while rows come and go.
const SECTION_HEIGHT: &str = "min-h-[36.5rem] @lg:min-h-[34rem]";

const CLEAR_SEARCH: &str = "text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 absolute end-1 top-1/2 inline-flex size-5 -translate-y-1/2 cursor-pointer items-center justify-center rounded-[5px] outline-none focus-visible:ring-[3px]";

const DURATION_LABEL: &str = "text-muted-foreground text-[11px] whitespace-nowrap";

const ZOOM_RESET: &str = "Zoom reset";

fn agent_status_of(status: AgentStatus) -> CallStatus {
    match status {
        AgentStatus::Idle => CallStatus::Queued,
        AgentStatus::Running => CallStatus::Running,
        AgentStatus::Waiting => CallStatus::Waiting,
        AgentStatus::Done => CallStatus::Done,
        AgentStatus::Failed => CallStatus::Failed,
    }
}

fn agent_row_of(agent: &RunAgent, depth: usize) -> Option<TraceRow> {
    let started_at = agent.started_at?;
    let task = agent.task.clone();
    let label = task.unwrap_or_else(|| agent.name.clone());
    let row = TraceRow {
        id: agent.id.clone(),
        kind: TraceKind::Agent,
        depth,
        name: agent.name.clone(),
        label,
        status: agent_status_of(agent.status),
        series: agent.series,
        agent_name: agent.name.clone(),
        started_at,
        ended_at: agent.ended_at,
        model: agent.model.clone(),
        input: None,
        output: None,
        error: None,
    };
    Some(row)
}

fn call_row_of(
    call: &ToolCall,
    depth: usize,
    series: SeriesSlot,
    agent_name: &str,
) -> Option<TraceRow> {
    let started_at = call.started_at?;
    let members = call.input.clone();
    let input = members.map(JsonValue::Object);
    let row = TraceRow {
        id: call.id.clone(),
        kind: TraceKind::Call,
        depth,
        name: call.tool.clone(),
        label: call.label.clone(),
        status: call.status,
        series,
        agent_name: agent_name.to_string(),
        started_at,
        ended_at: call.ended_at,
        model: None,
        input,
        output: call.output.clone(),
        error: call.error.clone(),
    };
    Some(row)
}

fn by_start(first: &TraceNode, second: &TraceNode) -> Ordering {
    first.row.started_at.total_cmp(&second.row.started_at)
}

fn is_call_of(call: &ToolCall, agent_id: &str) -> bool {
    call.agent_id.as_deref() == Some(agent_id)
}

fn is_child_of(agent: &RunAgent, parent_id: &str) -> bool {
    agent.parent_id.as_deref() == Some(parent_id)
}

fn node_of_agent(agent: &RunAgent, depth: usize, run: &RunSnapshot) -> Option<TraceNode> {
    let row = agent_row_of(agent, depth)?;
    let child_depth = depth + 1;
    let mut children = Vec::new();
    for call in &run.calls {
        if !is_call_of(call, &agent.id) {
            continue;
        }
        let call_row = call_row_of(call, child_depth, agent.series, &agent.name);
        if let Some(call_row) = call_row {
            let leaf = TraceNode {
                row: call_row,
                children: Vec::new(),
            };
            children.push(leaf);
        }
    }
    for child in &run.agents {
        if !is_child_of(child, &agent.id) {
            continue;
        }
        let child_node = node_of_agent(child, child_depth, run);
        if let Some(child_node) = child_node {
            children.push(child_node);
        }
    }
    children.sort_by(by_start);
    Some(TraceNode { row, children })
}

fn tree_of(run: &RunSnapshot) -> Vec<TraceNode> {
    let mut roots = Vec::new();
    for agent in &run.agents {
        if agent.parent_id.is_some() {
            continue;
        }
        let node = node_of_agent(agent, 0, run);
        if let Some(node) = node {
            roots.push(node);
        }
    }
    for call in &run.calls {
        if call.agent_id.is_some() {
            continue;
        }
        let call_row = call_row_of(call, 0, ORPHAN_SERIES, "Run");
        if let Some(call_row) = call_row {
            let leaf = TraceNode {
                row: call_row,
                children: Vec::new(),
            };
            roots.push(leaf);
        }
    }
    roots.sort_by(by_start);
    roots
}

fn flatten_into(nodes: &[TraceNode], rows: &mut Vec<TraceRow>) {
    for node in nodes {
        rows.push(node.row.clone());
        flatten_into(&node.children, rows);
    }
}

fn rows_of(tree: &[TraceNode]) -> Vec<TraceRow> {
    let mut rows = Vec::new();
    flatten_into(tree, &mut rows);
    rows
}

fn end_of(row: &TraceRow, now: f64) -> f64 {
    if let Some(ended_at) = row.ended_at {
        return ended_at;
    }
    f64::max(now, row.started_at)
}

fn duration_of(row: &TraceRow, now: f64) -> f64 {
    let end = end_of(row, now);
    end - row.started_at
}

/// The place in `nodes` of the node that ended last, no later than
/// `cursor`; the first one wins a tie.
fn last_ending_before(nodes: &[&TraceNode], cursor: f64, now: f64) -> Option<usize> {
    let mut best = None;
    let mut best_end = f64::NEG_INFINITY;
    let limit = cursor + HANDOFF_SLACK_MS;
    for (index, node) in nodes.iter().enumerate() {
        let end = end_of(&node.row, now);
        let fits = end <= limit;
        let is_later = end > best_end;
        if fits && is_later {
            best = Some(index);
            best_end = end;
        }
    }
    best
}

/// Walks back from the end: the child that finished last, then the one that
/// finished before it started, and so on.
fn collect_critical(node: &TraceNode, now: f64, ids: &mut HashSet<String>) {
    ids.insert(node.row.id.clone());
    let mut remaining: Vec<&TraceNode> = node.children.iter().collect();
    let mut cursor = end_of(&node.row, now);
    let mut next = last_ending_before(&remaining, cursor, now);
    while let Some(index) = next {
        let taken = remaining.remove(index);
        collect_critical(taken, now, ids);
        cursor = taken.row.started_at;
        next = last_ending_before(&remaining, cursor, now);
    }
}

fn critical_ids_of(tree: &[TraceNode], now: f64) -> HashSet<String> {
    let mut ids = HashSet::new();
    for root in tree {
        collect_critical(root, now, &mut ids);
    }
    ids
}

fn shown_critical_ids_of(tree: &[TraceNode], now: f64, is_shown: bool) -> Option<HashSet<String>> {
    if !is_shown {
        return None;
    }
    let ids = critical_ids_of(tree, now);
    Some(ids)
}

fn matches_filter(row: &TraceRow, filter: Filter, now: f64) -> bool {
    if filter == Filter::Errors {
        return row.status == CallStatus::Failed;
    }
    if filter == Filter::Slow {
        let is_call = row.kind == TraceKind::Call;
        let is_slow = duration_of(row, now) >= SLOW_AFTER_MS;
        return is_call && is_slow;
    }
    true
}

fn matching_rows_of(rows: &[TraceRow], filter: Filter, now: f64) -> Vec<TraceRow> {
    let kept = rows.iter().filter(|row| matches_filter(row, filter, now));
    kept.cloned().collect()
}

/// How many rows a filter keeps at a given moment, counted from the run
/// itself for the announcement.
fn matching_count_of(run: &RunSnapshot, filter: Filter, now: f64) -> usize {
    let tree = tree_of(run);
    let rows = rows_of(&tree);
    let matching = matching_rows_of(&rows, filter, now);
    matching.len()
}

fn matches_query(row: &TraceRow, query: &str) -> bool {
    let trimmed = query.trim();
    let needle = trimmed.to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let name = row.name.to_lowercase();
    let label = row.label.to_lowercase();
    let in_name = name.contains(&needle);
    let in_label = label.contains(&needle);
    in_name || in_label
}

fn visible_rows_of(rows: &[TraceRow], filter: Filter, now: f64, query: &str) -> Vec<TraceRow> {
    let filtered = matching_rows_of(rows, filter, now);
    let visible = filtered.into_iter().filter(|row| matches_query(row, query));
    visible.collect()
}

fn ids_of(rows: &[TraceRow]) -> Vec<String> {
    let ids = rows.iter().map(|row| row.id.clone());
    ids.collect()
}

fn stepped_horizon_of(elapsed: f64) -> f64 {
    let needed = elapsed + LIVE_MARGIN_MS;
    let horizon = HORIZONS.into_iter().find(|candidate| *candidate >= needed);
    if let Some(horizon) = horizon {
        return horizon;
    }
    let minutes = (needed / 60000.0).ceil();
    minutes * 60000.0
}

/// The fixed window holds as long as the run fits in it: bars only grow,
/// none of them moves.
fn fixed_horizon_of(spent: f64, window_ms: f64) -> Option<f64> {
    if spent > window_ms {
        return None;
    }
    Some(window_ms)
}

fn horizon_of(run: &RunSnapshot, now: f64, window_ms: f64) -> f64 {
    let Some(started_at) = run.started_at else {
        return window_ms;
    };
    if let Some(ended_at) = run.ended_at {
        let total = ended_at - started_at;
        let fixed = fixed_horizon_of(total, window_ms);
        if let Some(fixed) = fixed {
            return fixed;
        }
        return f64::max(total, MIN_ZOOM_MS);
    }
    let elapsed = now - started_at;
    let fixed = fixed_horizon_of(elapsed, window_ms);
    if let Some(fixed) = fixed {
        return fixed;
    }
    stepped_horizon_of(elapsed)
}

fn tick_step_of(span: f64) -> f64 {
    for step in TICK_STEPS {
        let count = span / step;
        if count <= MAX_TICKS {
            return step;
        }
    }
    let longest = MAX_TICKS * 60000.0;
    let minutes = (span / longest).ceil();
    minutes * 60000.0
}

fn ticks_of(time_window: TimeWindow) -> Vec<f64> {
    let span = time_window.to - time_window.from;
    let step = tick_step_of(span);
    let first_index = (time_window.from / step).ceil();
    let mut ticks = Vec::new();
    let mut tick = first_index * step;
    while tick <= time_window.to {
        ticks.push(tick);
        tick += step;
    }
    ticks
}

/// `Number(seconds.toFixed(2))`.
fn two_digits_of(seconds: f64) -> f64 {
    let fixed = format!("{seconds:.2}");
    let parsed = fixed.parse::<f64>();
    parsed.unwrap_or(seconds)
}

fn tick_label_of(milliseconds: f64) -> String {
    if milliseconds == 0.0 {
        return "0".to_string();
    }
    if milliseconds < 1000.0 {
        let text = number_text(milliseconds);
        return format!("{text}ms");
    }
    let seconds = milliseconds / 1000.0;
    let rounded = two_digits_of(seconds);
    let text = number_text(rounded);
    format!("{text}s")
}

fn percent_of(milliseconds: f64, time_window: TimeWindow) -> f64 {
    let span = time_window.to - time_window.from;
    let offset = milliseconds - time_window.from;
    (offset / span) * 100.0
}

fn tick_align_of(left: f64) -> &'static str {
    if left < 4.0 {
        return "translate-x-0";
    }
    if left > 96.0 {
        return "-translate-x-full";
    }
    "-translate-x-1/2"
}

fn clamp_window(time_window: TimeWindow, horizon: f64) -> TimeWindow {
    let span = time_window.to - time_window.from;
    let bounded_span = f64::min(span, horizon);
    let latest_from = horizon - bounded_span;
    let earliest = f64::max(0.0, time_window.from);
    let from = f64::min(earliest, latest_from);
    let to = from + bounded_span;
    TimeWindow { from, to }
}

fn centered_window(center: f64, span: f64, horizon: f64) -> TimeWindow {
    let half = span / 2.0;
    let from = center - half;
    let to = center + half;
    clamp_window(TimeWindow { from, to }, horizon)
}

fn center_of(time_window: TimeWindow) -> f64 {
    let span = time_window.to - time_window.from;
    let half = span / 2.0;
    time_window.from + half
}

fn zoomed_in(time_window: TimeWindow, horizon: f64) -> TimeWindow {
    let span = time_window.to - time_window.from;
    let center = center_of(time_window);
    let halved = span / 2.0;
    let next_span = f64::max(MIN_ZOOM_MS, halved);
    centered_window(center, next_span, horizon)
}

fn zoomed_out(time_window: TimeWindow, horizon: f64) -> Option<TimeWindow> {
    let span = time_window.to - time_window.from;
    let next_span = span * 2.0;
    if next_span >= horizon {
        return None;
    }
    let center = center_of(time_window);
    let next = centered_window(center, next_span, horizon);
    Some(next)
}

fn panned(time_window: TimeWindow, direction: f64, horizon: f64) -> TimeWindow {
    let span = time_window.to - time_window.from;
    let shift = span * 0.2 * direction;
    let from = time_window.from + shift;
    let to = time_window.to + shift;
    clamp_window(TimeWindow { from, to }, horizon)
}

fn window_from_brush(
    brush: Brush,
    width: f64,
    time_window: TimeWindow,
    horizon: f64,
) -> TimeWindow {
    let span = time_window.to - time_window.from;
    let start_px = f64::min(brush.start_x, brush.current_x);
    let end_px = f64::max(brush.start_x, brush.current_x);
    let start_share = start_px / width;
    let end_share = end_px / width;
    let from = time_window.from + start_share * span;
    let to = time_window.from + end_share * span;
    let center = (from + to) / 2.0;
    let picked = to - from;
    let next_span = f64::max(MIN_ZOOM_MS, picked);
    centered_window(center, next_span, horizon)
}

fn pan_direction_of(key: &str) -> f64 {
    if key == "ArrowLeft" {
        return -1.0;
    }
    1.0
}

/// A length as React writes a number of pixels: a zero has no unit.
fn px_of(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let text = number_text(value);
    format!("{text}px")
}

fn brush_style_of(brush: Option<Brush>) -> String {
    let Some(brush) = brush else {
        return String::new();
    };
    let left = f64::min(brush.start_x, brush.current_x);
    let moved = brush.current_x - brush.start_x;
    let width = moved.abs();
    let left_text = px_of(left);
    let width_text = px_of(width);
    format!("left:{left_text};width:{width_text}")
}

fn zoom_message_of(time_window: TimeWindow) -> String {
    let from_ms = time_window.from.round();
    let to_ms = time_window.to.round();
    let from = tick_label_of(from_ms);
    let to = tick_label_of(to_ms);
    format!("Zoomed to {from} to {to}")
}

fn window_key_of(time_window: &TimeWindow) -> String {
    let from = number_text(time_window.from);
    let to = number_text(time_window.to);
    format!("{from}:{to}")
}

fn translate_style_of(offset: f64) -> String {
    let offset_text = number_text(offset);
    format!("transform:translateX({offset_text}%)")
}

/// The outline of a bar that has one: a failed call, or an agent, whose bar
/// is a light tint.
fn ring_color_of(row: &TraceRow) -> Option<String> {
    if row.status == CallStatus::Failed {
        return Some(FAILED_RING.to_string());
    }
    if row.kind == TraceKind::Agent {
        let series = series_color_of(row.series);
        let ring = format!("color-mix(in oklab, {series} 45%, transparent)");
        return Some(ring);
    }
    None
}

/// The fill's colours, as style declarations.
fn fill_look_of(row: &TraceRow) -> String {
    let series = series_color_of(row.series);
    if row.status == CallStatus::Failed {
        let hatch = hatch_of("var(--destructive)", 55.0);
        return format!("background-color:{FAILED_TINT};background-image:{hatch}");
    }
    if row.kind == TraceKind::Agent {
        return format!("background-color:color-mix(in oklab, {series} 18%, transparent)");
    }
    format!("background-color:{series}")
}

fn outline_of(ring: Option<String>) -> Option<String> {
    let ring = ring?;
    let outline = format!("inset 0 0 0 var(--hairline) {ring}");
    Some(outline)
}

/// The fill is cut at the end of the bar, so the clip draws that side of the
/// outline.
fn end_outline_of(ring: Option<String>) -> Option<String> {
    let ring = ring?;
    let outline = format!("inset calc(var(--hairline) * -1) 0 0 0 {ring}");
    Some(outline)
}

/// Without motion nothing travels, so nothing is drawn ahead of the present.
fn lead_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    GROW_STEP_MS as f64
}

/// A running bar reaches one step past the present: it gets there as the
/// step ends.
fn reach_of(row: &TraceRow, now: f64, lead: f64) -> f64 {
    if let Some(ended_at) = row.ended_at {
        return ended_at;
    }
    let present = f64::max(now, row.started_at);
    if row.status == CallStatus::Running {
        return present + lead;
    }
    present
}

fn span_of(
    row: &TraceRow,
    run_start: f64,
    time_window: TimeWindow,
    now: f64,
    lead: f64,
) -> BarSpan {
    let start_ms = row.started_at - run_start;
    let reach = reach_of(row, now, lead);
    let end_ms = reach - run_start;
    let start = percent_of(start_ms, time_window);
    let reached = percent_of(end_ms, time_window);
    let shortest = start + MIN_BAR_PERCENT;
    let end = f64::max(reached, shortest);
    BarSpan { start, end }
}

fn clip_style_of(row: &TraceRow, span: BarSpan) -> String {
    let offset = span.end - 100.0;
    let closed = span.start - 100.0;
    let ring = ring_color_of(row);
    let transform = translate_style_of(offset);
    let closed_text = number_text(closed);
    let closing = format!("--bar-closed:{closed_text}%");
    let Some(outline) = end_outline_of(ring) else {
        return format!("{transform};{closing}");
    };
    format!("{transform};box-shadow:{outline};{closing}")
}

fn fill_style_of(row: &TraceRow, span: BarSpan) -> String {
    let width = span.end - span.start;
    let offset = 100.0 - width;
    let ring = ring_color_of(row);
    let look = fill_look_of(row);
    let transform = translate_style_of(offset);
    let Some(outline) = outline_of(ring) else {
        return format!("{look};{transform}");
    };
    format!("{look};box-shadow:{outline};{transform}")
}

fn label_side_of(span: BarSpan) -> LabelSide {
    if span.end <= 80.0 {
        return LabelSide::After;
    }
    if span.start >= 20.0 {
        return LabelSide::Before;
    }
    LabelSide::Inside
}

fn label_offset_of(side: LabelSide, span: BarSpan) -> f64 {
    match side {
        LabelSide::After => span.end,
        LabelSide::Before => span.start - 100.0,
        LabelSide::Inside => 0.0,
    }
}

fn label_style_of(side: LabelSide, span: BarSpan) -> String {
    let offset = label_offset_of(side, span);
    let transform = translate_style_of(offset);
    let from_text = number_text(span.start);
    format!("{transform};--label-from:{from_text}%")
}

fn bar_motion_of(is_running: bool, is_reframing: bool) -> &'static str {
    let is_growing = is_running && !is_reframing;
    if is_growing {
        return GROW;
    }
    GLIDE
}

fn clip_birth_of(is_running: bool) -> &'static str {
    if is_running {
        return CLIP_BIRTH;
    }
    ""
}

fn fill_birth_of(is_running: bool) -> &'static str {
    if is_running {
        return FILL_BIRTH;
    }
    ""
}

fn label_birth_of(follows_end: bool) -> &'static str {
    if follows_end {
        return LABEL_BIRTH;
    }
    ""
}

/// The window a bar last drew at and the clock time it changed at: none
/// for the window it was born with.
fn reframe_of(previous: Option<&Reframe>, window_key: String, now: f64) -> Reframe {
    let Some(previous) = previous else {
        return Reframe {
            window_key,
            at: None,
        };
    };
    if previous.window_key == window_key {
        return previous.clone();
    }
    Reframe {
        window_key,
        at: Some(now),
    }
}

fn dim_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-30";
    }
    "opacity-100"
}

fn tab_index_of(is_tabbable: bool) -> &'static str {
    if is_tabbable {
        return "0";
    }
    "-1"
}

fn tabbable_id_of(active_id: Option<String>, visible_ids: &[String]) -> Option<String> {
    if let Some(active_id) = active_id {
        let is_active_visible = visible_ids.contains(&active_id);
        if is_active_visible {
            return Some(active_id);
        }
    }
    let first = visible_ids.first();
    first.cloned()
}

fn call_count_of(run: &RunSnapshot) -> String {
    let count = run.calls.len();
    if count == 1 {
        return "1 call".to_string();
    }
    format!("{count} calls")
}

fn row_count_of(count: usize) -> String {
    if count == 1 {
        return "1 row".to_string();
    }
    format!("{count} rows")
}

/// What comes before the match, the match and what comes after it, when the
/// trimmed query is found in `text`, ignoring case.
fn highlight_of(text: &str, query: &str) -> Option<(String, String, String)> {
    let trimmed = query.trim();
    let needle = trimmed.to_lowercase();
    if needle.is_empty() {
        return None;
    }
    let lowered = text.to_lowercase();
    let start = lowered.find(&needle)?;
    let end = start + needle.len();
    let before = text.get(..start)?;
    let found = text.get(start..end)?;
    let after = text.get(end..)?;
    Some((before.to_string(), found.to_string(), after.to_string()))
}

fn row_timespan_of(row: &TraceRow) -> Timespan {
    Timespan {
        started_at: Some(row.started_at),
        ended_at: row.ended_at,
    }
}

fn dot_style_of(row: &TraceRow) -> String {
    let color = series_color_of(row.series);
    format!("background-color:{color}")
}

fn started_label_of(row: &TraceRow, run_start: f64) -> String {
    let offset = row.started_at - run_start;
    let rounded = offset.round();
    tick_label_of(rounded)
}

fn playhead_style_of(now: f64, run_start: f64, time_window: TimeWindow, lead: f64) -> String {
    let present = f64::max(now, run_start);
    let elapsed = present - run_start;
    let ahead = elapsed + lead;
    let from = percent_of(elapsed, time_window);
    let to = percent_of(ahead, time_window);
    let transform = translate_style_of(to);
    let from_text = number_text(from);
    format!("{transform};--playhead-from:{from_text}%")
}

fn shown_windows_of(is_shown: bool, time_window: TimeWindow) -> Vec<TimeWindow> {
    if !is_shown {
        return Vec::new();
    }
    vec![time_window]
}

fn is_dimmed_in(critical_ids: Option<&HashSet<String>>, row_id: &str) -> bool {
    let Some(critical_ids) = critical_ids else {
        return false;
    };
    !critical_ids.contains(row_id)
}

fn toggle_id(ids: &mut Vec<String>, row_id: String) {
    let is_open = ids.contains(&row_id);
    if is_open {
        ids.retain(|id| *id != row_id);
        return;
    }
    ids.push(row_id);
}

/// `indexOf`: where `row_id` is among `ids`, or -1.
fn index_in(ids: &[String], row_id: &str) -> isize {
    let found = ids.iter().position(|id| id == row_id);
    let Some(found) = found else {
        return -1;
    };
    found as isize
}

fn id_at(ids: &[String], index: isize) -> Option<&String> {
    let Ok(index) = usize::try_from(index) else {
        return None;
    };
    ids.get(index)
}

/// True from the render where the time window changes until the next tick
/// of the clock, so a running bar glides to the new scale with the others
/// instead of crawling there.
fn use_reframing(time_window: TimeWindow, now: f64) -> bool {
    let mut reframe = use_hook(|| CopyValue::new(None::<Reframe>));
    let window_key = window_key_of(&time_window);
    let previous = reframe.peek().clone();
    let next = reframe_of(previous.as_ref(), window_key, now);
    let is_reframing = next.at == Some(now);
    reframe.set(Some(next));
    is_reframing
}

/// The text with the first match of the query marked.
#[component]
fn Highlighted(text: String, query: String) -> Element {
    let parts = highlight_of(&text, &query);
    let Some((before, found, after)) = parts else {
        return rsx! { "{text}" };
    };
    rsx! {
        "{before}"
        mark { class: "bg-primary/15 text-foreground rounded-[3px]", "{found}" }
        "{after}"
    }
}

fn guide_style_of(level: usize) -> String {
    let start = level as f64 * INDENT_PX;
    let left = start + 5.0;
    let left_text = px_of(left);
    format!("left:{left_text}")
}

/// One hairline per level of depth, in front of the row's name.
#[component]
fn IndentGuides(depth: usize) -> Element {
    let width = depth as f64 * INDENT_PX;
    let width_text = px_of(width);
    let style = format!("width:{width_text}");
    rsx! {
        span {
            "aria-hidden": "true",
            class: "relative shrink-0 self-stretch",
            style,
            for level in 0..depth {
                span {
                    key: "{level}",
                    class: "bg-border absolute inset-y-0 w-(--hairline)",
                    style: guide_style_of(level),
                }
            }
        }
    }
}

/// An agent's name after its colour, or a call's tool in mono.
#[component]
fn RowName(row: TraceRow, query: String) -> Element {
    if row.kind == TraceKind::Agent {
        let dot_style = dot_style_of(&row);
        return rsx! {
            span { class: "flex min-w-0 items-center gap-1.5",
                span { class: "size-2 shrink-0 rounded-full", style: dot_style }
                span { class: "truncate text-[13px] font-medium",
                    Highlighted { text: row.name, query }
                }
            }
        };
    }
    rsx! {
        span { class: "min-w-0 truncate font-mono text-xs",
            Highlighted { text: row.name, query }
        }
    }
}

/// The time grid behind a row's bar.
#[component]
fn GridLines(ticks: Vec<f64>, time_window: TimeWindow) -> Element {
    let line_class = cn(&[GRID_LINE, GLIDE]);
    let lines = ticks.iter().map(|tick| {
        let tick_key = number_text(*tick);
        let offset = percent_of(*tick, time_window);
        let style = translate_style_of(offset);
        rsx! {
            span {
                key: "{tick_key}",
                "aria-hidden": "true",
                class: line_class.clone(),
                style,
            }
        }
    });
    rsx! {
        {lines}
    }
}

/// A row's bar and how long it took: the bar grows while the call runs,
/// and the duration sits after it, before it or inside it, wherever it fits.
#[component]
fn TraceBar(row: TraceRow, run_start: f64, time_window: TimeWindow, is_dimmed: bool) -> Element {
    let is_running = row.status == CallStatus::Running;
    let should_reduce_motion = use_prefers_reduced_motion();
    let now = use_live_now(GROW_STEP_MS, is_running);
    let time = now();
    let is_reframing = use_reframing(time_window, time);
    let lead = lead_of(should_reduce_motion());
    let span = span_of(&row, run_start, time_window, time, lead);
    let side = label_side_of(span);
    let is_after = side == LabelSide::After;
    let follows_end = is_after && is_running;
    let travel = bar_motion_of(is_running, is_reframing);
    let lane_class = cn(&[
        "absolute inset-0 transition-opacity duration-300",
        dim_of(is_dimmed),
    ]);
    let clip_class = cn(&[BAR_CLIP, clip_birth_of(is_running), travel]);
    let fill_class = cn(&[BAR_FILL, fill_birth_of(is_running), travel]);
    let label_class = cn(&[side.lane(), label_birth_of(follows_end), travel]);
    let clip_style = clip_style_of(&row, span);
    let fill_style = fill_style_of(&row, span);
    let label_style = label_style_of(side, span);
    let timespan = row_timespan_of(&row);
    // A new side draws a new label, as React's `key={side}` does, so the
    // label is born where its side starts.
    let sides = [side.name()];
    rsx! {
        span { class: lane_class,
            span { "aria-hidden": "true", class: clip_class, style: clip_style,
                span { class: fill_class, style: fill_style }
            }
            for side_key in sides {
                span {
                    key: "{side_key}",
                    class: label_class.clone(),
                    style: label_style.clone(),
                    LiveDuration {
                        item: timespan,
                        is_running,
                        class: DURATION_LABEL,
                    }
                }
            }
        }
    }
}

/// The present, as a line that crosses the rows: it travels one step at a
/// time, like the running bars it leads. It fades in and out with its
/// window.
#[component]
fn Playhead(run_start: f64, time_window: TimeWindow, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    let should_reduce_motion = use_prefers_reduced_motion();
    let now = use_live_now(GROW_STEP_MS, true);
    let lead = lead_of(should_reduce_motion());
    let style = playhead_style_of(now(), run_start, time_window, lead);
    let class = cn(&[PLAYHEAD, GROW]);
    rsx! {
        div {
            class: "absolute inset-0",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class, style,
                span { class: "bg-primary/70 absolute inset-y-0 start-0 w-px" }
            }
        }
    }
}

/// When the row started, how long it took and which agent ran it.
#[component]
fn DetailMeta(row: TraceRow, run_start: f64) -> Element {
    let started_at = started_label_of(&row, run_start);
    let timespan = row_timespan_of(&row);
    let is_running = row.status == CallStatus::Running;
    let has_model = row.model.is_some();
    let model = row.model.unwrap_or_default();
    rsx! {
        dl { class: "text-muted-foreground grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5 text-xs",
            dt { "Agent" }
            dd { class: "text-foreground", "{row.agent_name}" }
            dt { "Started" }
            dd { class: "text-foreground tabular-nums", "at {started_at}" }
            dt { "Took" }
            dd { class: "text-foreground",
                LiveDuration { item: timespan, is_running }
            }
            if has_model {
                dt { "Model" }
                dd { class: "text-foreground", "{model}" }
            }
        }
    }
}

/// What a row opens on: its label, its times, what it was given, what it
/// gave back and the error it ended on.
#[component]
fn RowDetail(row: TraceRow, run_start: f64) -> Element {
    let has_input = row.input.is_some();
    let has_output = row.output.is_some();
    let is_failed = row.status == CallStatus::Failed;
    let error = row.error.clone();
    let error_text = error.unwrap_or_default();
    let input = row.input.clone();
    let output = row.output.clone();
    let label = row.label.clone();
    rsx! {
        div { class: "bg-card relative flex flex-col gap-3 px-2 pt-1 pb-3",
            p { class: "text-[13px] leading-5", "{label}" }
            DetailMeta { row, run_start }
            if has_input {
                div {
                    p { class: "text-muted-foreground mb-1 text-xs font-medium", "Input" }
                    JsonView { value: input }
                }
            }
            if has_output {
                div {
                    p { class: "text-muted-foreground mb-1 text-xs font-medium", "Output" }
                    JsonView { value: output }
                }
            }
            if is_failed {
                div {
                    p { class: "text-muted-foreground mb-1 text-xs font-medium", "Error" }
                    p { class: "bg-destructive/10 text-destructive-ink rounded-lg p-2.5 font-mono text-xs leading-relaxed",
                        "{error_text}"
                    }
                }
            }
        }
    }
}

type RowButtons = Signal<HashMap<String, Rc<MountedData>>>;

fn focus_row(buttons: RowButtons, row_id: Option<&String>) {
    let Some(row_id) = row_id else {
        return;
    };
    let registry = buttons.peek();
    let found = registry.get(row_id);
    let Some(button) = found.cloned() else {
        return;
    };
    spawn(async move {
        let _ = button.set_focus(true).await;
    });
}

/// One row of the waterfall, entering, at rest or leaving: a button that
/// opens on the row's details, the arrow keys moving between rows.
#[component]
fn TraceRowItem(
    row: TraceRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    run_start: f64,
    time_window: TimeWindow,
    ticks: Vec<f64>,
    query: String,
    is_open: bool,
    is_dimmed: bool,
    tab_index: &'static str,
    buttons: RowButtons,
    on_toggle: EventHandler<String>,
    on_focus_row: EventHandler<String>,
    on_key_down: EventHandler<(KeyboardEvent, String)>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let detail_id = format!("trace-detail-{}", row.id);
    let controls_id = detail_id.clone();
    let status_word = status_word_of(row.status);
    let button_class = cn(&[ROW_GRID, ROW_BUTTON]);
    let mount_id = row.id.clone();
    let click_id = row.id.clone();
    let focus_id = row.id.clone();
    let key_id = row.id.clone();
    let label = row.label.clone();
    let depth = row.depth;
    let register = move |event: MountedEvent| {
        let mut registry = buttons;
        registry.write().insert(mount_id.clone(), event.data());
    };
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div {
                button {
                    onmounted: register,
                    r#type: "button",
                    tabindex: tab_index,
                    "aria-expanded": is_open,
                    "aria-controls": controls_id,
                    onclick: move |_| on_toggle.call(click_id.clone()),
                    onfocus: move |_| on_focus_row.call(focus_id.clone()),
                    onkeydown: move |event: KeyboardEvent| on_key_down.call((event, key_id.clone())),
                    class: button_class,
                    span { class: "flex h-full min-w-0 items-center gap-1 ps-2 pe-2",
                        IndentGuides { depth }
                        RowName { row: row.clone(), query }
                        span { class: "sr-only", ", {label}, {status_word}" }
                    }
                    span { class: "relative h-full min-w-0 overflow-hidden",
                        GridLines { ticks, time_window }
                        TraceBar {
                            row: row.clone(),
                            run_start,
                            time_window,
                            is_dimmed,
                        }
                    }
                }
                Fold { open: is_open, id: detail_id,
                    RowDetail { row, run_start }
                }
            }
        }
    }
}

/// Keeps the pointer on the axis while a range is dragged, even past its
/// edges, as `setPointerCapture` does in React.
const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
const axis = point?.closest('[role="group"]');
try {
  axis?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let pointer = event.pointer_id().to_string();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let with_x = CAPTURE.replace("__X__", &x);
    let with_y = with_x.replace("__Y__", &y);
    let script = with_y.replace("__POINTER__", &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// The left edge and the width of the axis, read once when a drag starts.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AxisBox {
    left: f64,
    width: f64,
}

async fn axis_box_of(axis: Option<Rc<MountedData>>) -> Option<AxisBox> {
    let axis = axis?;
    let rect = axis.get_client_rect().await.ok()?;
    let found = AxisBox {
        left: rect.origin.x,
        width: rect.size.width,
    };
    Some(found)
}

fn position_in(client_x: f64, axis: AxisBox) -> f64 {
    let offset = client_x - axis.left;
    let inside = f64::max(0.0, offset);
    f64::min(inside, axis.width)
}

/// The time axis: dragging across it zooms to the dragged range, plus and
/// minus zoom in and out, the arrows move a zoomed range.
#[component]
fn TimeAxis(
    ticks: Vec<f64>,
    time_window: TimeWindow,
    horizon: f64,
    is_zoomed: bool,
    on_zoom: EventHandler<(Option<TimeWindow>, String)>,
) -> Element {
    let mut brush = use_signal(|| None::<Brush>);
    let mut axis = use_signal(|| None::<Rc<MountedData>>);
    let axis_box = use_signal(|| None::<AxisBox>);
    let zoom_to = move |next: TimeWindow| {
        let message = zoom_message_of(next);
        on_zoom.call((Some(next), message));
    };
    let start_brush = move |event: PointerEvent| {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        let client_x = event.client_coordinates().x;
        let element = axis.peek().clone();
        spawn(async move {
            let found = axis_box_of(element).await;
            let Some(found) = found else {
                return;
            };
            let mut measured = axis_box;
            let mut dragged = brush;
            measured.set(Some(found));
            let x = position_in(client_x, found);
            dragged.set(Some(Brush {
                start_x: x,
                current_x: x,
            }));
        });
    };
    let move_brush = move |event: PointerEvent| {
        let current = *brush.peek();
        let Some(current) = current else {
            return;
        };
        let found = *axis_box.peek();
        let Some(found) = found else {
            return;
        };
        let client_x = event.client_coordinates().x;
        let x = position_in(client_x, found);
        brush.set(Some(Brush {
            current_x: x,
            ..current
        }));
    };
    let end_brush = move |_: PointerEvent| {
        let current = *brush.peek();
        let Some(current) = current else {
            return;
        };
        brush.set(None);
        let moved = current.current_x - current.start_x;
        let dragged_px = moved.abs();
        if dragged_px < MIN_BRUSH_PX {
            return;
        }
        let found = *axis_box.peek();
        let Some(found) = found else {
            return;
        };
        let next = window_from_brush(current, found.width, time_window, horizon);
        zoom_to(next);
    };
    let zoom_from_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_zoom_in = key == "+" || key == "=";
        if is_zoom_in {
            event.prevent_default();
            let next = zoomed_in(time_window, horizon);
            zoom_to(next);
            return;
        }
        if key == "-" {
            event.prevent_default();
            let next = zoomed_out(time_window, horizon);
            if let Some(next) = next {
                zoom_to(next);
                return;
            }
            on_zoom.call((None, ZOOM_RESET.to_string()));
            return;
        }
        let is_pan = key == "ArrowLeft" || key == "ArrowRight";
        if is_pan && is_zoomed {
            event.prevent_default();
            let direction = pan_direction_of(&key);
            let next = panned(time_window, direction, horizon);
            zoom_to(next);
            return;
        }
        let is_reset = key == "0" || key == "Escape";
        if is_reset && is_zoomed {
            event.prevent_default();
            on_zoom.call((None, ZOOM_RESET.to_string()));
        }
    };
    let marks = ticks.iter().map(|tick| {
        let tick_key = number_text(*tick);
        let offset = percent_of(*tick, time_window);
        let style = translate_style_of(offset);
        let label_class = cn(&[TICK_LABEL, tick_align_of(offset)]);
        let label = tick_label_of(*tick);
        rsx! {
            span { key: "{tick_key}", class: AXIS_TICK, style,
                span { class: label_class, "{label}" }
            }
        }
    });
    let shown_brush = brush();
    let has_brush = shown_brush.is_some();
    let brush_style = brush_style_of(shown_brush);
    rsx! {
        div {
            tabindex: "0",
            role: "group",
            "aria-label": "Time axis. Drag across it to zoom, or press plus and minus. Arrows move the zoomed range.",
            onmounted: move |event: MountedEvent| axis.set(Some(event.data())),
            onpointerdown: start_brush,
            onpointermove: move_brush,
            onpointerup: end_brush,
            onpointercancel: move |_| brush.set(None),
            onkeydown: zoom_from_keys,
            class: AXIS,
            {marks}
            if has_brush {
                span {
                    "aria-hidden": "true",
                    class: "bg-primary/10 border-primary/50 hairline-x absolute inset-y-0",
                    style: brush_style,
                }
            }
        }
    }
}

/// Reset zoom while zoomed, or a hint on how to zoom.
#[component]
fn ZoomControl(is_zoomed: bool, on_reset: EventHandler<()>) -> Element {
    let swap_key = is_zoomed.to_string();
    let is_whole = !is_zoomed;
    rsx! {
        Swap { swap_key, class: "h-7",
            if is_zoomed {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    onclick: move |_: MouseEvent| on_reset.call(()),
                    ZoomOutIcon {}
                    "Reset zoom"
                }
            }
            if is_whole {
                span { class: "text-muted-foreground text-xs", "Drag across the time axis to zoom" }
            }
        }
    }
}

/// True once a live run has lasted longer than its fixed window: from then
/// on the axis follows the clock.
fn use_has_outlasted(started_at: Option<f64>, is_running: bool) -> bool {
    let timeouts = use_timeouts();
    let outlasted_start = use_signal(|| None::<f64>);
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|started_at, is_running| {
        timeouts.clear_all();
        let Some(start) = started_at else {
            return;
        };
        if !is_running {
            return;
        }
        let ends_at = start + WINDOW_MS;
        let left = ends_at - now_ms();
        let delay = f64::max(0.0, left);
        let outlast = move || {
            let mut outlasted = outlasted_start;
            outlasted.set(Some(start));
        };
        timeouts.schedule(outlast, delay as u64);
    }));
    let outlasted = outlasted_start();
    let has_outlasted = outlasted.is_some();
    let is_this_run = outlasted == started_at;
    has_outlasted && is_this_run
}

/// A run as a waterfall of its agents and their calls along one time axis:
/// it filters to errors or slow calls, searches, shows the critical path,
/// zooms to a dragged range and opens each row on its details.
#[component]
fn TraceWaterfall(run: RunSnapshot) -> Element {
    let mut filter = use_signal(|| Filter::All);
    let mut query = use_signal(String::new);
    let mut is_critical_shown = use_signal(|| false);
    let mut zoom = use_signal(|| None::<TimeWindow>);
    let mut open_ids = use_signal(Vec::<String>::new);
    let mut active_id = use_signal(|| None::<String>);
    let mut message = use_signal(String::new);
    let buttons: RowButtons = use_signal(HashMap::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let status = run.status;
    let is_running = status == RunStatus::Running;
    let has_outlasted = use_has_outlasted(run.started_at, is_running);
    let picked = filter();
    let is_critical = is_critical_shown();
    let is_slow_filter = picked == Filter::Slow;
    let watches_rows = is_slow_filter || is_critical;
    let needs_clock = has_outlasted || watches_rows;
    let is_ticking = is_running && needs_clock;
    let now = use_live_now(1000, is_ticking);
    let time = now();
    let run_start = run.started_at.unwrap_or(time);
    let horizon = horizon_of(&run, time, WINDOW_MS);
    let full_window = TimeWindow {
        from: 0.0,
        to: horizon,
    };
    let zoomed = zoom();
    let time_window = zoomed.unwrap_or(full_window);
    let is_zoomed = zoomed.is_some();
    let ticks = ticks_of(time_window);
    let tree = tree_of(&run);
    let all_rows = rows_of(&tree);
    let critical_ids = shown_critical_ids_of(&tree, time, is_critical);
    let needle = query();
    let visible_rows = visible_rows_of(&all_rows, picked, time, &needle);
    let visible_ids = ids_of(&visible_rows);
    let tabbable_id = tabbable_id_of(active_id(), &visible_ids);
    let has_rows = !all_rows.is_empty();
    let has_no_rows = !has_rows;
    let has_visible_rows = !visible_rows.is_empty();
    let is_filtered_empty = has_rows && !has_visible_rows;
    let has_query = !needle.is_empty();
    let is_narrowed = picked != Filter::All;
    let has_needle = !needle.trim().is_empty();
    let is_filtered = is_narrowed || has_needle;
    let status_label = status_label_of(status);
    let status_variant = status_variant_of(status);
    let call_count = call_count_of(&run);
    let shown_count = row_count_of(visible_rows.len());
    let run_span = run.timespan();
    let has_started = run.started_at.is_some();
    let shows_playhead = is_running && has_started;
    let playhead_windows = shown_windows_of(shows_playhead, time_window);
    let playheads = use_presence_list(&playhead_windows, window_key_of, PresenceMode::Sync);
    let list = use_presence_list(
        &visible_rows,
        |row: &TraceRow| row.id.clone(),
        PresenceMode::Sync,
    );
    let toggle_row = use_callback(move |row_id: String| {
        open_ids.with_mut(|ids| toggle_id(ids, row_id));
    });
    let focus_on = use_callback(move |row_id: String| active_id.set(Some(row_id)));
    let keyed_ids = visible_ids.clone();
    let move_from_keys = use_callback(move |(event, row_id): (KeyboardEvent, String)| {
        let key = event.key().to_string();
        let index = index_in(&keyed_ids, &row_id);
        if key == "ArrowDown" {
            event.prevent_default();
            let next = id_at(&keyed_ids, index + 1);
            focus_row(buttons, next);
            return;
        }
        if key == "ArrowUp" {
            event.prevent_default();
            let previous = id_at(&keyed_ids, index - 1);
            focus_row(buttons, previous);
            return;
        }
        if key == "Home" {
            event.prevent_default();
            focus_row(buttons, keyed_ids.first());
            return;
        }
        if key == "End" {
            event.prevent_default();
            focus_row(buttons, keyed_ids.last());
            return;
        }
        let is_open = open_ids.peek().contains(&row_id);
        let is_escape = key == "Escape";
        if is_escape && is_open {
            event.prevent_default();
            open_ids.with_mut(|open| open.retain(|id| *id != row_id));
        }
    });
    let filter_run = run.clone();
    let change_filter = move |value: String| {
        let next = filter_of(&value);
        filter.set(next);
        let picked_at = now_ms();
        let matching = matching_count_of(&filter_run, next, picked_at);
        let count = row_count_of(matching);
        let word = next.word();
        message.set(format!("Showing {word}, {count}"));
    };
    let clear_query_from_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_escape = key == "Escape";
        let has_text = !query.peek().is_empty();
        if is_escape && has_text {
            event.prevent_default();
            query.set(String::new());
        }
    };
    let clear_filters = move |_: MouseEvent| {
        filter.set(Filter::All);
        query.set(String::new());
        message.set("Showing every call".to_string());
    };
    let toggle_critical = move |pressed: bool| {
        is_critical_shown.set(pressed);
        if pressed {
            message.set("Critical path shown, other calls faded".to_string());
            return;
        }
        message.set("Critical path hidden".to_string());
    };
    let change_zoom = use_callback(move |(next, zoom_message): (Option<TimeWindow>, String)| {
        zoom.set(next);
        message.set(zoom_message);
    });
    let reset_zoom = move |()| change_zoom.call((None, ZOOM_RESET.to_string()));
    let playhead_items = playheads.rows().into_iter().map(|item| {
        rsx! {
            Playhead {
                key: "{item.key}",
                run_start,
                time_window: item.item,
                presence: item.presence,
            }
        }
    });
    let open = open_ids();
    let row_items = list.rows().into_iter().map(|item| {
        let row_id = item.item.id.clone();
        let is_open = open.contains(&row_id);
        let is_dimmed = is_dimmed_in(critical_ids.as_ref(), &row_id);
        let is_tabbable = tabbable_id.as_deref() == Some(row_id.as_str());
        let tab_index = tab_index_of(is_tabbable);
        rsx! {
            TraceRowItem {
                key: "{item.key}",
                row: item.item,
                presence: item.presence,
                motion: row_motion,
                run_start,
                time_window,
                ticks: ticks.clone(),
                query: needle.clone(),
                is_open,
                is_dimmed,
                tab_index,
                buttons,
                on_toggle: toggle_row,
                on_focus_row: focus_on,
                on_key_down: move_from_keys,
            }
        }
    });
    rsx! {
        section {
            "aria-label": "Trace of {run.title}",
            class: cn(&[SECTION, SECTION_HEIGHT]),
            header { class: "flex items-start justify-between gap-3 px-1",
                div { class: "min-w-0",
                    h3 { class: "truncate text-sm font-medium", "{run.title}" }
                    p { class: "text-muted-foreground flex items-center gap-2 text-xs tabular-nums",
                        span { "{call_count}" }
                        if has_started {
                            LiveDuration { item: run_span, is_running }
                        }
                    }
                }
                Badge { variant: status_variant,
                    Swap { swap_key: status.name(), "{status_label}" }
                }
            }

            div { class: "flex flex-wrap items-center gap-2",
                Segments {
                    value: picked.value(),
                    segments: filter_segments(),
                    on_value_change: change_filter,
                    label: "Show calls",
                }
                Toggle {
                    size: ToggleSize::Sm,
                    variant: ToggleVariant::Outline,
                    pressed: is_critical,
                    on_pressed_change: toggle_critical,
                    class: "h-7 rounded-lg px-2.5 text-xs",
                    "Critical path"
                }
                div { class: "relative min-w-40 flex-1",
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2 top-1/2 size-3.5 -translate-y-1/2" }
                    Input {
                        size: ControlSize::Sm,
                        value: needle.clone(),
                        on_value_change: move |value: String| query.set(value),
                        onkeydown: clear_query_from_keys,
                        r#type: "search",
                        placeholder: "Search calls",
                        "aria-label": "Search calls",
                        class: "ps-7 pe-7",
                    }
                    if has_query {
                        button {
                            r#type: "button",
                            "aria-label": "Clear the search",
                            onclick: move |_| query.set(String::new()),
                            class: CLEAR_SEARCH,
                            XIcon { class: "size-3" }
                        }
                    }
                }
            }

            div { class: "flex flex-1 flex-col",
                div { class: cn(&[ROW_GRID, "items-center"]),
                    span { class: "text-muted-foreground ps-2 text-xs", "Call" }
                    TimeAxis {
                        ticks: ticks.clone(),
                        time_window,
                        horizon,
                        is_zoomed,
                        on_zoom: change_zoom,
                    }
                }
                div { class: "relative",
                    div {
                        "aria-hidden": "true",
                        class: cn(&[PLAYHEAD_LANE, TIME_COLUMN]),
                        {playhead_items}
                    }
                    ul {
                        "aria-label": "Calls on the time axis",
                        class: "flex flex-col",
                        {row_items}
                    }
                }
                if has_no_rows {
                    p { class: "text-muted-foreground px-2 py-6 text-center text-[13px]",
                        "The trace fills in as the run makes its first call"
                    }
                }
                if is_filtered_empty {
                    div { class: "flex flex-col items-center gap-2 px-2 py-6 text-center",
                        p { class: "text-muted-foreground text-[13px]",
                            "No call matches these filters"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: clear_filters,
                            "Show every call"
                        }
                    }
                }
            }

            div { class: "flex min-h-7 items-center justify-between gap-2 px-1",
                ZoomControl { is_zoomed, on_reset: reset_zoom }
                if is_filtered {
                    span { class: "text-muted-foreground text-xs tabular-nums", "{shown_count}" }
                }
            }
            LiveRegion { message: message() }
        }
    }
}

fn call_started(id: &str, agent_id: &str, tool: &str, label: &str, input: JsonObject) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        agent_id: Some(agent_id.to_string()),
        tool: tool.to_string(),
        label: label.to_string(),
        input: Some(input),
        status: CallStatus::Running,
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn call_done(id: &str, output: JsonValue) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        output: Some(output),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn agent_state(id: &str, status: AgentStatus) -> RunEvent {
    let patch = RunAgentPatch {
        status: Some(status),
        ..RunAgentPatch::default()
    };
    RunEvent::AgentUpdated {
        id: id.to_string(),
        patch,
    }
}

fn page_failed() -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Failed),
        error: Some(PAGE_ERROR.to_string()),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: "page".to_string(),
        patch,
    }
}

fn with_task(agent: RunAgent, task: &str) -> RunAgent {
    RunAgent {
        task: Some(task.to_string()),
        ..agent
    }
}

fn initial_run() -> RunSnapshot {
    let agents = vec![
        with_task(planner(), "Plan the quarterly review and check the result"),
        with_task(
            researcher(),
            "Gather what Brightmoor charged and lists in Q3",
        ),
        with_task(writer(), "Compare the prices and draft the email"),
    ];
    RunSnapshot {
        id: "brightmoor-trace".to_string(),
        title: RUN_TITLE.to_string(),
        agents,
        ..RunSnapshot::default()
    }
}

fn plan_input() -> JsonObject {
    members_of([
        ("vendor", "Brightmoor Supply".into()),
        ("quarter", "Q3".into()),
    ])
}

fn check_input() -> JsonObject {
    members_of([("invoices", 117.into()), ("overpaid", 1840.2.into())])
}

fn script() -> Vec<RunStep> {
    vec![
        batch(
            500.0,
            vec![
                RunEvent::RunStarted { title: None },
                agent_state("planner", AgentStatus::Running),
            ],
        ),
        batch(
            150.0,
            vec![call_started(
                "plan",
                "planner",
                "plan_review",
                "Split the review into research and writing",
                plan_input(),
            )],
        ),
        batch(
            500.0,
            vec![
                call_done(
                    "plan",
                    JsonValue::object([("steps", 4.into()), ("agents", 2.into())]),
                ),
                agent_state("researcher", AgentStatus::Running),
            ],
        ),
        batch(
            100.0,
            vec![call_started(
                "search",
                "researcher",
                "web_search",
                "Searched the web for Brightmoor prices",
                search_input(),
            )],
        ),
        batch(
            120.0,
            vec![call_started(
                "sheet",
                "researcher",
                "read_sheet",
                "Read the Q3 invoices spreadsheet",
                sheet_input(),
            )],
        ),
        batch(
            1000.0,
            vec![
                call_done("search", search_output()),
                call_started(
                    "page",
                    "researcher",
                    "fetch_page",
                    "Read the Brightmoor pricing page",
                    page_input(),
                ),
            ],
        ),
        batch(350.0, vec![call_done("sheet", sheet_output())]),
        batch(450.0, vec![page_failed()]),
        batch(
            300.0,
            vec![call_started(
                "page-again",
                "researcher",
                "fetch_page",
                "Read the pricing page again",
                page_input(),
            )],
        ),
        batch(
            900.0,
            vec![
                call_done("page-again", page_output()),
                agent_state("researcher", AgentStatus::Done),
            ],
        ),
        batch(100.0, vec![agent_state("writer", AgentStatus::Running)]),
        batch(
            150.0,
            vec![call_started(
                "script",
                "writer",
                "run_script",
                "Compared invoice lines with the price list",
                script_input(),
            )],
        ),
        batch(
            3200.0,
            vec![
                call_done("script", script_output()),
                call_started(
                    "email",
                    "writer",
                    "draft_email",
                    "Drafted the email to Brightmoor accounts",
                    email_input(),
                ),
            ],
        ),
        batch(
            1000.0,
            vec![
                call_done("email", email_output()),
                agent_state("writer", AgentStatus::Done),
            ],
        ),
        batch(
            100.0,
            vec![call_started(
                "check",
                "planner",
                "check_totals",
                "Checked the totals against the invoices",
                check_input(),
            )],
        ),
        batch(
            400.0,
            vec![
                call_done("check", JsonValue::object([("matches", true.into())])),
                agent_state("planner", AgentStatus::Done),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
    ]
}

/// The run takes about nine seconds, so every bar of the demo fits in a
/// window that never moves.
const WINDOW_MS: f64 = 10_000.0;

const LOOP_AFTER_MS: f64 = 3000.0;

fn session_config() -> SessionConfig<RunSnapshot, RunBatch> {
    let first = initial_run();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_batch_at);
    SessionConfig::new(reduce_batch, first, resting, steps, LOOP_AFTER_MS)
}

/// A trace waterfall of a run of three agents: their calls as bars on one
/// time axis, growing while they run, with filters, search, the critical
/// path, zoom by dragging and each row opening on its details.
#[component]
pub fn Run02() -> Element {
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let can_replay = session.is_finished() && !is_autoplaying;
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container flex w-full max-w-[45rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                TraceWaterfall { run: state }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |()| session.restart(),
                }
            }
        }
    }
}
