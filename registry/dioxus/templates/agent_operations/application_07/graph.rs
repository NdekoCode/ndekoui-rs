use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, CircleXIcon, HandIcon};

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

const EDGE: &str =
    "absolute transition-[scale,background-color] duration-500 ease-(--ease-out-strong)";

const DOT: &str = "bg-primary pointer-events-none absolute -ml-0.75 -mt-0.75 size-1.5 rounded-full transition-[translate] duration-700 ease-linear";

const NODE: &str = "absolute z-10 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-1 rounded-lg outline-none transition-opacity duration-200";

const AGENT_NODE: &str = "focus-visible:ring-ring/25 cursor-pointer focus-visible:ring-[3px]";

const TOOL_NODE: &str =
    "transition-[opacity,scale] duration-300 starting:scale-90 starting:opacity-0";

const MARK_CORNER: &str = "bg-card absolute -end-1 -bottom-1 rounded-full";

/// The milliseconds between two calls to the same tool that start together.
const DOT_STAGGER_MS: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

/// Which way a dot travels: out to the tool, or back with the result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DotWay {
    Out,
    Back,
}

struct EdgeSpec {
    axis: Axis,
    style: String,
}

fn vertical_edge(x: f64, from: f64, to: f64) -> EdgeSpec {
    let height = to - from;
    let style = format!("left:{x}%;top:{from}%;height:{height}%");
    EdgeSpec {
        axis: Axis::Vertical,
        style,
    }
}

fn horizontal_edge(y: f64, from: f64, to: f64) -> EdgeSpec {
    let width = to - from;
    let style = format!("top:{y}%;left:{from}%;width:{width}%");
    EdgeSpec {
        axis: Axis::Horizontal,
        style,
    }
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

/// The bar the workers hang from, from the leftmost to the rightmost.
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

fn edge_axis_of(axis: Axis) -> &'static str {
    match axis {
        Axis::Vertical => "w-px origin-top -translate-x-1/2",
        Axis::Horizontal => "h-px origin-left -translate-y-1/2",
    }
}

fn edge_scale_of(axis: Axis, is_shown: bool) -> &'static str {
    if is_shown {
        return "scale-100";
    }
    match axis {
        Axis::Vertical => "scale-y-0",
        Axis::Horizontal => "scale-x-0",
    }
}

fn edge_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/35";
    }
    "bg-border"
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

/// Calls to the same tool that start together leave one after the other,
/// not on top of each other.
fn order_of(run: &RunSnapshot, call_id: &str, tool: ToolId) -> usize {
    let same_tool = run.calls.iter().filter(|call| is_of_tool(call, tool));
    let mut ids = same_tool.map(|call| call.id.as_str());
    let position = ids.position(|id| id == call_id);
    position.unwrap_or(0)
}

fn dot_way_class_of(way: DotWay) -> &'static str {
    match way {
        DotWay::Out => "[translate:var(--dx)_var(--dy)] starting:[translate:0_0]",
        DotWay::Back => "[translate:0_0] starting:[translate:var(--dx)_var(--dy)]",
    }
}

fn dot_style_of(tool: ToolId, order: usize) -> String {
    let from = agent_place_of(tool_owner_of(tool));
    let to = tool_place_of(tool);
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let delay = order * DOT_STAGGER_MS;
    format!(
        "left:{}%;top:{}%;--dx:{dx}cqw;--dy:{dy}cqh;transition-delay:{delay}ms",
        from.x, from.y
    )
}

fn dot_way_of(status: CallStatus) -> Option<DotWay> {
    match status {
        CallStatus::Running | CallStatus::Waiting => Some(DotWay::Out),
        CallStatus::Done => Some(DotWay::Back),
        _ => None,
    }
}

fn ring_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Running => "ring-info/40 ring-2",
        AgentStatus::Waiting => "ring-warning/60 ring-2",
        _ => "",
    }
}

fn dim_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-40";
    }
    ""
}

fn picked_ring_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "ring-primary/50 ring-2";
    }
    ""
}

fn place_style_of(place: NodePlace) -> String {
    format!("left:{}%;top:{}%", place.x, place.y)
}

/// Dimmed while the run has not started, or while another agent is picked.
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

#[component]
fn StatusMark(status: AgentStatus) -> Element {
    match status {
        AgentStatus::Done => rsx! {
            span { class: MARK_CORNER,
                CircleCheckIcon { class: "text-success-foreground size-3.5" }
            }
        },
        AgentStatus::Waiting => rsx! {
            span { class: MARK_CORNER,
                HandIcon { class: "text-warning-foreground size-3.5" }
            }
        },
        AgentStatus::Failed => rsx! {
            span { class: MARK_CORNER,
                CircleXIcon { class: "text-destructive-ink size-3.5" }
            }
        },
        _ => rsx! {},
    }
}

fn edge_class_of(axis: Axis, is_shown: bool, is_active: bool) -> String {
    let scale = edge_scale_of(axis, is_shown);
    let tone = edge_tone_of(is_active);
    cn(&[EDGE, edge_axis_of(axis), scale, tone])
}

#[component]
fn Edge(axis: Axis, style: String, is_shown: bool, #[props(default)] is_active: bool) -> Element {
    let class = edge_class_of(axis, is_shown, is_active);
    rsx! {
        span { "aria-hidden": "true", style, class }
    }
}

/// A dot goes out along the edge when a call starts and comes back when it
/// ends. Both stop under a node, so nothing is left to clean.
#[component]
fn CallDots(style: String, #[props(!optional)] way: Option<DotWay>) -> Element {
    rsx! {
        span {
            // Each way is its own element in React: turning back mounts a
            // new dot.
            for shown_way in way {
                span {
                    key: "{shown_way:?}",
                    "aria-hidden": "true",
                    style: style.clone(),
                    class: cn(&[DOT, dot_way_class_of(shown_way)]),
                }
            }
        }
    }
}

fn call_dot_style_of(run: &RunSnapshot, call: &ToolCall) -> String {
    let tool = tool_meta_of(&call.tool).id;
    let order = order_of(run, &call.id, tool);
    dot_style_of(tool, order)
}

#[component]
fn AgentNode(
    agent: RunAgent,
    id: AgentId,
    label: String,
    is_picked: bool,
    is_dimmed: bool,
    on_focus_agent: EventHandler<String>,
) -> Element {
    let class = cn(&[NODE, AGENT_NODE, dim_of(is_dimmed)]);
    let ring = ring_of(agent.status);
    let picked = picked_ring_of(is_picked);
    let tile_class = cn(&["transition-shadow duration-200", ring, picked]);
    let style = place_style_of(agent_place_of(id));

    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_picked}",
            "aria-label": label,
            onclick: move |_| on_focus_agent.call(id.value().to_string()),
            style,
            class,
            span { class: "relative",
                AgentTile {
                    name: agent.name.clone(),
                    series: agent.series,
                    class: tile_class,
                }
                StatusMark { status: agent.status }
            }
            span { class: "bg-card rounded px-1 text-xs font-medium", "{agent.name}" }
        }
    }
}

#[component]
fn ToolNode(tool: &'static ToolMeta, is_dimmed: bool) -> Element {
    let class = cn(&[NODE, TOOL_NODE, dim_of(is_dimmed)]);
    let style = place_style_of(tool_place_of(tool.id));

    rsx! {
        div { style, class,
            ToolTile { tool }
            span { class: "bg-card text-muted-foreground rounded px-1 text-xs", "{tool.name}" }
        }
    }
}

fn agent_of_id(run: &RunSnapshot, id: AgentId) -> Option<&RunAgent> {
    run.agents.iter().find(|agent| agent.id == id.value())
}

/// The agents of the run, each with its place on the stage.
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

/// The agents and the tools they call, placed by shares of the stage, so
/// nothing is measured and the graph follows the width of its panel. An
/// edge draws itself when it is first used.
#[component]
pub fn Graph(
    run: RunSnapshot,
    #[props(!optional)] focus_agent_id: Option<String>,
    on_focus_agent: EventHandler<String>,
    class: &'static str,
) -> Element {
    let has_started = run.status != RunStatus::Idle;
    let meta_text = meta_text_of(&run);
    let focus = focus_agent_id.as_deref();
    let spine = spine();
    let bus = bus();
    let used_tools = used_tools_of(&run);

    rsx! {
        Panel {
            panel: "graph",
            title: "Live graph",
            class,
            meta: rsx! {
                span { class: "text-muted-foreground text-xs tabular-nums", "{meta_text}" }
            },
            div { class: "[container-type:size] relative h-80",
                Edge {
                    axis: spine.axis,
                    style: spine.style,
                    is_shown: has_started,
                }
                Edge { axis: bus.axis, style: bus.style, is_shown: has_started }
                for id in workers() {
                    Edge {
                        key: "{id.value()}",
                        axis: Axis::Vertical,
                        style: drop_of(id).style,
                        is_shown: has_started,
                    }
                }
                for tool in TOOL_META.iter() {
                    Edge {
                        key: "{tool.id.value()}",
                        axis: branch_of(tool.id).axis,
                        style: branch_of(tool.id).style,
                        is_shown: is_tool_used(&run, tool.id),
                        is_active: is_tool_live(&run, tool.id),
                    }
                }
                for call in run.calls.iter() {
                    CallDots {
                        key: "{call.id}",
                        style: call_dot_style_of(&run, call),
                        way: dot_way_of(call.status),
                    }
                }
                for (id, agent) in placed_agents_of(&run) {
                    AgentNode {
                        key: "{id.value()}",
                        agent: agent.clone(),
                        id,
                        label: node_label_of(&run, agent, id),
                        is_picked: focus == Some(id.value()),
                        is_dimmed: is_node_dimmed(focus, id.value(), run.status),
                        on_focus_agent,
                    }
                }
                for tool in used_tools {
                    ToolNode {
                        key: "{tool.id.value()}",
                        tool,
                        is_dimmed: is_other_owner(focus, tool_owner_of(tool.id)),
                    }
                }
            }
            p { class: "text-muted-foreground text-xs leading-5",
                "A dot goes out along an edge for each call and comes back with its result. Pick an agent to follow it on every panel."
            }
        }
    }
}
