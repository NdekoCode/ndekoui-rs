use std::collections::{HashMap, HashSet};

use gpui::Role;
use ndekoui_gpui::motion::{
    CubicBezier, MeasuredSize, PresenceMode, PresenceMotion, PresenceRow, Spring, Target,
    Transition, use_measured_size, use_moving_look, use_presence_list, use_row_presence,
};
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::{
    AgentStatus as AgentState, CallStatus, RunAgent, RunAgentPatch, RunEvent, RunOutcome,
    RunSnapshot, RunStatus, SeriesSlot, ToolCall, ToolCallPatch, series_color_of,
};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::{INSTANT, SLOW_SPRING, slow_spring_of};
use crate::components::lib::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, reduce_batch, resting_of,
};
use crate::components::lib::words::noun_of;
use crate::components::ui::call_status::{CallStatusMark, call_status_word_of};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::agent_status::{AgentStatus, pulsing_ids_of, status_word_of};
use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::{RUN_TITLE, coder, planner, researcher, writer};
use super::parts::tool_tile::{ToolTile, ToolTileSize};

const STAGE_HEIGHT_PX: f64 = 320.0;

const PAD_X: f64 = 30.0;

const PAD_TOP: f64 = 24.0;

const PAD_BOTTOM: f64 = 36.0;

const AGENT_PX: f64 = 32.0;

const TOOL_PX: f64 = 28.0;

const INNER_RING: f64 = 0.4;

const RECENT_CALLS: usize = 3;

const LOOP_AFTER_MS: f64 = 3000.0;

const SPRING_SCALE: f64 = 100.0;

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const QUICK_EXIT: Transition = Transition::tween(0.14, EASE_OUT);

fn edge_draw_look() -> Look {
    Look::new()
        .transition(Moves::SIZE, 500, Curve::OutStrong)
        .stroke_dash(&[1.0])
        .stroke_offset(0.0)
        .starting(|look| look.stroke_offset(1.0))
}

fn hop_across_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .using(|look, vars| look.translate_x(vars.px("hop-to")))
        .transition(Moves::MOVE, 700, Curve::Default)
        .starting(|look| look.using(|look, vars| look.translate_x(vars.px("hop-from"))))
}

fn hop_down_look() -> Look {
    Look::new()
        .block()
        .using(|look, vars| look.translate_y(vars.px("hop-to")))
        .transition(Moves::MOVE, 700, Curve::Default)
        .starting(|look| look.using(|look, vars| look.translate_y(vars.px("hop-from"))))
}

fn hop_dot_look() -> Look {
    Look::new()
        .block()
        .size_1p5()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .transition_delay(500)
        .starting(|look| look.opacity(1.0))
}

const SMOOTH_STEP: Curve = Curve::Bezier(0.3333, 0.0, 0.6667, 1.0);

const HALFWAY_HANDLES: Curve = Curve::Bezier(0.3333, 0.5, 0.6667, 0.5);

fn node_trigger_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .cursor_pointer()
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn agent_tag_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_full()
        .left_1_2()
        .mt_1()
        .translate_x(relative(-0.5))
        .text_size(px(11.0))
        .whitespace_nowrap()
}

const GROW_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.9),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.9),
        ..Target::NONE
    },
    transition: SLOW_SPRING,
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

const FADE_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.9),
        ..Target::NONE
    },
    transition: INSTANT,
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

const EDGE_MOTION: PresenceMotion = PresenceMotion {
    initial: Target::NONE,
    animate: Target::NONE,
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: QUICK_EXIT,
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GraphLayout {
    Tree,
    Flow,
    Hub,
}

impl GraphLayout {
    fn value(self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::Flow => "flow",
            Self::Hub => "hub",
        }
    }
}

fn layout_of_value(value: &str) -> GraphLayout {
    match value {
        "flow" => GraphLayout::Flow,
        "hub" => GraphLayout::Hub,
        _ => GraphLayout::Tree,
    }
}

fn layout_segments() -> Vec<Segment> {
    vec![
        Segment::new("tree", "Tree"),
        Segment::new("flow", "Flow"),
        Segment::new("hub", "Hub"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodeKind {
    Agent,
    Tool,
}

#[derive(Clone, Debug, PartialEq)]
struct GraphNode {
    id: String,
    kind: NodeKind,
    parent_id: Option<String>,
    label: String,
    series: SeriesSlot,
    agent: Option<RunAgent>,
    owner: Option<RunAgent>,
    calls: Vec<ToolCall>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    depth: usize,
    slot: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Plan {
    placements: HashMap<String, Placement>,
    leaf_count: usize,
    max_depth: usize,
}

type EdgeShape = [f64; 8];

#[derive(Clone, Debug, PartialEq)]
struct Edge {
    id: String,
    shape: EdgeShape,
    series: SeriesSlot,
}

#[derive(Clone, Debug, PartialEq)]
struct Hop {
    key: String,
    from: Point,
    to: Point,
    series: SeriesSlot,
}

#[derive(Clone, Copy)]
struct HopEasing {
    across: Curve,
    down: Curve,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct ExpectedGraph {
    agents: Vec<RunAgent>,
    calls: Vec<ToolCall>,
}

fn is_known_parent(agent: &RunAgent, ids: &HashSet<&str>) -> bool {
    let Some(parent_id) = agent.parent_id.as_deref() else {
        return false;
    };
    ids.contains(parent_id)
}

fn parent_id_of(agent: &RunAgent, ids: &HashSet<&str>) -> Option<String> {
    if is_known_parent(agent, ids) {
        return agent.parent_id.clone();
    }
    None
}

fn is_call_of(call: &ToolCall, agent_id: &str) -> bool {
    call.agent_id.as_deref() == Some(agent_id)
}

fn calls_of(calls: &[ToolCall], agent_id: &str) -> Vec<ToolCall> {
    let own = calls.iter().filter(|call| is_call_of(call, agent_id));
    own.cloned().collect()
}

fn agent_node_of(agent: &RunAgent, calls: &[ToolCall], ids: &HashSet<&str>) -> GraphNode {
    GraphNode {
        id: agent.id.clone(),
        kind: NodeKind::Agent,
        parent_id: parent_id_of(agent, ids),
        label: agent.name.clone(),
        series: agent.series,
        agent: Some(agent.clone()),
        owner: None,
        calls: calls_of(calls, &agent.id),
    }
}

fn tool_node_of(id: String, owner: &RunAgent, call: &ToolCall) -> GraphNode {
    GraphNode {
        id,
        kind: NodeKind::Tool,
        parent_id: Some(owner.id.clone()),
        label: call.tool.clone(),
        series: owner.series,
        agent: None,
        owner: Some(owner.clone()),
        calls: vec![call.clone()],
    }
}

fn nodes_of(agents: &[RunAgent], calls: &[ToolCall]) -> Vec<GraphNode> {
    let ids: HashSet<&str> = agents.iter().map(|agent| agent.id.as_str()).collect();
    let mut nodes = Vec::new();
    for agent in agents {
        let node = agent_node_of(agent, calls, &ids);
        nodes.push(node);
    }
    for call in calls {
        let owner = agents.iter().find(|agent| is_call_of(call, &agent.id));
        let Some(owner) = owner else {
            continue;
        };
        let id = format!("{}:{}", owner.id, call.tool);
        let existing = nodes.iter_mut().find(|node| node.id == id);
        if let Some(existing) = existing {
            existing.calls.push(call.clone());
            continue;
        }
        let node = tool_node_of(id, owner, call);
        nodes.push(node);
    }
    nodes
}

fn is_child_of(node: &GraphNode, parent_id: &str) -> bool {
    node.parent_id.as_deref() == Some(parent_id)
}

fn place(plan: &mut Plan, nodes: &[GraphNode], node: &GraphNode, depth: usize) -> f64 {
    plan.max_depth = plan.max_depth.max(depth);
    let children: Vec<&GraphNode> = nodes
        .iter()
        .filter(|child| is_child_of(child, &node.id))
        .collect();
    if children.is_empty() {
        let leaves_before = plan.leaf_count as f64;
        let slot = leaves_before + 0.5;
        plan.leaf_count += 1;
        let placement = Placement { depth, slot };
        plan.placements.insert(node.id.clone(), placement);
        return slot;
    }
    let mut child_slots = Vec::new();
    for child in children {
        let child_slot = place(plan, nodes, child, depth + 1);
        child_slots.push(child_slot);
    }
    let first = child_slots[0];
    let last_index = child_slots.len() - 1;
    let last = child_slots[last_index];
    let sum = first + last;
    let slot = sum / 2.0;
    let placement = Placement { depth, slot };
    plan.placements.insert(node.id.clone(), placement);
    slot
}

fn plan_of(nodes: &[GraphNode]) -> Plan {
    let mut plan = Plan::default();
    let roots = nodes.iter().filter(|node| node.parent_id.is_none());
    for root in roots {
        place(&mut plan, nodes, root, 0);
    }
    plan
}

fn depth_share_of(depth: usize, max_depth: usize) -> f64 {
    if max_depth == 0 {
        return 0.5;
    }
    depth as f64 / max_depth as f64
}

fn ring_of(depth: usize, max_depth: usize) -> f64 {
    if depth == 0 {
        return 0.0;
    }
    let rings_beyond_first = max_depth as f64 - 1.0;
    let outer_rings = rings_beyond_first.max(1.0);
    let ring_index = depth as f64 - 1.0;
    let step = ring_index / outer_rings;
    let spread = 1.0 - INNER_RING;
    let reach = spread * step;
    INNER_RING + reach
}

fn point_of(layout: GraphLayout, placement: Placement, plan: &Plan, size: MeasuredSize) -> Point {
    let leaf_slots = plan.leaf_count.max(1);
    let slots = leaf_slots as f64;
    let across = placement.slot / slots;
    let deep = depth_share_of(placement.depth, plan.max_depth);
    let inner_width = size.width - PAD_X * 2.0;
    let inner_height = size.height - PAD_TOP - PAD_BOTTOM;
    if layout == GraphLayout::Tree {
        let x = PAD_X + across * inner_width;
        let y = PAD_TOP + deep * inner_height;
        return Point { x, y };
    }
    if layout == GraphLayout::Flow {
        let x = PAD_X + deep * inner_width;
        let y = PAD_TOP + across * inner_height;
        return Point { x, y };
    }
    let center_x = size.width / 2.0;
    let center_y = PAD_TOP + inner_height / 2.0;
    let short_side = inner_width.min(inner_height);
    let outer_radius = short_side / 2.0;
    let ring = ring_of(placement.depth, plan.max_depth);
    let radius = outer_radius * ring;
    let turn = across * std::f64::consts::TAU;
    let angle = turn - std::f64::consts::FRAC_PI_2;
    let offset_x = radius * angle.cos();
    let offset_y = radius * angle.sin();
    Point {
        x: center_x + offset_x,
        y: center_y + offset_y,
    }
}

fn round(value: f64) -> f64 {
    let scaled = value * 10.0;
    let tenths = scaled.round();
    tenths / 10.0
}

fn between(from: f64, to: f64, share: f64) -> f64 {
    let distance = to - from;
    let offset = distance * share;
    round(from + offset)
}

fn edge_shape_of(layout: GraphLayout, from: Point, to: Point) -> EdgeShape {
    let from_x = round(from.x);
    let from_y = round(from.y);
    let to_x = round(to.x);
    let to_y = round(to.y);
    if layout == GraphLayout::Tree {
        let middle_y = between(from_y, to_y, 1.0 / 2.0);
        return [from_x, from_y, from_x, middle_y, to_x, middle_y, to_x, to_y];
    }
    if layout == GraphLayout::Flow {
        let middle_x = between(from_x, to_x, 1.0 / 2.0);
        return [from_x, from_y, middle_x, from_y, middle_x, to_y, to_x, to_y];
    }
    let first_x = between(from_x, to_x, 1.0 / 3.0);
    let first_y = between(from_y, to_y, 1.0 / 3.0);
    let second_x = between(from_x, to_x, 2.0 / 3.0);
    let second_y = between(from_y, to_y, 2.0 / 3.0);
    [
        from_x, from_y, first_x, first_y, second_x, second_y, to_x, to_y,
    ]
}

fn path_of(shape: &EdgeShape) -> String {
    let [
        from_x,
        from_y,
        first_x,
        first_y,
        second_x,
        second_y,
        to_x,
        to_y,
    ] = *shape;
    format!("M {from_x} {from_y} C {first_x} {first_y}, {second_x} {second_y}, {to_x} {to_y}")
}

fn mixed_shape(from: &EdgeShape, to: &EdgeShape, share: f64) -> EdgeShape {
    let mut mixed = *from;
    for (index, value) in mixed.iter_mut().enumerate() {
        let span = to[index] - from[index];
        *value += span * share;
    }
    mixed
}

fn call_status_of_agent(status: AgentState) -> CallStatus {
    match status {
        AgentState::Idle => CallStatus::Queued,
        AgentState::Running => CallStatus::Running,
        AgentState::Waiting => CallStatus::Waiting,
        AgentState::Done => CallStatus::Done,
        AgentState::Failed => CallStatus::Failed,
    }
}

fn node_status_of(node: &GraphNode) -> CallStatus {
    if let Some(agent) = &node.agent {
        return call_status_of_agent(agent.status);
    }
    let latest = node.calls.last();
    latest.map_or(CallStatus::Queued, |call| call.status)
}

fn is_busy(node: &GraphNode) -> bool {
    let status = node_status_of(node);
    status == CallStatus::Running
}

fn node_label_of(node: &GraphNode, nodes: &[GraphNode]) -> String {
    let parent = nodes
        .iter()
        .find(|candidate| node.parent_id.as_deref() == Some(candidate.id.as_str()));
    let status = node_status_of(node);
    let word = call_status_word_of(status);
    let call_count = node.calls.len();
    let noun = noun_of(call_count, "call", None);
    let calls = format!("{call_count} {noun}");
    let label = &node.label;
    if node.kind == NodeKind::Tool {
        let parent_label = parent.map_or("an agent", |parent| parent.label.as_str());
        return format!("{label}, a tool of {parent_label}, {calls}, {word}");
    }
    if let Some(parent) = parent {
        return format!("{label}, started by {}, {word}", parent.label);
    }
    format!("{label}, the lead, {word}")
}

fn node_size_of(kind: NodeKind) -> f64 {
    if kind == NodeKind::Agent {
        return AGENT_PX;
    }
    TOOL_PX
}

fn grow_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_MOTION;
    }
    GROW_MOTION
}

fn edge_draw_of(edge_id: &str, first_node_ids: &HashSet<String>) -> Option<Look> {
    let was_there_at_first = first_node_ids.contains(edge_id);
    if was_there_at_first {
        return None;
    }
    Some(edge_draw_look())
}

fn hop_easing_of(layout: GraphLayout) -> HopEasing {
    match layout {
        GraphLayout::Tree => HopEasing {
            across: SMOOTH_STEP,
            down: HALFWAY_HANDLES,
        },
        GraphLayout::Flow => HopEasing {
            across: HALFWAY_HANDLES,
            down: SMOOTH_STEP,
        },
        GraphLayout::Hub => HopEasing {
            across: Curve::Linear,
            down: Curve::Linear,
        },
    }
}

fn hop_style_of(from: f64, to: f64, easing: Curve) -> Look {
    let from_px = round(from);
    let to_px = round(to);
    Look::new()
        .var("hop-from", px(from_px as f32))
        .var("hop-to", px(to_px as f32))
        .transition_curve(easing)
}

fn hop_key_of(call: &ToolCall) -> String {
    let started_at = call.started_at.unwrap_or(0.0);
    format!("{}-{started_at}", call.id)
}

fn hops_of(
    calls: &[ToolCall],
    agents: &[RunAgent],
    points: &HashMap<String, Point>,
    seen_keys: &HashSet<String>,
) -> Vec<Hop> {
    let mut hops = Vec::new();
    for call in calls {
        let is_running = call.status == CallStatus::Running;
        if !is_running {
            continue;
        }
        let key = hop_key_of(call);
        let agent_id = call.agent_id.clone();
        let owner_id = agent_id.unwrap_or_default();
        let owner = agents.iter().find(|agent| agent.id == owner_id);
        let tool_id = format!("{owner_id}:{}", call.tool);
        let from = points.get(&owner_id);
        let to = points.get(&tool_id);
        let is_seen = seen_keys.contains(&key);
        if is_seen {
            continue;
        }
        let Some(owner) = owner else {
            continue;
        };
        let (Some(from), Some(to)) = (from, to) else {
            continue;
        };
        hops.push(Hop {
            key,
            from: *from,
            to: *to,
            series: owner.series,
        });
    }
    hops
}

fn agent_id_of(agent: &RunAgent) -> &str {
    &agent.id
}

fn call_id_of(call: &ToolCall) -> &str {
    &call.id
}

fn merged_by_id<T: Clone>(planned: &[T], present: &[T], id_of: fn(&T) -> &str) -> Vec<T> {
    let known: HashSet<&str> = planned.iter().map(id_of).collect();
    let mut merged = planned.to_vec();
    for item in present {
        let id = id_of(item);
        if !known.contains(id) {
            merged.push(item.clone());
        }
    }
    merged
}

fn edges_of(
    nodes: &[GraphNode],
    points: &HashMap<String, Point>,
    layout: GraphLayout,
) -> Vec<Edge> {
    let mut edges = Vec::new();
    for node in nodes {
        let given_parent = node.parent_id.clone();
        let parent_id = given_parent.unwrap_or_default();
        let from = points.get(&parent_id);
        let to = points.get(&node.id);
        let (Some(from), Some(to)) = (from, to) else {
            continue;
        };
        let parent = nodes.iter().find(|candidate| candidate.id == parent_id);
        let series = parent.map_or(node.series, |parent| parent.series);
        let shape = edge_shape_of(layout, *from, *to);
        edges.push(Edge {
            id: node.id.clone(),
            shape,
            series,
        });
    }
    edges
}

fn points_of(
    nodes: &[GraphNode],
    layout: GraphLayout,
    size: Option<MeasuredSize>,
) -> HashMap<String, Point> {
    let mut points = HashMap::new();
    let Some(size) = size else {
        return points;
    };
    let plan = plan_of(nodes);
    for node in nodes {
        let Some(placement) = plan.placements.get(&node.id) else {
            continue;
        };
        let point = point_of(layout, *placement, &plan, size);
        points.insert(node.id.clone(), point);
    }
    points
}

fn placed_nodes_of(
    expected: &ExpectedGraph,
    agents: &[RunAgent],
    calls: &[ToolCall],
) -> Vec<GraphNode> {
    let placed_agents = merged_by_id(&expected.agents, agents, agent_id_of);
    let placed_calls = merged_by_id(&expected.calls, calls, call_id_of);
    nodes_of(&placed_agents, &placed_calls)
}

fn initial_hop_keys(calls: &[ToolCall]) -> HashSet<String> {
    calls.iter().map(hop_key_of).collect()
}

fn initial_node_ids(agents: &[RunAgent], calls: &[ToolCall]) -> HashSet<String> {
    let nodes = nodes_of(agents, calls);
    nodes.into_iter().map(|node| node.id).collect()
}

fn recent_calls_of(node: &GraphNode) -> Vec<ToolCall> {
    let call_count = node.calls.len();
    let skipped = call_count.saturating_sub(RECENT_CALLS);
    let last_calls = node.calls.iter().skip(skipped);
    let mut recent: Vec<ToolCall> = last_calls.cloned().collect();
    recent.reverse();
    recent
}

fn subtitle_of(node: &GraphNode) -> String {
    if node.kind == NodeKind::Agent {
        let agent = node.agent.as_ref();
        let model = agent.and_then(|agent| agent.model.clone());
        return model.unwrap_or_else(|| "Agent".to_string());
    }
    let owner = node.owner.as_ref();
    let owner = owner.map_or("an agent", |owner| owner.name.as_str());
    format!("Called by {owner}")
}

fn agent_state_of(node: &GraphNode) -> AgentState {
    let agent = node.agent.as_ref();
    agent.map_or(AgentState::Idle, |agent| agent.status)
}

fn trigger_look_of(kind: NodeKind) -> Look {
    if kind == NodeKind::Agent {
        return cn([node_trigger_look(), Look::new().rounded(theme().radius_lg)]);
    }
    cn([node_trigger_look(), Look::new().rounded(theme().radius_md)])
}

fn halo_look_of(kind: NodeKind, is_pulsing: bool) -> Look {
    let pulse = pulse_of(is_pulsing);
    let corner = halo_corner_of(kind);
    cn([Look::new().absolute().inset_neg_1(), pulse, corner])
}

fn pulse_of(is_pulsing: bool) -> Look {
    if is_pulsing {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

fn halo_corner_of(kind: NodeKind) -> Look {
    if kind == NodeKind::Agent {
        return Look::new().rounded(px(14.0));
    }
    Look::new().rounded(theme().radius_xl)
}

fn halo_style_of(series: SeriesSlot) -> Look {
    let color = series_color_of(series);
    Look::new()
        .shadow_css(&[BoxShadow::new(px(0.0), px(0.0), color.opacity(0.45)).spread_radius(px(2.0))])
        .animation_duration(2000)
}

fn page_reader() -> RunAgent {
    RunAgent {
        id: "page-reader".to_string(),
        name: "Page reader".to_string(),
        series: SeriesSlot::Two,
        status: AgentState::Running,
        model: Some("Claude Haiku".to_string()),
        parent_id: Some(researcher().id),
        ..RunAgent::default()
    }
}

fn initial_run() -> RunSnapshot {
    let lead = RunAgent {
        status: AgentState::Running,
        ..planner()
    };
    RunSnapshot {
        id: "brightmoor-graph".to_string(),
        title: RUN_TITLE.to_string(),
        agents: vec![lead],
        ..RunSnapshot::default()
    }
}

fn spawned(agent: RunAgent) -> RunEvent {
    let running = RunAgent {
        status: AgentState::Running,
        ..agent
    };
    RunEvent::AgentAdded(running)
}

fn settled(id: &str, status: AgentState) -> RunEvent {
    let patch = RunAgentPatch {
        status: Some(status),
        ..RunAgentPatch::default()
    };
    RunEvent::AgentUpdated {
        id: id.to_string(),
        patch,
    }
}

fn called(id: &str, agent_id: &str, tool: &str, label: &str) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        agent_id: Some(agent_id.to_string()),
        tool: tool.to_string(),
        label: label.to_string(),
        status: CallStatus::Running,
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn returned(id: &str, status: CallStatus) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(status),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn script() -> Vec<RunStep> {
    let started = RunEvent::RunStarted { title: None };
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    vec![
        batch(500.0, vec![started]),
        batch(400.0, vec![spawned(researcher())]),
        batch(
            500.0,
            vec![called(
                "search-1",
                "researcher",
                "web_search",
                "Searched for Brightmoor prices",
            )],
        ),
        batch(900.0, vec![returned("search-1", CallStatus::Done)]),
        batch(300.0, vec![spawned(coder())]),
        batch(
            400.0,
            vec![called(
                "sheet-1",
                "coder",
                "read_sheet",
                "Read q3-invoices.xlsx",
            )],
        ),
        batch(
            400.0,
            vec![called(
                "fetch-1",
                "researcher",
                "fetch_page",
                "Read the pricing page",
            )],
        ),
        batch(700.0, vec![returned("sheet-1", CallStatus::Done)]),
        batch(300.0, vec![returned("fetch-1", CallStatus::Failed)]),
        batch(400.0, vec![spawned(page_reader())]),
        batch(
            500.0,
            vec![called(
                "fetch-2",
                "page-reader",
                "fetch_page",
                "Read the cached pricing page",
            )],
        ),
        batch(
            600.0,
            vec![called(
                "python-1",
                "coder",
                "run_python",
                "Ran compare_prices.py",
            )],
        ),
        batch(800.0, vec![returned("fetch-2", CallStatus::Done)]),
        batch(300.0, vec![settled("page-reader", AgentState::Done)]),
        batch(
            400.0,
            vec![called(
                "search-2",
                "researcher",
                "web_search",
                "Searched for the contract terms",
            )],
        ),
        batch(700.0, vec![returned("python-1", CallStatus::Done)]),
        batch(300.0, vec![returned("search-2", CallStatus::Done)]),
        batch(200.0, vec![settled("researcher", AgentState::Done)]),
        batch(
            400.0,
            vec![called(
                "python-2",
                "coder",
                "run_python",
                "Summed what was overpaid",
            )],
        ),
        batch(900.0, vec![returned("python-2", CallStatus::Done)]),
        batch(200.0, vec![settled("coder", AgentState::Done)]),
        batch(300.0, vec![spawned(writer())]),
        batch(
            500.0,
            vec![called(
                "draft-1",
                "writer",
                "draft_email",
                "Drafted the credit request",
            )],
        ),
        batch(1400.0, vec![returned("draft-1", CallStatus::Done)]),
        batch(200.0, vec![settled("writer", AgentState::Done)]),
        batch(300.0, vec![settled("planner", AgentState::Done), finished]),
    ]
}

fn expected_of(initial: &RunSnapshot, script: &[RunStep]) -> ExpectedGraph {
    let mut agents = initial.agents.clone();
    let mut calls = Vec::new();
    for step in script {
        for event in &step.action.events {
            if let RunEvent::AgentAdded(agent) = event {
                agents.push(agent.clone());
            }
            if let RunEvent::CallStarted(call) = event {
                calls.push(call.clone());
            }
        }
    }
    ExpectedGraph { agents, calls }
}

fn session_config() -> SessionConfig<RunSnapshot, RunBatch> {
    let initial = initial_run();
    let steps = script();
    let resting = resting_of(initial.clone(), &steps, apply_batch_at);
    SessionConfig::new(reduce_batch, initial, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(run: &RunSnapshot) -> String {
    if run.status == RunStatus::Done {
        return "The run is done".to_string();
    }
    let Some(latest) = run.calls.last() else {
        return format!("{} leads the run", planner().name);
    };
    let agent = run
        .agents
        .iter()
        .find(|candidate| is_call_of(latest, &candidate.id));
    let name = agent.map_or("An agent", |agent| agent.name.as_str());
    let word = call_status_word_of(latest.status);
    format!("{name} called {}: {word}", latest.tool)
}

fn crew_word_of(run: &RunSnapshot) -> String {
    let running = run
        .agents
        .iter()
        .filter(|agent| agent.status == AgentState::Running);
    let count = running.count();
    if count == 0 {
        return status_word_of(AgentState::Done).to_string();
    }
    let noun = noun_of(count, "agent", None);
    format!("{count} {noun} running")
}

#[derive(Clone, Debug, PartialEq)]
struct ShownNode {
    node: GraphNode,
    point: Point,
    label: String,
    is_pulsing: bool,
}

fn shown_nodes_of(
    nodes: &[GraphNode],
    points: &HashMap<String, Point>,
    pulsing_ids: &[String],
) -> Vec<ShownNode> {
    let mut shown = Vec::new();
    for node in nodes {
        let Some(point) = points.get(&node.id) else {
            continue;
        };
        let label = node_label_of(node, nodes);
        let is_pulsing = pulsing_ids.contains(&node.id);
        shown.push(ShownNode {
            node: node.clone(),
            point: *point,
            label,
            is_pulsing,
        });
    }
    shown
}

async fn glide_shape(shown: Signal<EdgeShape>, from: EdgeShape, to: EdgeShape, spring: Spring) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let sample = spring.sample(elapsed);
        if sample.is_done {
            break;
        }
        let share = sample.value / SPRING_SCALE;
        let mixed = mixed_shape(&from, &to, share);
        shown.set(mixed);
    }
    shown.set(to);
}

pub struct Agent03 {
    key: Key,
}

component!(Agent03);
ndekoui_gpui::default_new!(Agent03);

#[allow(dead_code)]
impl Agent03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let expected = use_hook(window, cx, || expected_of(&initial_run(), &script()));
        let is_ended = state.ended_at.is_some();
        let can_replay = is_ended && !is_autoplaying;
        let announcement = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let crew_word = crew_word_of(&state);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(28.75))
                    .w_full()
                    .max_w(rems(44.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().card)
                                .ring(theme().hairline, theme().border)
                                .flex()
                                .flex_col()
                                .gap_3()
                                .rounded(theme().radius_xl)
                                .p_4()
                                .shadow_css(&[BoxShadow::new(
                                    px(0.0),
                                    px(1.0),
                                    black().opacity(0.04),
                                )
                                .blur_radius(px(2.0))]),
                        )
                        .role(Role::Region)
                        .aria_label("Agent graph")
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_baseline()
                                        .justify_between()
                                        .gap_3(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .truncate()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(state.title.clone()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(crew_word),
                                ),
                        )
                        .child(AgentGraph::new(
                            state.agents.clone(),
                            state.calls.clone(),
                            expected,
                        )),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |_| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

struct AgentGraph {
    key: Key,
    agents: Vec<RunAgent>,
    calls: Vec<ToolCall>,
    expected: ExpectedGraph,
}

component!(AgentGraph);

impl AgentGraph {
    #[track_caller]
    pub fn new(agents: Vec<RunAgent>, calls: Vec<ToolCall>, expected: ExpectedGraph) -> Self {
        Self {
            key: Key::here(),
            agents,
            calls,
            expected,
        }
    }
}

impl RenderOnce for AgentGraph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agents,
            calls,
            expected,
            ..
        } = self;

        let layout = use_signal(window, cx, || GraphLayout::Tree);
        let seen_hop_keys = use_hook(window, cx, || initial_hop_keys(&calls));
        let first_node_ids = use_hook(window, cx, || initial_node_ids(&agents, &calls));
        let stage = use_measured_size(window, cx);
        let size = stage.size();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let glide = slow_spring_of(reduces_motion);
        let motion = grow_motion_of(reduces_motion);
        let chosen = layout();
        let nodes = nodes_of(&agents, &calls);
        let placed_nodes = placed_nodes_of(&expected, &agents, &calls);
        let points = points_of(&placed_nodes, chosen, size);
        let edges = edges_of(&nodes, &points, chosen);
        let hops = hops_of(&calls, &agents, &points, &seen_hop_keys);
        let pulsing_ids = pulsing_ids_of(&agents);
        let shown_nodes = shown_nodes_of(&nodes, &points, &pulsing_ids);
        let agent_count = agents.len();
        let tool_count = nodes.len() - agent_count;
        let call_count = calls.len();
        let agent_noun = noun_of(agent_count, "agent", None);
        let tool_noun = noun_of(tool_count, "tool", None);
        let call_noun = noun_of(call_count, "call", None);
        let stage_style = Look::new().h(px(STAGE_HEIGHT_PX as f32));
        let change_layout = move |value: String| {
            let next = layout_of_value(&value);
            layout.set(next);
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(MotionNumber::new().value(agent_count as f64))
                            .child(format!(" {agent_noun}, "))
                            .child(MotionNumber::new().value(tool_count as f64))
                            .child(format!(" {tool_noun}, "))
                            .child(MotionNumber::new().value(call_count as f64))
                            .child(format!(" {call_noun}")),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w(rems(11.0)))
                            .value(chosen.value())
                            .segments(layout_segments())
                            .on_value_change(change_layout)
                            .label("Layout"),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .bg(theme().foreground.opacity(0.025))
                            .relative()
                            .overflow_hidden()
                            .rounded(theme().radius_lg)
                            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                        stage_style,
                    ]))
                    .when_some(size, |parent, size| {
                        parent.child(
                            EdgeLayer::new(edges, size, glide).first_node_ids(first_node_ids),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().pointer_events_none().absolute().inset_0())
                            .data("aria-hidden", true)
                            .children(
                                hops.into_iter().map(|hop| {
                                    CallHop::new(hop.clone(), chosen).key(hop.key.clone())
                                }),
                            ),
                    )
                    .when(size.is_some(), |parent| {
                        parent.child(NodeLayer::new(shown_nodes, motion, glide))
                    })
                    .child(stage.probe()),
            )
    }
}

struct EdgeLayer {
    key: Key,
    edges: Vec<Edge>,
    size: MeasuredSize,
    first_node_ids: HashSet<String>,
    glide: Transition,
}

component!(EdgeLayer);

impl EdgeLayer {
    #[track_caller]
    pub fn new(edges: Vec<Edge>, size: MeasuredSize, glide: Transition) -> Self {
        Self {
            key: Key::here(),
            edges,
            size,
            first_node_ids: Default::default(),
            glide,
        }
    }

    pub fn first_node_ids(mut self, first_node_ids: HashSet<String>) -> Self {
        self.first_node_ids = first_node_ids;
        self
    }
}

impl RenderOnce for EdgeLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            edges,
            size,
            first_node_ids,
            glide,
            ..
        } = self;

        let rows = use_presence_list(
            window,
            cx,
            &edges,
            |edge: &Edge| edge.id.clone(),
            PresenceMode::Sync,
        );
        let edge_rows = rows.rows();
        let width = size.width;
        let height = size.height;
        paint::vector(width as f32, height as f32)
            .look(cn([
                Look::new().h(px(height as f32)),
                Look::new().w(px(width as f32)),
                Look::new().pointer_events_none().absolute().inset_0(),
            ]))
            .data("aria-hidden", true)
            .shapes(edge_rows.into_iter().flat_map(|row| {
                let draw = edge_draw_of(&row.key, &first_node_ids);
                let draw = draw.unwrap_or_default();
                Shapes::new().row(row.key, window, cx, |window, cx| {
                    edge_path(window, cx, row.item, Some(draw), row.presence, glide)
                })
            }))
    }
}

fn edge_path(
    window: &mut Window,
    cx: &mut App,
    edge: Edge,
    draw: Option<Look>,
    presence: PresenceRow,
    glide: Transition,
) -> Shapes {
    let presence = use_row_presence(window, cx, presence, EDGE_MOTION);
    let shown = use_signal(window, cx, || edge.shape);
    let running = use_signal(window, cx, || None::<Task>);
    use_reactive_effect(window, cx, (edge.shape.clone(), glide), {
        let shown = shown.clone();
        move |(shape, glide)| {
            let current = *shown.peek();
            if current == shape {
                return;
            }
            let earlier = std::mem::take(&mut *running.write());
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            let Transition::Spring(options) = glide else {
                shown.set(shape);
                return;
            };
            let spring = Spring::new(&options, 0.0, SPRING_SCALE, 0.0);
            let task = spawn(glide_shape(shown, current, shape, spring));
            running.set(Some(task));
        }
    });
    let path = path_of(&shown());
    let color = series_color_of(edge.series);
    let lead = Look::new().stroke(color);
    let look = presence.look();
    let style = cn([lead, look]);
    Shapes::new().shape(
        paint::path(&path)
            .look(cn([
                Look::new().stroke_width(px(1.25)),
                draw.unwrap_or_default(),
                style,
            ]))
            .attribute("pathLength", "1")
            .attribute("fill", "none")
            .attribute("stroke-opacity", "0.5"),
    )
}

struct CallHop {
    key: Key,
    hop: Hop,
    layout: GraphLayout,
}

component!(CallHop);

impl CallHop {
    #[track_caller]
    pub fn new(hop: Hop, layout: GraphLayout) -> Self {
        Self {
            key: Key::here(),
            hop,
            layout,
        }
    }
}

impl RenderOnce for CallHop {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { hop, layout, .. } = self;

        let easing = hop_easing_of(layout);
        let across_style = hop_style_of(hop.from.x, hop.to.x, easing.across);
        let down_style = hop_style_of(hop.from.y, hop.to.y, easing.down);
        let color = series_color_of(hop.series);
        div().look(cn([hop_across_look(), across_style])).child(
            div()
                .look(cn([hop_down_look(), down_style]))
                .child(div().look(cn([hop_dot_look(), Look::new().bg(color)]))),
        )
    }
}

struct NodeLayer {
    key: Key,
    shown_nodes: Vec<ShownNode>,
    motion: PresenceMotion,
    glide: Transition,
}

component!(NodeLayer);

impl NodeLayer {
    #[track_caller]
    pub fn new(shown_nodes: Vec<ShownNode>, motion: PresenceMotion, glide: Transition) -> Self {
        Self {
            key: Key::here(),
            shown_nodes,
            motion,
            glide,
        }
    }
}

impl RenderOnce for NodeLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown_nodes,
            motion,
            glide,
            ..
        } = self;

        let rows = use_presence_list(
            window,
            cx,
            &shown_nodes,
            |shown: &ShownNode| shown.node.id.clone(),
            PresenceMode::Sync,
        );
        let node_rows = rows.rows();
        div()
            .look(Look::new().absolute().inset_0())
            .role(Role::List)
            .aria_label("Agents and tools")
            .children(node_rows.into_iter().map(|row| {
                div().id(row.key.clone()).child(GraphNodeButton::new(
                    row.item,
                    row.presence,
                    motion,
                    glide,
                ))
            }))
    }
}

struct GraphNodeButton {
    key: Key,
    shown: ShownNode,
    presence: PresenceRow,
    motion: PresenceMotion,
    glide: Transition,
}

component!(GraphNodeButton);

impl GraphNodeButton {
    #[track_caller]
    pub fn new(
        shown: ShownNode,
        presence: PresenceRow,
        motion: PresenceMotion,
        glide: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            shown,
            presence,
            motion,
            glide,
        }
    }
}

impl RenderOnce for GraphNodeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown,
            presence,
            motion,
            glide,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let ShownNode {
            node,
            point,
            label,
            is_pulsing,
        } = shown;
        let kind = node.kind;
        let is_agent = kind == NodeKind::Agent;
        let is_running = is_busy(&node);
        let node_size = node_size_of(kind);
        let half = node_size / 2.0;
        let x = point.x - half;
        let y = point.y - half;
        let place = Target {
            x: Some(x),
            y: Some(y),
            ..Target::NONE
        };
        let place_look = use_moving_look(window, cx, &place, &glide, 0.0, false);
        let halo_look = halo_look_of(kind, is_pulsing);
        let halo_style = halo_style_of(node.series);
        let trigger_look = trigger_look_of(kind);
        div()
            .look(cn([Look::new().absolute().left_0().top_0(), place_look]))
            .child(
                div()
                    .look(presence.look())
                    .child(
                        Popover::new()
                            .child(
                                PopoverTrigger::new()
                                    .look(trigger_look)
                                    .aria_label(label)
                                    .when(is_running, |parent| {
                                        parent.child(
                                            div()
                                                .look(cn([halo_look, halo_style]))
                                                .data("aria-hidden", true),
                                        )
                                    })
                                    .map(|parent| {
                                        if is_agent {
                                            return parent
                                                .child(
                                                    AgentTile::new(node.series)
                                                        .name(node.label.clone())
                                                        .size(AgentTileSize::Lg),
                                                )
                                                .child(
                                                    div()
                                                        .look(agent_tag_look())
                                                        .data("aria-hidden", true)
                                                        .child(node.label.clone()),
                                                );
                                        }
                                        parent.child(
                                            ToolTile::new()
                                                .tool(node.label.clone())
                                                .size(ToolTileSize::Md),
                                        )
                                    }),
                            )
                            .child(
                                PopoverContent::new()
                                    .look(Look::new().w_64().p_3())
                                    .child(NodeDetails::new(node.clone())),
                            ),
                    )
                    .carried(presence),
            )
    }
}

struct NodeDetails {
    key: Key,
    node: GraphNode,
}

component!(NodeDetails);

impl NodeDetails {
    #[track_caller]
    pub fn new(node: GraphNode) -> Self {
        Self {
            key: Key::here(),
            node,
        }
    }
}

impl RenderOnce for NodeDetails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { node, .. } = self;

        let is_agent = node.kind == NodeKind::Agent;
        let subtitle = subtitle_of(&node);
        let state = agent_state_of(&node);
        let recent = recent_calls_of(&node);
        let has_no_calls = node.calls.is_empty();
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .map(|parent| {
                        if is_agent {
                            return parent.child(
                                AgentTile::new(node.series)
                                    .name(node.label.clone())
                                    .size(AgentTileSize::Md),
                            );
                        }
                        parent.child(
                            ToolTile::new()
                                .tool(node.label.clone())
                                .size(ToolTileSize::Sm),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                PopoverTitle::new()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(node.label.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(subtitle),
                            ),
                    )
                    .when(is_agent, |parent| {
                        parent.child(AgentStatus::new(state).is_still(true))
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Last calls"),
                    )
                    .when(has_no_calls, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("No calls yet"),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(
                                recent
                                    .into_iter()
                                    .map(|call| RecentCall::new(call.clone()).key(call.id.clone())),
                            ),
                    ),
            )
    }
}

struct RecentCall {
    key: Key,
    call: ToolCall,
}

component!(RecentCall);

impl RecentCall {
    #[track_caller]
    pub fn new(call: ToolCall) -> Self {
        Self {
            key: Key::here(),
            call,
        }
    }
}

impl RenderOnce for RecentCall {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { call, .. } = self;

        let is_running = call.status == CallStatus::Running;
        let has_started = call.started_at.is_some();
        let timespan = call.timespan();
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .py_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                CallStatusMark::new()
                    .look(Look::new().size_3p5())
                    .status(call.status),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(call.label.clone()),
            )
            .when(has_started, |parent| {
                parent.child(
                    LiveDuration::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex_shrink_0(),
                        )
                        .item(timespan)
                        .is_running(is_running),
                )
            })
    }
}
