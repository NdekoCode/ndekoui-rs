use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{SearchIcon, XIcon, ZoomOutIcon};
use ndekoui_gpui::json::{JsonObject, JsonValue};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::{control, html};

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
    fn lane(self) -> Look {
        match self {
            Self::After => Look::new()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_start()
                .pl_1p5(),
            Self::Before => Look::new()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_end()
                .pr_1p5(),
            Self::Inside => Look::new()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_end()
                .pr_1p5(),
        }
    }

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

const fn status_word_of(status: CallStatus) -> &'static str {
    match status {
        CallStatus::Queued => "queued",
        CallStatus::Running => "running",
        CallStatus::Waiting => "waiting on you",
        CallStatus::Done => "done",
        CallStatus::Failed => "failed",
    }
}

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

const fn status_variant_of(status: RunStatus) -> BadgeVariant {
    match status {
        RunStatus::Done => BadgeVariant::Success,
        RunStatus::Failed => BadgeVariant::Destructive,
        _ => BadgeVariant::Secondary,
    }
}

const ORPHAN_SERIES: SeriesSlot = SeriesSlot::One;

const HANDOFF_SLACK_MS: f64 = 30.0;

const MIN_ZOOM_MS: f64 = 200.0;

const MIN_BRUSH_PX: f64 = 8.0;

const LIVE_MARGIN_MS: f64 = 1500.0;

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

const GROW_STEP_MS: u64 = 1000;

const MIN_BAR_PERCENT: f64 = 0.6;

fn grow_look() -> Look {
    Look::new()
        .transition(Moves::SIZE | Moves::MOVE, 1000, Curve::Linear)
        .motion_reduce(|look| look.no_transition())
}

fn glide_look() -> Look {
    Look::new()
        .transition(Moves::SIZE | Moves::MOVE, 300, Curve::InOutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn bar_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .my_auto()
        .h_2p5()
        .rounded(px(3.0))
}

fn row_grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(7.5), Track::Fr(1.0)])
        .at_container(px(512.0), |look| {
            look.grid_columns(&[Track::Rem(10.0), Track::Fr(1.0)])
        })
}

fn time_column_look() -> Look {
    Look::new()
        .left(rems(7.5))
        .at_container(px(512.0), |look| look.left_40())
}

fn row_button_look() -> Look {
    Look::new()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .rounded(theme().radius_md)
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-expanded", |look| {
            look.bg(theme().foreground.opacity(0.03))
        })
}

fn grid_line_look() -> Look {
    Look::new()
        .border_color(theme().foreground.opacity(0.05))
        .hairline_l()
        .absolute()
        .inset_0()
}

fn playhead_look() -> Look {
    Look::new().absolute().inset_0()
}

fn playhead_lane_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .overflow_hidden()
}

fn axis_look() -> Look {
    Look::new()
        .relative()
        .h_7()
        .cursor_crosshair()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn axis_tick_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top_1p5()
        .transition(Moves::MOVE | Moves::OPACITY, 300, Curve::InOutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn tick_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .left_0()
        .top_0()
        .text_size(px(11.0))
        .tabular()
}

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container()
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.p_4())
}

fn section_height_look() -> Look {
    Look::new()
        .min_h(rems(36.5))
        .at_container(px(512.0), |look| look.min_h(rems(34.0)))
}

fn clear_search_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1()
        .top_1_2()
        .flex()
        .size_5()
        .translate_y(relative(-0.5))
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.05))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn duration_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(11.0))
        .whitespace_nowrap()
}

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

fn tick_align_of(left: f64) -> Look {
    if left < 4.0 {
        return Look::new().translate_x(px(0.0));
    }
    if left > 96.0 {
        return Look::new().translate_x(relative(-1.0));
    }
    Look::new().translate_x(relative(-0.5))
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

fn brush_style_of(brush: Option<Brush>) -> Look {
    let Some(brush) = brush else {
        return Look::new();
    };
    let left = f64::min(brush.start_x, brush.current_x);
    let moved = brush.current_x - brush.start_x;
    let width = moved.abs();
    Look::new().left(px(left as f32)).w(px(width as f32))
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

fn share_of(percent: f64) -> f32 {
    let share = percent / 100.0;
    share as f32
}

fn translate_style_of(offset: f64) -> Look {
    Look::new().translate_x(relative(share_of(offset)))
}

fn ring_of(row: &TraceRow) -> Look {
    if row.status == CallStatus::Failed {
        return Look::new().inset_ring(theme().hairline, theme().destructive.opacity(0.5));
    }
    if row.kind == TraceKind::Agent {
        let series = series_color_of(row.series);
        return Look::new().inset_ring(theme().hairline, series.opacity(0.45));
    }
    Look::new()
}

fn fill_look_of(row: &TraceRow) -> Look {
    let series = series_color_of(row.series);
    if row.status == CallStatus::Failed {
        return cn([
            Look::new().bg(theme().destructive.opacity(0.12)),
            Look::new().hatch(hatch_of(theme().destructive, 55.0)),
        ]);
    }
    if row.kind == TraceKind::Agent {
        return Look::new().bg(series.opacity(0.18));
    }
    Look::new().bg(series)
}

fn lead_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    GROW_STEP_MS as f64
}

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

fn bar_place_of(span: BarSpan) -> Look {
    let width = span.end - span.start;
    Look::new()
        .left(relative(share_of(span.start)))
        .w(relative(share_of(width)))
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

fn label_style_of(side: LabelSide, span: BarSpan) -> Look {
    let offset = label_offset_of(side, span);
    translate_style_of(offset)
}

fn bar_motion_of(is_running: bool, is_reframing: bool) -> Look {
    let is_growing = is_running && !is_reframing;
    if is_growing {
        return grow_look();
    }
    glide_look()
}

/// A running bar grows from its start.
fn bar_birth_of(is_running: bool) -> Look {
    if is_running {
        return Look::new().starting(|look| look.w(relative(0.0)));
    }
    Look::new()
}

/// The time of a running bar leaves from the start of the bar.
fn label_birth_of(follows_end: bool, span: BarSpan) -> Look {
    if follows_end {
        let start = share_of(span.start);
        return Look::new().starting(move |look| look.translate_x(relative(start)));
    }
    Look::new()
}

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

fn dim_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.3);
    }
    Look::new().opacity(1.0)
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

fn dot_style_of(row: &TraceRow) -> Look {
    let color = series_color_of(row.series);
    Look::new().bg(color)
}

fn started_label_of(row: &TraceRow, run_start: f64) -> String {
    let offset = row.started_at - run_start;
    let rounded = offset.round();
    tick_label_of(rounded)
}

fn playhead_style_of(now: f64, run_start: f64, time_window: TimeWindow, lead: f64) -> Look {
    let present = f64::max(now, run_start);
    let elapsed = present - run_start;
    let from = share_of(percent_of(elapsed, time_window));
    let ahead = elapsed + lead;
    let to = percent_of(ahead, time_window);
    translate_style_of(to).starting(move |look| look.translate_x(relative(from)))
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

#[track_caller]
fn use_reframing(window: &mut Window, cx: &mut App, time_window: TimeWindow, now: f64) -> bool {
    let reframe = use_hook(window, cx, || CopyValue::new(None::<Reframe>));
    let window_key = window_key_of(&time_window);
    let previous = reframe.peek().clone();
    let next = reframe_of(previous.as_ref(), window_key, now);
    let is_reframing = next.at == Some(now);
    reframe.set(Some(next));
    is_reframing
}

struct Highlighted {
    key: Key,
    text: String,
    query: String,
}

roots!(Highlighted);

impl Highlighted {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            query: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderRoots for Highlighted {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, query, .. } = self;

        let parts = highlight_of(&text, &query);
        let Some((before, found, after)) = parts else {
            return Roots::new().child(text);
        };
        Roots::new()
            .child(before)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().primary.opacity(0.15))
                            .text_color(theme().foreground)
                            .rounded(px(3.0)),
                    )
                    .child(found),
            )
            .child(after)
    }
}

fn guide_style_of(level: usize) -> Look {
    let start = level as f64 * INDENT_PX;
    let left = start + 5.0;
    Look::new().left(px(left as f32))
}

struct IndentGuides {
    key: Key,
    depth: usize,
}

component!(IndentGuides);

impl IndentGuides {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            depth: 0,
        }
    }

    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }
}

impl RenderOnce for IndentGuides {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { depth, .. } = self;

        let width = depth as f64 * INDENT_PX;
        let style = Look::new().w(px(width as f32));
        div()
            .look(cn([
                Look::new().relative().flex_shrink_0().self_stretch(),
                style,
            ]))
            .data("aria-hidden", true)
            .children((0..depth).map(|level| {
                div().id(level).look(cn([
                    Look::new()
                        .bg(theme().border)
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(theme().hairline),
                    guide_style_of(level),
                ]))
            }))
    }
}

struct RowName {
    key: Key,
    row: TraceRow,
    query: String,
}

component!(RowName);

impl RowName {
    #[track_caller]
    pub fn new(row: TraceRow) -> Self {
        Self {
            key: Key::here(),
            row,
            query: String::new(),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for RowName {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { row, query, .. } = self;

        if row.kind == TraceKind::Agent {
            let dot_style = dot_style_of(&row);
            return div()
                .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                .child(div().look(cn([
                    Look::new().size_2().flex_shrink_0().rounded_full(),
                    dot_style,
                ])))
                .child(
                    div()
                        .look(
                            Look::new()
                                .truncate()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .children(
                            Highlighted::new()
                                .text(row.name.clone())
                                .query(query)
                                .roots(window, cx),
                        ),
                )
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .min_w_0()
                    .truncate()
                    .font_family(MONO)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .children(
                Highlighted::new()
                    .text(row.name.clone())
                    .query(query)
                    .roots(window, cx),
            )
            .into_any_element()
    }
}

struct GridLines {
    key: Key,
    ticks: Vec<f64>,
    time_window: TimeWindow,
}

component!(GridLines);

impl GridLines {
    #[track_caller]
    pub fn new(ticks: Vec<f64>, time_window: TimeWindow) -> Self {
        Self {
            key: Key::here(),
            ticks,
            time_window,
        }
    }
}

impl RenderOnce for GridLines {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            ticks, time_window, ..
        } = self;

        let line_look = cn([grid_line_look(), glide_look()]);
        let lines = ticks.iter().map(|tick| {
            let tick_key = number_text(*tick);
            let offset = percent_of(*tick, time_window);
            let style = translate_style_of(offset);
            div()
                .id(tick_key)
                .look(cn([line_look.clone(), style]))
                .data("aria-hidden", true)
        });
        div().look(Look::new().absolute().inset_0()).children(lines)
    }
}

struct TraceBar {
    key: Key,
    row: TraceRow,
    run_start: f64,
    time_window: TimeWindow,
    is_dimmed: bool,
}

component!(TraceBar);

impl TraceBar {
    #[track_caller]
    pub fn new(row: TraceRow, time_window: TimeWindow) -> Self {
        Self {
            key: Key::here(),
            row,
            run_start: 0.0,
            time_window,
            is_dimmed: false,
        }
    }

    pub fn run_start(mut self, run_start: f64) -> Self {
        self.run_start = run_start;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }
}

impl RenderOnce for TraceBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            run_start,
            time_window,
            is_dimmed,
            ..
        } = self;

        let is_running = row.status == CallStatus::Running;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let now = use_live_now(window, cx, GROW_STEP_MS, is_running);
        let time = now();
        let is_reframing = use_reframing(window, cx, time_window, time);
        let lead = lead_of(should_reduce_motion());
        let span = span_of(&row, run_start, time_window, time, lead);
        let side = label_side_of(span);
        let is_after = side == LabelSide::After;
        let follows_end = is_after && is_running;
        let travel = bar_motion_of(is_running, is_reframing);
        let lane_look = cn([
            Look::new()
                .absolute()
                .inset_0()
                .transition(Moves::OPACITY, 300, Curve::Default),
            dim_of(is_dimmed),
        ]);
        let own_bar_look = cn([
            bar_look(),
            fill_look_of(&row),
            ring_of(&row),
            bar_place_of(span),
            bar_birth_of(is_running),
            travel.clone(),
        ]);
        let label_look = cn([side.lane(), label_birth_of(follows_end, span), travel]);
        let label_style = label_style_of(side, span);
        let timespan = row_timespan_of(&row);
        let sides = [side.name()];
        div()
            .look(lane_look)
            .child(div().look(own_bar_look).data("aria-hidden", true))
            .children(sides.into_iter().map(|side_key| {
                div()
                    .id(side_key)
                    .look(cn([label_look.clone(), label_style.clone()]))
                    .child(
                        LiveDuration::new()
                            .look(duration_label_look())
                            .item(timespan)
                            .is_running(is_running),
                    )
            }))
    }
}

struct Playhead {
    key: Key,
    run_start: f64,
    time_window: TimeWindow,
    presence: PresenceRow,
}

component!(Playhead);

impl Playhead {
    #[track_caller]
    pub fn new(time_window: TimeWindow, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            run_start: 0.0,
            time_window,
            presence,
        }
    }

    pub fn run_start(mut self, run_start: f64) -> Self {
        self.run_start = run_start;
        self
    }
}

impl RenderOnce for Playhead {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run_start,
            time_window,
            presence,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let now = use_live_now(window, cx, GROW_STEP_MS, true);
        let lead = lead_of(should_reduce_motion());
        let style = playhead_style_of(now(), run_start, time_window, lead);
        let look = cn([playhead_look(), grow_look()]);
        div()
            .look(cn([Look::new().absolute().inset_0(), presence.look()]))
            .child(
                div().look(cn([look, style])).child(
                    div().look(
                        Look::new()
                            .bg(theme().primary.opacity(0.7))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w_px(),
                    ),
                ),
            )
            .carried(presence)
    }
}

struct DetailMeta {
    key: Key,
    row: TraceRow,
    run_start: f64,
}

component!(DetailMeta);

impl DetailMeta {
    #[track_caller]
    pub fn new(row: TraceRow) -> Self {
        Self {
            key: Key::here(),
            row,
            run_start: 0.0,
        }
    }

    pub fn run_start(mut self, run_start: f64) -> Self {
        self.run_start = run_start;
        self
    }
}

impl RenderOnce for DetailMeta {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, run_start, .. } = self;

        let started_at = started_label_of(&row, run_start);
        let timespan = row_timespan_of(&row);
        let is_running = row.status == CallStatus::Running;
        let has_model = row.model.is_some();
        let model = row.model.unwrap_or_default();
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .grid()
                    .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                    .gap_x_3()
                    .gap_y_0p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(div().child("Agent"))
            .child(
                div()
                    .look(Look::new().text_color(theme().foreground))
                    .child(row.agent_name.clone()),
            )
            .child(div().child("Started"))
            .child(
                div()
                    .look(Look::new().text_color(theme().foreground).tabular())
                    .child(format!("at {started_at}")),
            )
            .child(div().child("Took"))
            .child(
                div()
                    .look(Look::new().text_color(theme().foreground))
                    .child(LiveDuration::new().item(timespan).is_running(is_running)),
            )
            .when(has_model, |parent| {
                parent.child(div().child("Model")).child(
                    div()
                        .look(Look::new().text_color(theme().foreground))
                        .child(model),
                )
            })
    }
}

struct RowDetail {
    key: Key,
    row: TraceRow,
    run_start: f64,
}

component!(RowDetail);

impl RowDetail {
    #[track_caller]
    pub fn new(row: TraceRow) -> Self {
        Self {
            key: Key::here(),
            row,
            run_start: 0.0,
        }
    }

    pub fn run_start(mut self, run_start: f64) -> Self {
        self.run_start = run_start;
        self
    }
}

impl RenderOnce for RowDetail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, run_start, .. } = self;

        let has_input = row.input.is_some();
        let has_output = row.output.is_some();
        let is_failed = row.status == CallStatus::Failed;
        let error = row.error.clone();
        let error_text = error.unwrap_or_default();
        let input = row.input.clone();
        let output = row.output.clone();
        let label = row.label.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .px_2()
                    .pt_1()
                    .pb_3(),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                    .child(label),
            )
            .child(DetailMeta::new(row).run_start(run_start))
            .when(has_input, |parent| {
                parent.child(
                    div()
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mb_1()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Input"),
                        )
                        .child(JsonView::new().value(input)),
                )
            })
            .when(has_output, |parent| {
                parent.child(
                    div()
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mb_1()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Output"),
                        )
                        .child(JsonView::new().value(output)),
                )
            })
            .when(is_failed, |parent| {
                parent.child(
                    div()
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mb_1()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Error"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().destructive.opacity(0.1))
                                        .text_color(theme().destructive_ink)
                                        .rounded(theme().radius_lg)
                                        .p_2p5()
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(relative(1.625)),
                                )
                                .child(error_text),
                        ),
                )
            })
    }
}

type RowButtons = Signal<HashMap<String, FocusHandle>>;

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
        control::focus(&button);
    });
}

struct TraceRowItem {
    key: Key,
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
    on_key_down: EventHandler<(KeyDownEvent, String)>,
}

component!(TraceRowItem);

impl TraceRowItem {
    #[track_caller]
    pub fn new(
        row: TraceRow,
        presence: PresenceRow,
        motion: PresenceMotion,
        time_window: TimeWindow,
        ticks: Vec<f64>,
        buttons: RowButtons,
    ) -> Self {
        Self {
            key: Key::here(),
            row,
            presence,
            motion,
            run_start: 0.0,
            time_window,
            ticks,
            query: String::new(),
            is_open: false,
            is_dimmed: false,
            tab_index: "",
            buttons,
            on_toggle: Callback::new(|_| {}),
            on_focus_row: Callback::new(|_| {}),
            on_key_down: Callback::new(|_| {}),
        }
    }

    pub fn run_start(mut self, run_start: f64) -> Self {
        self.run_start = run_start;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn tab_index(mut self, tab_index: &'static str) -> Self {
        self.tab_index = tab_index;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_focus_row(mut self, on_focus_row: impl Fn(String) + 'static) -> Self {
        self.on_focus_row = Callback::new(on_focus_row);
        self
    }

    pub fn on_key_down(mut self, on_key_down: impl Fn((KeyDownEvent, String)) + 'static) -> Self {
        self.on_key_down = Callback::new(on_key_down);
        self
    }
}

impl RenderOnce for TraceRowItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            presence,
            motion,
            run_start,
            time_window,
            ticks,
            query,
            is_open,
            is_dimmed,
            tab_index,
            buttons,
            on_toggle,
            on_focus_row,
            on_key_down,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let detail_id = format!("trace-detail-{}", row.id);
        let status_word = status_word_of(row.status);
        let button_look = cn([row_grid_look(), row_button_look()]);
        let mount_id = row.id.clone();
        let click_id = row.id.clone();
        let focus_id = row.id.clone();
        let key_id = row.id.clone();
        let label = row.label.clone();
        let depth = row.depth;
        let register = move |event: FocusHandle| {
            let registry = buttons;
            registry.write().insert(mount_id.clone(), event);
        };
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .child(
                        html::button()
                            .look(button_look)
                            .on_mounted(register)
                            .tabindex((html::number(tab_index)) as i32)
                            .aria_expanded(is_open)
                            .on_click(move |_| on_toggle.call(click_id.clone()))
                            .on_focus(move |_| on_focus_row.call(focus_id.clone()))
                            .on_key_down(move |event: KeyDownEvent| {
                                on_key_down.call((event, key_id.clone()))
                            })
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_full()
                                            .min_w_0()
                                            .items_center()
                                            .gap_1()
                                            .pl_2()
                                            .pr_2(),
                                    )
                                    .child(IndentGuides::new().depth(depth))
                                    .child(RowName::new(row.clone()).query(query))
                                    .child(
                                        div()
                                            .look(Look::new().sr_only())
                                            .child(format!(", {label}, {status_word}")),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().relative().h_full().min_w_0().overflow_hidden(),
                                    )
                                    .child(GridLines::new(ticks, time_window))
                                    .child(
                                        TraceBar::new(row.clone(), time_window)
                                            .run_start(run_start)
                                            .is_dimmed(is_dimmed),
                                    ),
                            ),
                    )
                    .child(
                        Fold::new()
                            .open(is_open)
                            .id(detail_id)
                            .child(RowDetail::new(row).run_start(run_start)),
                    ),
            )
            .carried(presence)
    }
}

struct TimeAxis {
    key: Key,
    ticks: Vec<f64>,
    time_window: TimeWindow,
    horizon: f64,
    is_zoomed: bool,
    on_zoom: EventHandler<(Option<TimeWindow>, String)>,
}

component!(TimeAxis);

impl TimeAxis {
    #[track_caller]
    pub fn new(ticks: Vec<f64>, time_window: TimeWindow) -> Self {
        Self {
            key: Key::here(),
            ticks,
            time_window,
            horizon: 0.0,
            is_zoomed: false,
            on_zoom: Callback::new(|_| {}),
        }
    }

    pub fn horizon(mut self, horizon: f64) -> Self {
        self.horizon = horizon;
        self
    }

    pub fn is_zoomed(mut self, is_zoomed: bool) -> Self {
        self.is_zoomed = is_zoomed;
        self
    }

    pub fn on_zoom(mut self, on_zoom: impl Fn((Option<TimeWindow>, String)) + 'static) -> Self {
        self.on_zoom = Callback::new(on_zoom);
        self
    }
}

impl RenderOnce for TimeAxis {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            ticks,
            time_window,
            horizon,
            is_zoomed,
            on_zoom,
            ..
        } = self;

        let brush = use_signal(window, cx, || None::<Brush>);
        let zoom_to = {
            let on_zoom = on_zoom.clone();
            move |next: TimeWindow| {
                let message = zoom_message_of(next);
                on_zoom.call((Some(next), message));
            }
        };
        let pointer = use_pointer_area(window, cx);
        let end_brush = {
            let zoom_to = zoom_to.clone();
            move |width: f64| {
                let Some(current) = *brush.peek() else {
                    return;
                };
                brush.set(None);
                let moved = current.current_x - current.start_x;
                let dragged_px = moved.abs();
                if dragged_px < MIN_BRUSH_PX {
                    return;
                }
                let next = window_from_brush(current, width, time_window, horizon);
                zoom_to(next);
            }
        };
        let follow_brush = move |step: PointerStep, spot: PointerSpot| {
            let width = spot.width();
            let x = spot.x().clamp(0.0, width);
            match step {
                PointerStep::Press => brush.set(Some(Brush {
                    start_x: x,
                    current_x: x,
                })),
                PointerStep::Drag => {
                    let current = *brush.peek();
                    brush.set(current.map(|current| Brush {
                        current_x: x,
                        ..current
                    }));
                }
                PointerStep::Release => end_brush(width),
                PointerStep::Hover | PointerStep::Leave => {}
            }
        };
        let zoom_from_keys = {
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let is_zoom_in = key == "+" || key == "=";
                if is_zoom_in {
                    prevent_default();
                    let next = zoomed_in(time_window, horizon);
                    zoom_to(next);
                    return;
                }
                if key == "-" {
                    prevent_default();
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
                    prevent_default();
                    let direction = pan_direction_of(&key);
                    let next = panned(time_window, direction, horizon);
                    zoom_to(next);
                    return;
                }
                let is_reset = key == "0" || key == "Escape";
                if is_reset && is_zoomed {
                    prevent_default();
                    on_zoom.call((None, ZOOM_RESET.to_string()));
                }
            }
        };
        let marks = ticks.iter().map(|tick| {
            let tick_key = number_text(*tick);
            let offset = percent_of(*tick, time_window);
            let style = translate_style_of(offset);
            let label_look = cn([tick_label_look(), tick_align_of(offset)]);
            let label = tick_label_of(*tick);
            div()
                .id(tick_key)
                .look(cn([axis_tick_look(), style]))
                .child(div().look(label_look).child(label))
                .into_any_element()
        });
        let shown_brush = brush();
        let has_brush = shown_brush.is_some();
        let brush_style = brush_style_of(shown_brush);
        html::tag()
            .look(axis_look())
            .tabindex(0)
            .role(Role::Group)
            .aria_label(
                "Time axis. Drag across it to zoom, or press plus and minus. Arrows move the zoomed range.",
            )
            .on_key_down(zoom_from_keys)
            .child(pointer.layer(follow_brush))
            .children(marks)
            .when(
                has_brush,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    cn([
                                        Look::new()
                                            .bg(theme().primary.opacity(0.1))
                                            .border_color(theme().primary.opacity(0.5))
                                            .hairline_x()
                                            .absolute()
                                            .top_0()
                                            .bottom_0(),
                                        brush_style,
                                    ]),
                                )
                                .data("aria-hidden", true),
                        )
                },
            )
    }
}

struct ZoomControl {
    key: Key,
    is_zoomed: bool,
    on_reset: EventHandler<()>,
}

component!(ZoomControl);

impl ZoomControl {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_zoomed: false,
            on_reset: Callback::new(|_| {}),
        }
    }

    pub fn is_zoomed(mut self, is_zoomed: bool) -> Self {
        self.is_zoomed = is_zoomed;
        self
    }

    pub fn on_reset(mut self, on_reset: impl Fn(()) + 'static) -> Self {
        self.on_reset = Callback::new(on_reset);
        self
    }
}

impl RenderOnce for ZoomControl {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_zoomed,
            on_reset,
            ..
        } = self;

        let swap_key = is_zoomed.to_string();
        let is_whole = !is_zoomed;
        Swap::new()
            .look(Look::new().h_7())
            .swap_key(swap_key)
            .content(move || {
                Roots::new()
                    .when(is_zoomed, |parent| {
                        parent.child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let on_reset = on_reset.clone();
                                    move |_: ClickEvent| on_reset.call(())
                                })
                                .child(ZoomOutIcon::new())
                                .child("Reset zoom"),
                        )
                    })
                    .when(is_whole, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Drag across the time axis to zoom"),
                        )
                    })
            })
    }
}

#[track_caller]
fn use_has_outlasted(
    window: &mut Window,
    cx: &mut App,
    started_at: Option<f64>,
    is_running: bool,
) -> bool {
    let timeouts = use_timeouts(window, cx);
    let outlasted_start = use_signal(window, cx, || None::<f64>);
    use_reactive_effect(
        window,
        cx,
        (started_at, is_running),
        move |(started_at, is_running)| {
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
                let outlasted = outlasted_start;
                outlasted.set(Some(start));
            };
            timeouts.schedule(outlast, delay as u64);
        },
    );
    let outlasted = outlasted_start();
    let has_outlasted = outlasted.is_some();
    let is_this_run = outlasted == started_at;
    has_outlasted && is_this_run
}

struct TraceWaterfall {
    key: Key,
    run: RunSnapshot,
}

component!(TraceWaterfall);

impl TraceWaterfall {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for TraceWaterfall {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        let filter = use_signal(window, cx, || Filter::All);
        let query = use_signal(window, cx, String::new);
        let is_critical_shown = use_signal(window, cx, || false);
        let zoom = use_signal(window, cx, || None::<TimeWindow>);
        let open_ids = use_signal(window, cx, Vec::<String>::new);
        let active_id = use_signal(window, cx, || None::<String>);
        let message = use_signal(window, cx, String::new);
        let buttons: RowButtons = use_signal(window, cx, HashMap::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let status = run.status;
        let is_running = status == RunStatus::Running;
        let has_outlasted = use_has_outlasted(window, cx, run.started_at, is_running);
        let picked = filter();
        let is_critical = is_critical_shown();
        let is_slow_filter = picked == Filter::Slow;
        let watches_rows = is_slow_filter || is_critical;
        let needs_clock = has_outlasted || watches_rows;
        let is_ticking = is_running && needs_clock;
        let now = use_live_now(window, cx, 1000, is_ticking);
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
        let playheads = use_presence_list(
            window,
            cx,
            &playhead_windows,
            window_key_of,
            PresenceMode::Sync,
        );
        let list = use_presence_list(
            window,
            cx,
            &visible_rows,
            |row: &TraceRow| row.id.clone(),
            PresenceMode::Sync,
        );
        let toggle_row = use_callback(window, cx, move |row_id: String| {
            open_ids.with_mut(|ids| toggle_id(ids, row_id));
        });
        let focus_on = use_callback(window, cx, move |row_id: String| {
            active_id.set(Some(row_id))
        });
        let keyed_ids = visible_ids.clone();
        let move_from_keys = use_callback(window, cx, {
            let buttons = buttons.clone();
            move |(event, row_id): (KeyDownEvent, String)| {
                let key = html::key_of(&event).to_string();
                let index = index_in(&keyed_ids, &row_id);
                if key == "ArrowDown" {
                    prevent_default();
                    let next = id_at(&keyed_ids, index + 1);
                    focus_row(buttons, next);
                    return;
                }
                if key == "ArrowUp" {
                    prevent_default();
                    let previous = id_at(&keyed_ids, index - 1);
                    focus_row(buttons, previous);
                    return;
                }
                if key == "Home" {
                    prevent_default();
                    focus_row(buttons, keyed_ids.first());
                    return;
                }
                if key == "End" {
                    prevent_default();
                    focus_row(buttons, keyed_ids.last());
                    return;
                }
                let is_open = open_ids.peek().contains(&row_id);
                let is_escape = key == "Escape";
                if is_escape && is_open {
                    prevent_default();
                    open_ids.with_mut(|open| open.retain(|id| *id != row_id));
                }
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
        let clear_query_from_keys = move |event: KeyDownEvent| {
            let key = html::key_of(&event).to_string();
            let is_escape = key == "Escape";
            let has_text = !query.peek().is_empty();
            if is_escape && has_text {
                prevent_default();
                query.set(String::new());
            }
        };
        let clear_filters = move |_: ClickEvent| {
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
        let change_zoom = use_callback(
            window,
            cx,
            move |(next, zoom_message): (Option<TimeWindow>, String)| {
                zoom.set(next);
                message.set(zoom_message);
            },
        );
        let reset_zoom = {
            let change_zoom = change_zoom.clone();
            move |()| change_zoom.call((None, ZOOM_RESET.to_string()))
        };
        let playhead_items = playheads.rows().into_iter().map(|item| {
            Playhead::new(item.item, item.presence)
                .key(item.key.clone())
                .run_start(run_start)
                .into_any_element()
        });
        let open = open_ids();
        let row_items = list.rows().into_iter().map(|item| {
            let row_id = item.item.id.clone();
            let is_open = open.contains(&row_id);
            let is_dimmed = is_dimmed_in(critical_ids.as_ref(), &row_id);
            let is_tabbable = tabbable_id.as_deref() == Some(row_id.as_str());
            let tab_index = tab_index_of(is_tabbable);
            TraceRowItem::new(
                item.item,
                item.presence,
                row_motion,
                time_window,
                ticks.clone(),
                buttons,
            )
            .key(item.key.clone())
            .run_start(run_start)
            .query(needle.clone())
            .is_open(is_open)
            .is_dimmed(is_dimmed)
            .tab_index(tab_index)
            .on_toggle({
                let toggle_row = toggle_row.clone();
                move |event| toggle_row.call(event)
            })
            .on_focus_row({
                let focus_on = focus_on.clone();
                move |event| focus_on.call(event)
            })
            .on_key_down({
                let move_from_keys = move_from_keys.clone();
                move |event| move_from_keys.call(event)
            })
            .into_any_element()
        });
        div()
            .look(cn([section_look(), section_height_look()]))
            .role(Role::Region)
            .aria_label(format!("Trace of {}", run.title))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(run.title.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(div().child(call_count))
                                    .when(has_started, |parent| {
                                        parent.child(
                                            LiveDuration::new()
                                                .item(run_span)
                                                .is_running(is_running),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        Badge::new().variant(status_variant).child(
                            Swap::new()
                                .swap_key(status.name())
                                .content(move || status_label),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Segments::new()
                            .value(picked.value())
                            .segments(filter_segments())
                            .on_value_change(change_filter)
                            .label("Show calls"),
                    )
                    .child(
                        Toggle::new()
                            .look(
                                Look::new()
                                    .h_7()
                                    .rounded(theme().radius_lg)
                                    .px_2p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .size(ToggleSize::Sm)
                            .variant(ToggleVariant::Outline)
                            .pressed(is_critical)
                            .on_pressed_change(toggle_critical)
                            .child("Critical path"),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().min_w_40().flex_1())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .left_2()
                                        .top_1_2()
                                        .size_3p5()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_7().pr_7())
                                    .size(ControlSize::Sm)
                                    .value(needle.clone())
                                    .on_value_change(move |value: String| query.set(value))
                                    .on_key_down(clear_query_from_keys)
                                    .r#type("search")
                                    .placeholder("Search calls")
                                    .aria_label("Search calls"),
                            )
                            .when(has_query, |parent| {
                                parent.child(
                                    html::button()
                                        .look(clear_search_look())
                                        .aria_label("Clear the search")
                                        .on_click(move |_| query.set(String::new()))
                                        .child(XIcon::new().look(Look::new().size_3())),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_1().flex_col())
                    .child(
                        div()
                            .look(cn([row_grid_look(), Look::new().items_center()]))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .pl_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Call"),
                            )
                            .child(
                                TimeAxis::new(ticks.clone(), time_window)
                                    .horizon(horizon)
                                    .is_zoomed(is_zoomed)
                                    .on_zoom(move |event| change_zoom.call(event)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                div()
                                    .look(cn([playhead_lane_look(), time_column_look()]))
                                    .data("aria-hidden", true)
                                    .children(playhead_items),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .aria_label("Calls on the time axis")
                                    .children(row_items),
                            ),
                    )
                    .when(has_no_rows, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_2()
                                        .py_6()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("The trace fills in as the run makes its first call"),
                        )
                    })
                    .when(is_filtered_empty, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_2()
                                        .px_2()
                                        .py_6()
                                        .text_center(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("No call matches these filters"),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click(clear_filters)
                                        .child("Show every call"),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_1(),
                    )
                    .child(ZoomControl::new().is_zoomed(is_zoomed).on_reset(reset_zoom))
                    .when(is_filtered, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(shown_count),
                        )
                    }),
            )
            .child(LiveRegion::new().message(message()))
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

const WINDOW_MS: f64 = 10_000.0;

const LOOP_AFTER_MS: f64 = 3000.0;

fn session_config() -> SessionConfig<RunSnapshot, RunBatch> {
    let first = initial_run();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_batch_at);
    SessionConfig::new(reduce_batch, first, resting, steps, LOOP_AFTER_MS)
}

pub struct Run02 {
    key: Key,
}

component!(Run02);
ndekoui_gpui::default_new!(Run02);

#[allow(dead_code)]
impl Run02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let can_replay = session.is_finished() && !is_autoplaying;
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .container()
                    .flex()
                    .w_full()
                    .max_w(rems(45.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new()
                    .is_active(session.is_in_view())
                    .child(TraceWaterfall::new(state)),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay(move |()| session.restart()),
                    ),
            )
            .child(session.probe())
            .child(kept.probe())
    }
}
