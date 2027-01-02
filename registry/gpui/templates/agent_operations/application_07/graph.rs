use gpui::{DefiniteLength, Empty};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, CircleXIcon, HandIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{
    AgentStatus, CallStatus, RunAgent, RunSnapshot, RunStatus, ToolCall,
};
use crate::components::lib::words::count_of;

use super::agent_parts::{AgentTile, ToolTile, agent_status_word_of};
use super::data::{
    AGENT_ORDER, AgentId, BUS_Y, LEAD, NodePlace, TOOL_META, ToolId, ToolMeta, agent_place_of,
    tool_meta_of, tool_owner_of, tool_place_of,
};
use super::model::calls_of_agent;
use super::panel::Panel;

fn edge_look() -> Look {
    Look::new()
        .absolute()
        .transition(Moves::SIZE | Moves::COLORS, 500, Curve::OutStrong)
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .pointer_events_none()
        .absolute()
        .ml(rems(-0.1875))
        .mt(rems(-0.1875))
        .size_1p5()
        .rounded_full()
        .transition(Moves::SIZE, 700, Curve::Linear)
}

fn node_look() -> Look {
    Look::new()
        .absolute()
        .z(10)
        .flex()
        .translate(relative(-0.5), relative(-0.5))
        .flex_col()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn agent_node_look() -> Look {
    Look::new()
        .cursor_pointer()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn tool_node_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::Default)
        .starting(|look| look.scale(0.9).opacity(0.0))
}

fn mark_corner_look() -> Look {
    Look::new()
        .bg(theme().card)
        .absolute()
        .right_neg_1()
        .bottom_neg_1()
        .rounded_full()
}

const DOT_STAGGER_MS: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DotWay {
    Out,
    Back,
}

/// An edge that leaves a place and covers a share of the drawing, in hundredths.
#[derive(Clone, Copy)]
struct EdgeSpec {
    axis: Axis,
    x: f64,
    y: f64,
    length: f64,
}

fn vertical_edge(x: f64, from: f64, to: f64) -> EdgeSpec {
    EdgeSpec {
        axis: Axis::Vertical,
        x,
        y: from,
        length: to - from,
    }
}

fn horizontal_edge(y: f64, from: f64, to: f64) -> EdgeSpec {
    EdgeSpec {
        axis: Axis::Horizontal,
        x: from,
        y,
        length: to - from,
    }
}

fn share_of(hundredths: f64) -> DefiniteLength {
    let share = hundredths / 100.0;
    relative(share as f32)
}

fn is_worker(id: &AgentId) -> bool {
    *id != LEAD
}

fn workers() -> impl Iterator<Item = AgentId> {
    AGENT_ORDER.into_iter().filter(is_worker)
}

fn spine() -> EdgeSpec {
    let place = agent_place_of(LEAD);
    vertical_edge(place.x, place.y, BUS_Y)
}

fn bus() -> EdgeSpec {
    let mut ids = workers();
    let first = ids.next().unwrap_or(LEAD);
    let last = ids.last().unwrap_or(first);
    let leftmost = agent_place_of(first).x;
    let rightmost = agent_place_of(last).x;
    horizontal_edge(BUS_Y, leftmost, rightmost)
}

fn drop_of(id: AgentId) -> EdgeSpec {
    let place = agent_place_of(id);
    vertical_edge(place.x, BUS_Y, place.y)
}

fn branch_of(tool: ToolId) -> EdgeSpec {
    let from = agent_place_of(tool_owner_of(tool));
    let to = tool_place_of(tool);
    let is_straight_down = from.x.total_cmp(&to.x).is_eq();
    if is_straight_down {
        return vertical_edge(from.x, from.y, to.y);
    }
    horizontal_edge(from.y, from.x, to.x)
}

/// The edge is drawn from where it leaves, so a hidden one has no length.
fn edge_place_of(spec: EdgeSpec, is_shown: bool) -> Look {
    let mut length = 0.0;
    if is_shown {
        length = spec.length;
    }
    let place = Look::new().left(share_of(spec.x)).top(share_of(spec.y));
    match spec.axis {
        Axis::Vertical => place.w_px().ml(px(-0.5)).h(share_of(length)),
        Axis::Horizontal => place.h_px().mt(px(-0.5)).w(share_of(length)),
    }
}

fn edge_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().bg(theme().foreground.opacity(0.35));
    }
    Look::new().bg(theme().border)
}

fn is_live_call(call: &ToolCall) -> bool {
    let is_running = call.status == CallStatus::Running;
    let is_waiting = call.status == CallStatus::Waiting;
    is_running || is_waiting
}

fn is_of_tool(call: &ToolCall, tool: ToolId) -> bool {
    call.tool == tool.value()
}

fn is_tool_used(run: &RunSnapshot, tool: ToolId) -> bool {
    run.calls.iter().any(|call| is_of_tool(call, tool))
}

fn is_live_call_of(call: &ToolCall, tool: ToolId) -> bool {
    let is_of = is_of_tool(call, tool);
    is_of && is_live_call(call)
}

fn is_tool_live(run: &RunSnapshot, tool: ToolId) -> bool {
    run.calls.iter().any(|call| is_live_call_of(call, tool))
}

fn order_of(run: &RunSnapshot, call_id: &str, tool: ToolId) -> usize {
    let same_tool = run.calls.iter().filter(|call| is_of_tool(call, tool));
    let mut ids = same_tool.map(|call| call.id.as_str());
    let position = ids.position(|id| id == call_id);
    position.unwrap_or(0)
}

fn dot_place_of(place: NodePlace) -> Look {
    Look::new().left(share_of(place.x)).top(share_of(place.y))
}

#[derive(Clone, Copy)]
struct DotTrip {
    owner: NodePlace,
    tool: NodePlace,
    delay_ms: u64,
}

fn dot_trip_look_of(trip: DotTrip, way: DotWay) -> Look {
    let (start, end) = match way {
        DotWay::Out => (trip.owner, trip.tool),
        DotWay::Back => (trip.tool, trip.owner),
    };
    dot_place_of(end)
        .transition_delay(trip.delay_ms)
        .starting(move |look| look.left(share_of(start.x)).top(share_of(start.y)))
}

fn dot_trip_of(tool: ToolId, order: usize) -> DotTrip {
    let delay = order * DOT_STAGGER_MS;
    DotTrip {
        owner: agent_place_of(tool_owner_of(tool)),
        tool: tool_place_of(tool),
        delay_ms: delay as u64,
    }
}

fn dot_way_of(status: CallStatus) -> Option<DotWay> {
    match status {
        CallStatus::Running | CallStatus::Waiting => Some(DotWay::Out),
        CallStatus::Done => Some(DotWay::Back),
        _ => None,
    }
}

fn ring_of(status: AgentStatus) -> Look {
    match status {
        AgentStatus::Running => Look::new().ring(px(2.0), theme().info.opacity(0.4)),
        AgentStatus::Waiting => Look::new().ring(px(2.0), theme().warning.opacity(0.6)),
        _ => Look::new(),
    }
}

fn dim_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

fn picked_ring_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().ring(px(2.0), theme().primary.opacity(0.5));
    }
    Look::new()
}

fn place_style_of(place: NodePlace) -> Look {
    Look::new().left(share_of(place.x)).top(share_of(place.y))
}

fn is_node_dimmed(focus: Option<&str>, id: &str, status: RunStatus) -> bool {
    let is_other_picked = focus.is_some_and(|focus| focus != id);
    let is_idle_run = status == RunStatus::Idle;
    is_other_picked || is_idle_run
}

fn is_other_owner(focus: Option<&str>, owner: AgentId) -> bool {
    focus.is_some_and(|focus| focus != owner.value())
}

fn node_label_of(run: &RunSnapshot, agent: &RunAgent, id: AgentId) -> String {
    let word = agent_status_word_of(agent.status);
    let count = calls_of_agent(run, id.value()).len();
    let calls = count_of(count, "call", None);
    format!("{}, {word}, {calls}", agent.name)
}

fn meta_text_of(run: &RunSnapshot) -> String {
    let total = count_of(run.calls.len(), "call", None);
    let live = run.calls.iter().filter(|call| is_live_call(call));
    let live_count = live.count();
    format!("{total}, {live_count} live")
}

struct StatusMark {
    key: Key,
    status: AgentStatus,
}

component!(StatusMark);

impl StatusMark {
    #[track_caller]
    pub fn new(status: AgentStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        match status {
            AgentStatus::Done => div()
                .look(mark_corner_look())
                .child(
                    CircleCheckIcon::new().look(
                        Look::new()
                            .text_color(theme().success_foreground)
                            .size_3p5(),
                    ),
                )
                .into_any_element(),
            AgentStatus::Waiting => div()
                .look(mark_corner_look())
                .child(
                    HandIcon::new().look(
                        Look::new()
                            .text_color(theme().warning_foreground)
                            .size_3p5(),
                    ),
                )
                .into_any_element(),
            AgentStatus::Failed => div()
                .look(mark_corner_look())
                .child(
                    CircleXIcon::new()
                        .look(Look::new().text_color(theme().destructive_ink).size_3p5()),
                )
                .into_any_element(),
            _ => Empty.into_any_element(),
        }
    }
}

struct Edge {
    key: Key,
    spec: EdgeSpec,
    is_shown: bool,
    is_active: bool,
}

component!(Edge);

impl Edge {
    #[track_caller]
    pub fn new(spec: EdgeSpec) -> Self {
        Self {
            key: Key::here(),
            spec,
            is_shown: false,
            is_active: false,
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for Edge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            spec,
            is_shown,
            is_active,
            ..
        } = self;

        let place = edge_place_of(spec, is_shown);
        let tone = edge_tone_of(is_active);
        div()
            .look(cn([edge_look(), place, tone]))
            .data("aria-hidden", true)
    }
}

struct CallDots {
    key: Key,
    trip: DotTrip,
    way: Option<DotWay>,
}

component!(CallDots);

impl CallDots {
    #[track_caller]
    pub fn new(trip: DotTrip) -> Self {
        Self {
            key: Key::here(),
            trip,
            way: None,
        }
    }

    pub fn way(mut self, way: Option<DotWay>) -> Self {
        self.way = way;
        self
    }
}

impl RenderOnce for CallDots {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { trip, way, .. } = self;

        div()
            .look(Look::new().absolute().inset_0())
            .children(way.into_iter().map(|shown_way| {
                div()
                    .id(format!("{shown_way:?}"))
                    .look(cn([dot_look(), dot_trip_look_of(trip, shown_way)]))
                    .data("aria-hidden", true)
            }))
    }
}

fn call_trip_of(run: &RunSnapshot, call: &ToolCall) -> DotTrip {
    let tool = tool_meta_of(&call.tool).id;
    let order = order_of(run, &call.id, tool);
    dot_trip_of(tool, order)
}

struct AgentNode {
    key: Key,
    agent: RunAgent,
    id: AgentId,
    label: String,
    is_picked: bool,
    is_dimmed: bool,
    on_focus_agent: EventHandler<String>,
}

component!(AgentNode);

impl AgentNode {
    #[track_caller]
    pub fn new(agent: RunAgent, id: AgentId) -> Self {
        Self {
            key: Key::here(),
            agent,
            id,
            label: String::new(),
            is_picked: false,
            is_dimmed: false,
            on_focus_agent: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn on_focus_agent(mut self, on_focus_agent: impl Fn(String) + 'static) -> Self {
        self.on_focus_agent = Callback::new(on_focus_agent);
        self
    }
}

impl RenderOnce for AgentNode {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            id,
            label,
            is_picked,
            is_dimmed,
            on_focus_agent,
            ..
        } = self;

        let look = cn([node_look(), agent_node_look(), dim_of(is_dimmed)]);
        let ring = ring_of(agent.status);
        let picked = picked_ring_of(is_picked);
        let tile_look = cn([
            Look::new().transition(Moves::SHADOW, 200, Curve::Default),
            ring,
            picked,
        ]);
        let style = place_style_of(agent_place_of(id));

        html::button()
            .look(cn([style, look]))
            .aria_pressed(is_picked)
            .aria_label(label)
            .on_click(move |_| on_focus_agent.call(id.value().to_string()))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        AgentTile::new(agent.series)
                            .look(tile_look)
                            .name(agent.name.clone()),
                    )
                    .child(StatusMark::new(agent.status)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .rounded(px(4.0))
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(agent.name.clone()),
            )
    }
}

struct ToolNode {
    key: Key,
    tool: &'static ToolMeta,
    is_dimmed: bool,
}

component!(ToolNode);

impl ToolNode {
    #[track_caller]
    pub fn new(tool: &'static ToolMeta) -> Self {
        Self {
            key: Key::here(),
            tool,
            is_dimmed: false,
        }
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }
}

impl RenderOnce for ToolNode {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool, is_dimmed, ..
        } = self;

        let look = cn([node_look(), tool_node_look(), dim_of(is_dimmed)]);
        let style = place_style_of(tool_place_of(tool.id));

        div()
            .look(cn([style, look]))
            .child(ToolTile::new(tool))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .text_color(theme().muted_foreground)
                            .rounded(px(4.0))
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(tool.name),
            )
    }
}

fn agent_of_id(run: &RunSnapshot, id: AgentId) -> Option<&RunAgent> {
    run.agents.iter().find(|agent| agent.id == id.value())
}

fn placed_agents_of(run: &RunSnapshot) -> Vec<(AgentId, &RunAgent)> {
    let mut placed = Vec::new();
    for id in AGENT_ORDER {
        let Some(agent) = agent_of_id(run, id) else {
            continue;
        };
        placed.push((id, agent));
    }
    placed
}

fn used_tools_of(run: &RunSnapshot) -> Vec<&'static ToolMeta> {
    let tools = TOOL_META.iter();
    let used = tools.filter(|tool| is_tool_used(run, tool.id));
    used.collect()
}

pub struct Graph {
    key: Key,
    run: RunSnapshot,
    focus_agent_id: Option<String>,
    on_focus_agent: EventHandler<String>,
    look: Look,
}

component!(Graph);

#[allow(dead_code)]
impl Graph {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            focus_agent_id: None,
            on_focus_agent: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn focus_agent_id(mut self, focus_agent_id: Option<String>) -> Self {
        self.focus_agent_id = focus_agent_id;
        self
    }

    pub fn on_focus_agent(mut self, on_focus_agent: impl Fn(String) + 'static) -> Self {
        self.on_focus_agent = Callback::new(on_focus_agent);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Graph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            focus_agent_id,
            on_focus_agent,
            look,
            ..
        } = self;

        let has_started = run.status != RunStatus::Idle;
        let meta_text = meta_text_of(&run);
        let focus = focus_agent_id.as_deref();
        let spine = spine();
        let bus = bus();
        let used_tools = used_tools_of(&run);

        Panel::new()
            .look(look)
            .panel("graph")
            .title("Live graph")
            .meta(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(meta_text)
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().container().relative().h_80())
                    .child(
                        Edge::new(spine)
                            .is_shown(has_started),
                    )
                    .child(
                        Edge::new(bus).is_shown(has_started),
                    )
                    .children(
                        workers()
                            .map(|id| {
                                Edge::new(drop_of(id))
                                    .key(id.value())
                                    .is_shown(has_started)
                            }),
                    )
                    .children(
                        TOOL_META
                            .iter()
                            .map(|tool| {
                                Edge::new(branch_of(tool.id))
                                    .key(tool.id.value())
                                    .is_shown(is_tool_used(&run, tool.id))
                                    .is_active(is_tool_live(&run, tool.id))
                            }),
                    )
                    .children(
                        run
                            .calls
                            .iter()
                            .map(|call| {
                                CallDots::new(call_trip_of(&run, call))
                                    .key(call.id.clone())
                                    .way(dot_way_of(call.status))
                            }),
                    )
                    .children(
                        placed_agents_of(&run)
                            .into_iter()
                            .map(|(id, agent)| {
                                AgentNode::new(agent.clone(), id)
                                    .key(id.value())
                                    .label(node_label_of(&run, agent, id))
                                    .is_picked(focus == Some(id.value()))
                                    .is_dimmed(is_node_dimmed(focus, id.value(), run.status))
                                    .on_focus_agent({
                                        let on_focus_agent = on_focus_agent.clone();
                                        move |event| on_focus_agent.call(event)
                                    })
                            }),
                    )
                    .children(
                        used_tools
                            .into_iter()
                            .map(|tool| {
                                ToolNode::new(tool)
                                    .key(tool.id.value())
                                    .is_dimmed(is_other_owner(focus, tool_owner_of(tool.id)))
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(
                        "A dot goes out along an edge for each call and comes back with its result. Pick an agent to follow it on every panel.",
                    ),
            )
    }
}
