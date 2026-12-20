use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, CircleXIcon, HandIcon};

use crate::components::lib::agent_run::{
    AgentStatus, CallStatus, RunSnapshot, RunStatus, ToolCall,
};
use crate::components::lib::words::count_of;

use super::agent_parts::{AgentTile, ToolTile, agent_status_word_of};
use super::data::{
    AGENT_ORDER, AgentId, BUS_Y, LEAD, NodePlace, TOOL_META, ToolId, ToolMeta, agent_place_of,
    tool_meta_of, tool_owner_of, tool_place_of,
};
use super::model::{agent_copy_of, calls_of_agent};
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

fn node_label_of(run: &RunSnapshot, id: AgentId) -> String {
    let agent = agent_copy_of(run, id);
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

fn call_ids_of(run: &RunSnapshot) -> Vec<String> {
    let ids = run.calls.iter().map(|call| call.id.clone());
    ids.collect()
}

fn call_status_of(run: &RunSnapshot, id: &str) -> CallStatus {
    let call = run.calls.iter().find(|call| call.id == id);
    call.map(|call| call.status).unwrap_or_default()
}

fn call_tool_of(run: &RunSnapshot, id: &str) -> ToolId {
    let call = run.calls.iter().find(|call| call.id == id);
    let tool = call.map(|call| call.tool.as_str()).unwrap_or_default();
    tool_meta_of(tool).id
}

fn status_mark_of(status: AgentStatus) -> AnyView {
    match status {
        AgentStatus::Done => view! {
            <span class=MARK_CORNER>
                <CircleCheckIcon class="text-success-foreground size-3.5" />
            </span>
        }
        .into_any(),
        AgentStatus::Waiting => view! {
            <span class=MARK_CORNER>
                <HandIcon class="text-warning-foreground size-3.5" />
            </span>
        }
        .into_any(),
        AgentStatus::Failed => view! {
            <span class=MARK_CORNER>
                <CircleXIcon class="text-destructive-ink size-3.5" />
            </span>
        }
        .into_any(),
        _ => ().into_any(),
    }
}

#[component]
fn Edge(
    spec: EdgeSpec,
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into, optional)] is_active: Signal<bool>,
) -> impl IntoView {
    let axis = spec.axis;
    let class = move || {
        let scale = edge_scale_of(axis, is_shown.get());
        let tone = edge_tone_of(is_active.get());
        cn(&[EDGE, edge_axis_of(axis), scale, tone])
    };
    view! { <span aria-hidden="true" style=spec.style class=class></span> }
}

/// A dot goes out along the edge when a call starts and comes back when it
/// ends. Both stop under a node, so nothing is left to clean.
#[component]
fn CallDots(run: Signal<RunSnapshot>, id: String) -> impl IntoView {
    let status_id = id.clone();
    let status = Memo::new(move |_| run.with(|run| call_status_of(run, &status_id)));
    let tool = run.with_untracked(|run| call_tool_of(run, &id));
    let order = run.with_untracked(|run| order_of(run, &id, tool));
    let style = dot_style_of(tool, order);
    let way = Memo::new(move |_| dot_way_of(status.get()));
    // Each way is its own element in React: turning back mounts a new dot.
    let dot = move || {
        way.get().map(|way| {
            let class = cn(&[DOT, dot_way_class_of(way)]);
            view! { <span aria-hidden="true" style=style.clone() class=class></span> }
        })
    };
    view! { <span>{dot}</span> }
}

#[component]
fn AgentNode(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    on_focus_agent: Callback<String>,
    id: AgentId,
) -> impl IntoView {
    let agent = Memo::new(move |_| run.with(|run| agent_copy_of(run, id)));
    let name = Memo::new(move |_| agent.with(|agent| agent.name.clone()));
    let series = Memo::new(move |_| agent.with(|agent| agent.series));
    let status = Memo::new(move |_| agent.with(|agent| agent.status));
    let run_status = Memo::new(move |_| run.with(|run| run.status));
    let is_picked = move || focus_agent_id.with(|focus| focus.as_deref() == Some(id.value()));
    let aria_pressed = move || is_picked().to_string();
    let label = move || run.with(|run| node_label_of(run, id));
    let class = move || {
        let is_dimmed = focus_agent_id
            .with(|focus| is_node_dimmed(focus.as_deref(), id.value(), run_status.get()));
        cn(&[NODE, AGENT_NODE, dim_of(is_dimmed)])
    };
    let tile_class = Signal::derive(move || {
        let ring = ring_of(status.get());
        let picked = picked_ring_of(is_picked());
        cn(&["transition-shadow duration-200", ring, picked])
    });
    let mark = move || status_mark_of(status.get());
    let style = place_style_of(agent_place_of(id));
    let pick = move |_: MouseEvent| on_focus_agent.run(id.value().to_string());

    view! {
        <button
            type="button"
            aria-pressed=aria_pressed
            aria-label=label
            on:click=pick
            style=style
            class=class
        >
            <span class="relative">
                <AgentTile name=name series=series class=tile_class />
                {mark}
            </span>
            <span class="bg-card rounded px-1 text-xs font-medium">{move || name.get()}</span>
        </button>
    }
}

#[component]
fn ToolNode(focus_agent_id: Signal<Option<String>>, tool: &'static ToolMeta) -> impl IntoView {
    let owner = tool_owner_of(tool.id);
    let class = move || {
        let is_dimmed = focus_agent_id.with(|focus| is_other_owner(focus.as_deref(), owner));
        cn(&[NODE, TOOL_NODE, dim_of(is_dimmed)])
    };
    let style = place_style_of(tool_place_of(tool.id));

    view! {
        <div style=style class=class>
            <ToolTile tool=tool />
            <span class="bg-card text-muted-foreground rounded px-1 text-xs">{tool.name}</span>
        </div>
    }
}

fn drop_edge_of(id: AgentId, has_started: Signal<bool>) -> AnyView {
    view! { <Edge spec=drop_of(id) is_shown=has_started /> }.into_any()
}

fn branch_edge_of(run: Signal<RunSnapshot>, tool: ToolId) -> AnyView {
    let is_used = Signal::derive(move || run.with(|run| is_tool_used(run, tool)));
    let is_live = Signal::derive(move || run.with(|run| is_tool_live(run, tool)));
    view! { <Edge spec=branch_of(tool) is_shown=is_used is_active=is_live /> }.into_any()
}

fn agent_node_of(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    on_focus_agent: Callback<String>,
    id: AgentId,
) -> AnyView {
    view! {
        <AgentNode run=run focus_agent_id=focus_agent_id on_focus_agent=on_focus_agent id=id />
    }
    .into_any()
}

fn tool_node_of(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    tool: &'static ToolMeta,
) -> AnyView {
    let is_used = move || run.with(|run| is_tool_used(run, tool.id));
    view! {
        <Show when=is_used>
            <ToolNode focus_agent_id=focus_agent_id tool=tool />
        </Show>
    }
    .into_any()
}

/// The agents and the tools they call, placed by shares of the stage, so
/// nothing is measured and the graph follows the width of its panel. An
/// edge draws itself when it is first used.
#[component]
pub fn Graph(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] focus_agent_id: Signal<Option<String>>,
    on_focus_agent: Callback<String>,
    class: &'static str,
) -> impl IntoView {
    let has_started = Signal::derive(move || run.with(|run| run.status != RunStatus::Idle));
    let meta_text = move || run.with(meta_text_of);
    let meta = move || {
        view! { <span class="text-muted-foreground text-xs tabular-nums">{meta_text}</span> }
    };
    let call_ids = move || run.with(call_ids_of);
    let drops: Vec<AnyView> = workers().map(|id| drop_edge_of(id, has_started)).collect();
    let tool_ids = TOOL_META.iter();
    let branches: Vec<AnyView> = tool_ids.map(|tool| branch_edge_of(run, tool.id)).collect();
    let agent_ids = AGENT_ORDER.iter();
    let agent_nodes: Vec<AnyView> = agent_ids
        .map(|id| agent_node_of(run, focus_agent_id, on_focus_agent, *id))
        .collect();
    let tools = TOOL_META.iter();
    let tool_nodes: Vec<AnyView> = tools
        .map(|tool| tool_node_of(run, focus_agent_id, tool))
        .collect();

    view! {
        <Panel panel="graph" title="Live graph" class=class meta=meta>
            <div class="[container-type:size] relative h-80">
                <Edge spec=spine() is_shown=has_started />
                <Edge spec=bus() is_shown=has_started />
                {drops}
                {branches}
                <For each=call_ids key=|id| id.clone() let:id>
                    <CallDots run=run id=id />
                </For>
                {agent_nodes}
                {tool_nodes}
            </div>
            <p class="text-muted-foreground text-xs leading-5">
                "A dot goes out along an edge for each call and comes back with its result. Pick an agent to follow it on every panel."
            </p>
        </Panel>
    }
}
