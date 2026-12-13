use std::collections::HashMap;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{GitBranchIcon, HistoryIcon, UserIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, SeriesSlot, ToolCall, series_color_of,
};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::motion_presets::{row_presence_of, slow_spring_of};
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

/// How the agent's branch joins main.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    Current,
    Merge,
    Rebase,
    Squash,
}

/// An agent that writes commits, in its series colour.
#[derive(Clone, Copy, PartialEq, Eq)]
struct GraphAgent {
    name: &'static str,
    series: SeriesSlot,
}

/// A commit of the graph.
#[derive(Clone, PartialEq)]
struct GraphCommit {
    id: &'static str,
    message: String,
    lane: usize,
    parents: Vec<&'static str>,
    minutes_ago: i64,
    agent: Option<GraphAgent>,
    /// The model the agent wrote the commit with, drawn neutral beside the
    /// agent colours.
    model_brand: Option<BrandSlug>,
    model_name: Option<&'static str>,
    author: Option<&'static str>,
    is_checkpoint: bool,
}

/// A branch drawn in its own column.
#[derive(Clone, Copy)]
struct GraphLane {
    branch: &'static str,
    color: &'static str,
}

/// A commit placed in the graph.
#[derive(Clone, PartialEq)]
struct GraphNode {
    commit: GraphCommit,
    lane: usize,
    row: usize,
    is_preview: bool,
    is_ghost: bool,
}

/// The commits a strategy shows, and the ones it folds away.
#[derive(Clone, Default, PartialEq)]
struct GraphView {
    nodes: Vec<GraphNode>,
    ghosts: Vec<GraphNode>,
}

/// A line from a commit to its parent.
#[derive(Clone, PartialEq)]
struct Edge {
    key: String,
    path: String,
    color: &'static str,
    is_preview: bool,
}

const ROW_HEIGHT: i64 = 40;

const LANE_GAP: i64 = 18;

const LANE_PAD: i64 = 12;

const DOT_RADIUS: &str = "4.5";

const CODER: GraphAgent = GraphAgent {
    name: "Coder",
    series: SeriesSlot::Five,
};

const WRITER: GraphAgent = GraphAgent {
    name: "Writer",
    series: SeriesSlot::Three,
};

const LANES: [GraphLane; 3] = [
    GraphLane {
        branch: "main",
        color: "var(--muted-foreground)",
    },
    GraphLane {
        branch: "coder/flat-fee",
        color: series_color_of(SeriesSlot::Five),
    },
    GraphLane {
        branch: "writer/notice",
        color: series_color_of(SeriesSlot::Three),
    },
];

const FEATURE_LANE: usize = 1;

const LIVE_ID: &str = "c4";

const APPLYING_MS: u64 = 700;

const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const STRATEGIES_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: OPACITY_DEFAULT,
    exit_delay: 0.0,
};

fn lane_of(index: usize) -> GraphLane {
    let lane = LANES.get(index);
    lane.copied().unwrap_or(LANES[0])
}

fn x_of(lane: usize) -> i64 {
    let offset = lane as i64 * LANE_GAP;
    LANE_PAD + offset
}

fn y_of(row: usize) -> i64 {
    let top = row as i64 * ROW_HEIGHT;
    top + ROW_HEIGHT / 2
}

fn sorted_by_newest(commits: Vec<GraphCommit>) -> Vec<GraphCommit> {
    let mut sorted = commits;
    sorted.sort_by_key(|commit| commit.minutes_ago);
    sorted
}

fn nodes_of(commits: Vec<GraphCommit>, is_preview: impl Fn(&str) -> bool) -> Vec<GraphNode> {
    let placed = commits
        .into_iter()
        .enumerate()
        .map(|(row, commit)| GraphNode {
            lane: commit.lane,
            row,
            is_preview: is_preview(commit.id),
            is_ghost: false,
            commit,
        });
    placed.collect()
}

fn never_preview(_id: &str) -> bool {
    false
}

fn on_lane(history: &[GraphCommit], lane: usize) -> Vec<GraphCommit> {
    let kept = history.iter().filter(|commit| commit.lane == lane);
    kept.cloned().collect()
}

fn off_feature_lane(history: &[GraphCommit]) -> Vec<GraphCommit> {
    let kept = history.iter().filter(|commit| commit.lane != FEATURE_LANE);
    kept.cloned().collect()
}

fn feature_commits_of(history: &[GraphCommit]) -> Vec<GraphCommit> {
    let feature = on_lane(history, FEATURE_LANE);
    sorted_by_newest(feature)
}

fn main_tip_of(history: &[GraphCommit]) -> Option<GraphCommit> {
    let main = on_lane(history, 0);
    let sorted = sorted_by_newest(main);
    sorted.into_iter().next()
}

fn mark_commit(id: &'static str, message: String, parents: Vec<&'static str>) -> GraphCommit {
    GraphCommit {
        id,
        message,
        lane: 0,
        parents,
        minutes_ago: -1,
        agent: None,
        model_brand: None,
        model_name: None,
        author: None,
        is_checkpoint: false,
    }
}

fn merge_commit_of(history: &[GraphCommit]) -> Option<GraphCommit> {
    let feature = feature_commits_of(history);
    let feature_tip = feature.first()?;
    let main_tip = main_tip_of(history)?;
    let message = "Merge coder/flat-fee into main".to_string();
    let parents = vec![main_tip.id, feature_tip.id];
    let merge = GraphCommit {
        author: Some("You"),
        ..mark_commit("merge", message, parents)
    };
    Some(merge)
}

fn squash_commit_of(history: &[GraphCommit]) -> Option<GraphCommit> {
    let feature = feature_commits_of(history);
    let main_tip = main_tip_of(history)?;
    if feature.is_empty() {
        return None;
    }
    let commits = count_of(feature.len(), "commit", None);
    let message = format!("Bill bulk pallets at a flat fee ({commits})");
    let squash = GraphCommit {
        agent: Some(CODER),
        model_brand: Some(BrandSlug::Claude),
        model_name: Some("Claude Sonnet"),
        ..mark_commit("squash", message, vec![main_tip.id])
    };
    Some(squash)
}

/// Rebased commits keep their messages and authors but move onto main,
/// each on the one before it.
fn rebased_of(history: &[GraphCommit]) -> Vec<GraphCommit> {
    let feature = feature_commits_of(history);
    let Some(main_tip) = main_tip_of(history) else {
        return Vec::new();
    };
    let mut rebased = Vec::new();
    let mut parent_id = main_tip.id;
    for commit in feature.into_iter().rev() {
        let id = commit.id;
        let moved = GraphCommit {
            lane: 0,
            parents: vec![parent_id],
            ..commit
        };
        rebased.push(moved);
        parent_id = id;
    }
    rebased.reverse();
    rebased
}

fn current_view_of(history: &[GraphCommit]) -> GraphView {
    let sorted = sorted_by_newest(history.to_vec());
    let nodes = nodes_of(sorted, never_preview);
    GraphView {
        nodes,
        ghosts: Vec::new(),
    }
}

fn merge_view_of(history: &[GraphCommit]) -> GraphView {
    let Some(merge) = merge_commit_of(history) else {
        return current_view_of(history);
    };
    let merge_id = merge.id;
    let mut commits = vec![merge];
    let sorted = sorted_by_newest(history.to_vec());
    commits.extend(sorted);
    let nodes = nodes_of(commits, |id| id == merge_id);
    GraphView {
        nodes,
        ghosts: Vec::new(),
    }
}

fn rebase_view_of(history: &[GraphCommit]) -> GraphView {
    let rebased = rebased_of(history);
    if rebased.is_empty() {
        return current_view_of(history);
    }
    let rebased_ids: Vec<&str> = rebased.iter().map(|commit| commit.id).collect();
    let others = off_feature_lane(history);
    let mut commits = rebased;
    commits.extend(sorted_by_newest(others));
    let nodes = nodes_of(commits, |id| rebased_ids.contains(&id));
    GraphView {
        nodes,
        ghosts: Vec::new(),
    }
}

fn ghost_of(commit: GraphCommit) -> GraphNode {
    GraphNode {
        commit,
        lane: 0,
        row: 0,
        is_preview: false,
        is_ghost: true,
    }
}

fn squash_view_of(history: &[GraphCommit]) -> GraphView {
    let Some(squash) = squash_commit_of(history) else {
        return current_view_of(history);
    };
    let squash_id = squash.id;
    let feature = feature_commits_of(history);
    let others = off_feature_lane(history);
    let mut commits = vec![squash];
    commits.extend(sorted_by_newest(others));
    let ghosts = feature.into_iter().map(ghost_of).collect();
    let nodes = nodes_of(commits, |id| id == squash_id);
    GraphView { nodes, ghosts }
}

fn view_of(history: &[GraphCommit], strategy: Strategy) -> GraphView {
    match strategy {
        Strategy::Merge => merge_view_of(history),
        Strategy::Rebase => rebase_view_of(history),
        Strategy::Squash => squash_view_of(history),
        Strategy::Current => current_view_of(history),
    }
}

fn committed_now(commit: GraphCommit, history: &[GraphCommit]) -> Vec<GraphCommit> {
    let now = GraphCommit {
        minutes_ago: 0,
        ..commit
    };
    let mut applied = vec![now];
    applied.extend_from_slice(history);
    applied
}

fn applied_history_of(history: &[GraphCommit], strategy: Strategy) -> Vec<GraphCommit> {
    if strategy == Strategy::Merge {
        let Some(merge) = merge_commit_of(history) else {
            return history.to_vec();
        };
        return committed_now(merge, history);
    }
    if strategy == Strategy::Rebase {
        let mut applied = rebased_of(history);
        applied.extend(off_feature_lane(history));
        return applied;
    }
    if strategy == Strategy::Squash {
        let others = off_feature_lane(history);
        let Some(squash) = squash_commit_of(history) else {
            return others;
        };
        return committed_now(squash, &others);
    }
    history.to_vec()
}

/// Every edge has the same shape (move, line, curve, line), so a path can
/// morph into any other: a fork bends just above its parent, a merge just
/// below its child, and a straight edge keeps its bend flat.
fn edge_path_of(child: &GraphNode, parent: &GraphNode) -> String {
    let x1 = x_of(child.lane);
    let y1 = y_of(child.row);
    let x2 = x_of(parent.lane);
    let y2 = y_of(parent.row);
    let half_row = ROW_HEIGHT / 2;
    let is_fork = child.lane > parent.lane;
    let is_merge = child.lane < parent.lane;
    if is_fork {
        let bend_top = y2 - ROW_HEIGHT;
        let bend_middle = y2 - half_row;
        return format!(
            "M {x1} {y1} L {x1} {bend_top} C {x1} {bend_middle} {x2} {bend_middle} {x2} {y2} L {x2} {y2}"
        );
    }
    if is_merge {
        let bend_middle = y1 + half_row;
        let bend_end = y1 + ROW_HEIGHT;
        return format!(
            "M {x1} {y1} L {x1} {y1} C {x1} {bend_middle} {x2} {bend_middle} {x2} {bend_end} L {x2} {y2}"
        );
    }
    format!("M {x1} {y1} L {x1} {y1} C {x1} {y1} {x2} {y2} {x2} {y2} L {x2} {y2}")
}

fn edge_of(node: &GraphNode, parent: &GraphNode) -> Edge {
    let branch_lane = node.lane.max(parent.lane);
    let color = lane_of(branch_lane).color;
    let key = format!("{}-{}", node.commit.id, parent.commit.id);
    Edge {
        key,
        path: edge_path_of(node, parent),
        color,
        is_preview: node.is_preview,
    }
}

fn edges_of(nodes: &[GraphNode]) -> Vec<Edge> {
    let by_id: HashMap<&str, &GraphNode> =
        nodes.iter().map(|node| (node.commit.id, node)).collect();
    let mut edges = Vec::new();
    for node in nodes {
        for parent_id in &node.commit.parents {
            let Some(parent) = by_id.get(parent_id) else {
                continue;
            };
            edges.push(edge_of(node, parent));
        }
    }
    edges
}

fn tips_of(nodes: &[GraphNode]) -> HashMap<usize, &'static str> {
    let mut tips = HashMap::new();
    for node in nodes {
        tips.entry(node.lane).or_insert(node.commit.id);
    }
    tips
}

fn graph_width_of() -> i64 {
    let last_lane = LANES.len() - 1;
    let lanes_width = x_of(last_lane);
    lanes_width + LANE_PAD
}

fn graph_height_of(view: &GraphView) -> i64 {
    view.nodes.len() as i64 * ROW_HEIGHT
}

fn dot_stroke_of(node: &GraphNode) -> Option<&'static str> {
    if node.is_preview {
        return Some("3 2");
    }
    None
}

fn dot_fill_of(node: &GraphNode, color: &'static str) -> &'static str {
    let is_hollow = node.is_preview || node.commit.is_checkpoint;
    if is_hollow {
        return "var(--card)";
    }
    color
}

fn edge_dash_of(is_preview: bool) -> Option<&'static str> {
    if is_preview {
        return Some("3 3");
    }
    None
}

fn ghost_opacity_of(is_ghost: bool) -> f64 {
    if is_ghost {
        return 0.0;
    }
    1.0
}

/// Fades in and out, gliding with `glide`, to `opacity` at rest.
fn graph_motion_of(opacity: f64, glide: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: FADED,
        animate: Target {
            opacity: Some(opacity),
            ..Target::NONE
        },
        exit: FADED,
        transition: glide,
        delay: 0.0,
        exit_transition: glide,
        exit_delay: 0.0,
    }
}

fn dots_of(view: &GraphView) -> Vec<GraphNode> {
    let mut dots = view.ghosts.clone();
    dots.extend(view.nodes.iter().cloned());
    dots
}

/// The latest item of the row `key`, or `fallback` once it has gone.
fn latest_of<K: PartialEq, T>(rows: Vec<PresenceItem<K, T>>, key: &K, fallback: T) -> T {
    let row = rows.into_iter().find(|row| &row.key == key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

/// An edge, fading in and out. It takes its new path at once, where
/// motion glides from the old one.
#[component]
fn EdgePath(edge: Signal<Edge>, presence: PresenceRow, glide: Signal<Transition>) -> impl IntoView {
    let motion = Signal::derive(move || graph_motion_of(1.0, glide.get()));
    let presence = use_row_presence(presence, motion);
    let stroke = move || edge.get().color;
    let dash = move || edge_dash_of(edge.get().is_preview);
    let path = move || edge.get().path;
    view! {
        <path
            fill="none"
            stroke=stroke
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-dasharray=dash
            d=path
            style=move || presence.style()
            node_ref=presence.node()
        ></path>
    }
}

/// A commit's dot, fading in and out. It takes its new place at once,
/// where motion glides from the old one.
#[component]
fn CommitDot(
    node: Signal<GraphNode>,
    presence: PresenceRow,
    glide: Signal<Transition>,
) -> impl IntoView {
    let motion = Signal::derive(move || {
        let opacity = ghost_opacity_of(node.get().is_ghost);
        graph_motion_of(opacity, glide.get())
    });
    let presence = use_row_presence(presence, motion);
    let color = move || lane_of(node.get().lane).color;
    let fill = move || {
        let current = node.get();
        let lane = lane_of(current.lane);
        dot_fill_of(&current, lane.color)
    };
    let dash = move || dot_stroke_of(&node.get());
    let cx = move || x_of(node.get().lane).to_string();
    let cy = move || y_of(node.get().row).to_string();
    view! {
        <circle
            r=DOT_RADIUS
            fill=fill
            stroke=color
            stroke-width="1.75"
            stroke-dasharray=dash
            cx=cx
            cy=cy
            style=move || presence.style()
            node_ref=presence.node()
        ></circle>
    }
}

/// The lanes, edges and dots of the commits beside the list.
#[component]
fn BranchGraph(view: Signal<GraphView>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let glide = Signal::derive(move || slow_spring_of(should_reduce_motion.get()));
    let edges = Signal::derive(move || view.with(|shown| edges_of(&shown.nodes)));
    let dots = Signal::derive(move || view.with(dots_of));
    let edge_rows = use_presence_list(edges, |edge: &Edge| edge.key.clone(), PresenceMode::Sync);
    let dot_rows = use_presence_list(dots, |node: &GraphNode| node.commit.id, PresenceMode::Sync);
    let width = graph_width_of().to_string();
    let height = move || view.with(graph_height_of).to_string();
    view! {
        <svg
            aria-hidden="true"
            width=width
            height=height
            class="absolute start-0 top-0 overflow-visible"
        >
            <For each=move || edge_rows.rows() key=|row| row.key.clone() let:row>
                {
                    let key = row.key.clone();
                    let first = row.item.clone();
                    let edge = Signal::derive(move || latest_of(edge_rows.rows(), &key, first.clone()));
                    view! { <EdgePath edge=edge presence=row.presence glide=glide /> }
                }
            </For>
            <For each=move || dot_rows.rows() key=|row| row.key let:row>
                {
                    let key = row.key;
                    let first = row.item.clone();
                    let node = Signal::derive(move || latest_of(dot_rows.rows(), &key, first.clone()));
                    view! { <CommitDot node=node presence=row.presence glide=glide /> }
                }
            </For>
        </svg>
    }
    .into_any()
}

fn time_label_of(minutes_ago: i64) -> String {
    if minutes_ago <= 0 {
        return "now".to_string();
    }
    if minutes_ago < 60 {
        return format!("{minutes_ago} min");
    }
    let hours = minutes_ago / 60;
    format!("{hours} h")
}

fn author_mark_of(commit: &GraphCommit) -> AnyView {
    let Some(agent) = commit.agent else {
        return view! {
            <span class="keycap-3d text-muted-foreground inline-flex size-5 shrink-0 items-center justify-center rounded-[5px]">
                <UserIcon class="size-3" />
            </span>
        }
        .into_any();
    };
    let color = series_color_of(agent.series);
    view! { <MeshTile seed=agent.name color=color /> }.into_any()
}

fn author_words_of(commit: &GraphCommit) -> String {
    let Some(agent) = commit.agent else {
        let author = commit.author.unwrap_or("a person");
        return format!("by {author}");
    };
    let Some(model) = commit.model_name else {
        return format!("by {}", agent.name);
    };
    format!("by {} with {model}", agent.name)
}

fn tip_branch_of(tips: &HashMap<usize, &'static str>, node: &GraphNode) -> Option<&'static str> {
    let tip_id = tips.get(&node.lane);
    let is_tip = tip_id == Some(&node.commit.id);
    if !is_tip {
        return None;
    }
    let lane = lane_of(node.lane);
    Some(lane.branch)
}

/// A commit with its author, its branch when it is the tip, and its age.
#[component]
fn CommitRow(
    node: GraphNode,
    tip_branch: Option<&'static str>,
    can_restore: bool,
    on_restore: Callback<&'static str>,
) -> impl IntoView {
    let commit = node.commit.clone();
    let tip_lane = lane_of(node.lane);
    let shows_restore = commit.is_checkpoint && can_restore;
    let author = author_mark_of(&commit);
    let author_words = author_words_of(&commit);
    let tip = tip_branch.map(|branch| {
        view! {
            <Chip color=tip_lane.color class="hidden max-w-32 @md:inline-flex">
                <GitBranchIcon />
                <span class="truncate">{branch}</span>
            </Chip>
        }
    });
    let checkpoint = commit
        .is_checkpoint
        .then(|| view! { <span class="sr-only">", checkpoint"</span> });
    let preview = node.is_preview.then(|| {
        view! {
            <span class="text-muted-foreground hairline-border border-foreground/25 shrink-0 rounded-md border-dashed px-1.5 text-[11px]">
                "Preview"
            </span>
        }
    });
    let brand = commit
        .model_brand
        .map(|brand| view! { <BrandTile brand=brand size=BrandTileSize::Sm /> });
    let commit_id = commit.id;
    let restore_label = format!("Restore to the checkpoint {}", commit.message);
    let restore = move |_: ev::MouseEvent| on_restore.run(commit_id);
    let restore_button = shows_restore.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=restore
                class="text-muted-foreground h-7 px-2"
                attr:aria-label=restore_label
            >
                <HistoryIcon class="size-3.5" />
                <span class="hidden @sm:inline">"Restore"</span>
            </Button>
        }
    });
    let time_label = time_label_of(commit.minutes_ago);
    view! {
        <div class="flex h-10 min-w-0 items-center gap-2">
            {author}
            {tip}
            <span class="min-w-0 flex-1 truncate text-[13px]">
                {commit.message} <span class="sr-only">", " {author_words}</span> {checkpoint}
            </span>
            {preview}
            {brand}
            {restore_button}
            <span class="text-muted-foreground hidden w-12 shrink-0 text-end text-xs tabular-nums @sm:inline">
                {time_label}
            </span>
        </div>
    }
    .into_any()
}

/// A row of the list, entering and leaving, sliding to its new place.
#[component]
fn CommitItem(
    node: Signal<GraphNode>,
    tips: Memo<HashMap<usize, &'static str>>,
    presence: PresenceRow,
    #[prop(into)] can_restore: Signal<bool>,
    on_restore: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let row = move || {
        let current = node.get();
        let tip_branch = tips.with(|all| tip_branch_of(all, &current));
        view! {
            <CommitRow
                node=current
                tip_branch=tip_branch
                can_restore=can_restore.get()
                on_restore=on_restore
            />
        }
    };
    view! {
        <li class="overflow-hidden ps-2" style=move || presence.style() node_ref=presence.node()>
            {row}
        </li>
    }
}

fn strategy_value_of(strategy: Strategy) -> &'static str {
    match strategy {
        Strategy::Current => "current",
        Strategy::Merge => "merge",
        Strategy::Rebase => "rebase",
        Strategy::Squash => "squash",
    }
}

fn strategy_from(value: &str) -> Strategy {
    match value {
        "merge" => Strategy::Merge,
        "rebase" => Strategy::Rebase,
        "squash" => Strategy::Squash,
        _ => Strategy::Current,
    }
}

fn strategies() -> Vec<Segment> {
    vec![
        Segment::new("current", "Now"),
        Segment::new("merge", "Merge"),
        Segment::new("rebase", "Rebase"),
        Segment::new("squash", "Squash"),
    ]
}

fn strategy_verb_of(strategy: Strategy) -> &'static str {
    match strategy {
        Strategy::Current => "",
        Strategy::Merge => "merge",
        Strategy::Rebase => "rebase",
        Strategy::Squash => "squash",
    }
}

fn apply_labels_of(strategy: Strategy) -> MorphLabels {
    let verb = strategy_verb_of(strategy);
    let idle = format!("Apply {verb}");
    MorphLabels::new(idle, "Applying", "Applied")
}

fn preview_line_of(strategy: Strategy, feature_count: usize) -> String {
    let commits = count_of(feature_count, "commit", None);
    match strategy {
        Strategy::Merge => format!("A merge commit joins {commits} of coder/flat-fee to main"),
        Strategy::Rebase => format!("{commits} move onto the tip of main, one after the other"),
        Strategy::Squash => format!("{commits} fold into one commit on main"),
        Strategy::Current => "Pick a strategy to preview it".to_string(),
    }
}

fn person_commit(
    id: &'static str,
    message: &str,
    lane: usize,
    parents: Vec<&'static str>,
    minutes_ago: i64,
    author: &'static str,
) -> GraphCommit {
    GraphCommit {
        id,
        message: message.to_string(),
        lane,
        parents,
        minutes_ago,
        agent: None,
        model_brand: None,
        model_name: None,
        author: Some(author),
        is_checkpoint: false,
    }
}

fn agent_commit(
    id: &'static str,
    message: &str,
    lane: usize,
    parents: Vec<&'static str>,
    minutes_ago: i64,
    agent: GraphAgent,
) -> GraphCommit {
    let (model_brand, model_name) = model_of(agent);
    GraphCommit {
        id,
        message: message.to_string(),
        lane,
        parents,
        minutes_ago,
        agent: Some(agent),
        model_brand: Some(model_brand),
        model_name: Some(model_name),
        author: None,
        is_checkpoint: false,
    }
}

/// The model each agent of the demo writes with.
fn model_of(agent: GraphAgent) -> (BrandSlug, &'static str) {
    if agent == WRITER {
        return (BrandSlug::OpenAi, "GPT mini");
    }
    (BrandSlug::Claude, "Claude Sonnet")
}

fn base_history() -> Vec<GraphCommit> {
    let checkpoint = GraphCommit {
        is_checkpoint: true,
        ..agent_commit(
            "c2",
            "Bill bulk orders at the flat fee",
            1,
            vec!["c1"],
            21,
            CODER,
        )
    };
    vec![
        person_commit(
            "m1",
            "Set up the billing module",
            0,
            Vec::new(),
            180,
            "Dana Reyes",
        ),
        person_commit(
            "m2",
            "Add tiered pallet rates",
            0,
            vec!["m1"],
            95,
            "Dana Reyes",
        ),
        agent_commit("c1", "Add the flat fee constant", 1, vec!["m2"], 42, CODER),
        person_commit(
            "m3",
            "Bill shipping by pallet count",
            0,
            vec!["m2"],
            30,
            "Tomás Ferreira",
        ),
        checkpoint,
        agent_commit("w1", "Draft the customer notice", 2, vec!["m3"], 14, WRITER),
        agent_commit(
            "c3",
            "Cover the flat fee with tests",
            1,
            vec!["c2"],
            8,
            CODER,
        ),
        agent_commit("w2", "Add the announcement date", 2, vec!["w1"], 4, WRITER),
    ]
}

fn live_commit() -> GraphCommit {
    agent_commit(
        LIVE_ID,
        "Rename tiers to pallet tiers",
        1,
        vec!["c3"],
        0,
        CODER,
    )
}

fn step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn script() -> Vec<RunScriptStep> {
    let live = live_commit();
    let call = ToolCall {
        id: LIVE_ID.to_string(),
        tool: "git_commit".to_string(),
        label: live.message,
        status: CallStatus::Done,
        ..ToolCall::default()
    };
    vec![
        step(2600, RunEvent::RunStarted { title: None }),
        step(0, RunEvent::CallStarted(call)),
        step(0, RunEvent::RunFinished(RunOutcome::Done)),
    ]
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "branch-graph".to_string(),
        title: "coder/flat-fee".to_string(),
        ..RunSnapshot::default()
    }
}

fn has_live_commit(run: &RunSnapshot) -> bool {
    run.calls.iter().any(|call| call.id == LIVE_ID)
}

fn history_with_live(run: &RunSnapshot) -> Vec<GraphCommit> {
    let mut history = base_history();
    let is_live = has_live_commit(run);
    if is_live {
        history.push(live_commit());
    }
    history
}

fn later_commits_of(history: &[GraphCommit], checkpoint_id: Option<&str>) -> Vec<GraphCommit> {
    let feature = feature_commits_of(history);
    let checkpoint = feature
        .iter()
        .find(|commit| Some(commit.id) == checkpoint_id);
    let Some(checkpoint) = checkpoint else {
        return Vec::new();
    };
    let limit = checkpoint.minutes_ago;
    let later = feature.iter().filter(|commit| commit.minutes_ago < limit);
    later.cloned().collect()
}

fn restore_target_of(history: &[GraphCommit], restore_id: Option<&str>) -> Option<GraphCommit> {
    let found = history.iter().find(|commit| Some(commit.id) == restore_id);
    found.cloned()
}

/// Asks before moving the branch back to a checkpoint.
#[component]
fn RestorePanel(
    target: GraphCommit,
    later_count: usize,
    on_confirm: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let later = count_of(later_count, "later commit", None);
    let confirm = move |_: ev::MouseEvent| on_confirm.run(());
    let cancel = move |_: ev::MouseEvent| on_cancel.run(());
    view! {
        <div class="bg-warning/10 flex flex-col gap-2 rounded-lg p-3 @md:flex-row @md:items-center">
            <p class="text-warning-foreground min-w-0 flex-1 text-xs leading-5">
                "Restore coder/flat-fee to \u{201c}" {target.message} "\u{201d}? " {later}
                " move to backup/flat-fee."
            </p>
            <span class="flex shrink-0 items-center gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=confirm
                >
                    <HistoryIcon />
                    "Restore"
                </Button>
                <Button r#type="button" size=ButtonSize::Sm variant=ButtonVariant::Ghost on_click=cancel>
                    "Cancel"
                </Button>
            </span>
        </div>
    }
}

fn footer_line_of(is_integrated: bool, preview_line: String) -> String {
    if is_integrated {
        return "coder/flat-fee is in main".to_string();
    }
    preview_line
}

/// An agent's branch beside main as a commit graph: each merge strategy
/// previews where the commits would land before it is applied, and a
/// checkpoint can take the branch back. Commits fade in and out and the
/// rows slide to their new places; edges and dots take their new places at
/// once, where motion glides them.
#[component]
pub fn Review07() -> impl IntoView {
    let own_history = RwSignal::new(None::<Vec<GraphCommit>>);
    let strategy = RwSignal::new(Strategy::Current);
    let apply_state = RwSignal::new(MorphState::Idle);
    let restore_id = RwSignal::new(None::<&'static str>);
    let is_integrated = RwSignal::new(false);
    let notice = RwSignal::new(String::new());
    let root = NodeRef::<Div>::new();
    let is_in_view = use_in_view(root, 0.3);
    let should_reduce_motion = use_prefers_reduced_motion();
    let timeouts = use_timeouts();
    let is_frozen = Signal::derive(move || own_history.with(Option::is_some));
    let is_script_active = Signal::derive(move || {
        let is_shown = is_in_view.get();
        let is_free = !is_frozen.get();
        is_shown && is_free
    });
    let options = RunScriptOptions {
        is_active: is_script_active,
        ..RunScriptOptions::new(initial_run())
    };
    let run = use_run_script(script(), options);
    let snapshot = run.snapshot;
    let restart = run.restart;
    let history = Memo::new(move |_| {
        let own = own_history.get();
        own.unwrap_or_else(|| snapshot.with(history_with_live))
    });
    let restore_target = Memo::new(move |_| {
        let id = restore_id.get();
        history.with(|all| restore_target_of(all, id))
    });
    let view = Memo::new(move |_| history.with(|all| view_of(all, strategy.get())));
    let feature_count = Memo::new(move |_| history.with(|all| feature_commits_of(all).len()));
    let is_previewing = Memo::new(move |_| strategy.get() != Strategy::Current);
    let shows_strategies = Signal::derive(move || {
        let can_integrate = feature_count.get() > 0;
        let is_open = !is_integrated.get();
        can_integrate && is_open
    });
    let can_restore = Signal::derive(move || {
        let is_current = !is_previewing.get();
        let is_open = !is_integrated.get();
        is_current && is_open
    });
    let later_count = Memo::new(move |_| {
        let id = restore_id.get();
        history.with(|all| later_commits_of(all, id).len())
    });
    let slide = use_layout_slide();
    let drawn = RwSignal::new(view.get_untracked());
    // Effects run after mount, and never on the server. The rows are
    // measured before the page shows the new graph, then slide there.
    Effect::new(move |_| {
        let next = view.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        let glide = slow_spring_of(reduce);
        slide.slide_on_change(glide, reduce);
        drawn.set(next);
    });
    let drawn_view = Signal::from(drawn);
    let tips = Memo::new(move |_| drawn.with(|shown| tips_of(&shown.nodes)));
    let nodes = Signal::derive(move || drawn.with(|shown| shown.nodes.clone()));
    let rows = use_presence_list(nodes, |node: &GraphNode| node.commit.id, PresenceMode::Sync);
    let strategies_presence = use_presence(shows_strategies, STRATEGIES_FADE);
    let strategy_value = Signal::derive(move || strategy_value_of(strategy.get()).to_string());
    let change_strategy = Callback::new(move |value: String| {
        let next = strategy_from(&value);
        strategy.set(next);
        restore_id.set(None);
        apply_state.set(MorphState::Idle);
        let line = preview_line_of(next, feature_count.get_untracked());
        notice.set(line);
    });
    let apply = move |_: ev::MouseEvent| {
        if !is_previewing.get_untracked() {
            return;
        }
        apply_state.set(MorphState::Busy);
        let picked = strategy.get_untracked();
        let current = history.get_untracked();
        let finish = move || {
            let applied = applied_history_of(&current, picked);
            own_history.set(Some(applied));
            apply_state.set(MorphState::Done);
            is_integrated.set(true);
            strategy.set(Strategy::Current);
            let verb = strategy_verb_of(picked);
            notice.set(format!("Applied the {verb}: coder/flat-fee is in main"));
        };
        timeouts.schedule(finish, APPLYING_MS);
    };
    let ask_restore = Callback::new(move |commit_id: &'static str| restore_id.set(Some(commit_id)));
    let confirm_restore = Callback::new(move |()| {
        let id = restore_id.get_untracked();
        if id.is_none() {
            return;
        }
        let current = history.get_untracked();
        let later = later_commits_of(&current, id);
        let later_ids: Vec<&str> = later.iter().map(|commit| commit.id).collect();
        let kept = current
            .into_iter()
            .filter(|commit| !later_ids.contains(&commit.id));
        own_history.set(Some(kept.collect()));
        restore_id.set(None);
        let moved = count_of(later_ids.len(), "commit", None);
        notice.set(format!(
            "Restored coder/flat-fee. {moved} kept on backup/flat-fee"
        ));
    });
    let cancel_restore = Callback::new(move |()| restore_id.set(None));
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        own_history.set(None);
        strategy.set(Strategy::Current);
        apply_state.set(MorphState::Idle);
        restore_id.set(None);
        is_integrated.set(false);
        notice.set(String::new());
        restart.run(());
    });
    use_kept_height(root);
    let graph_width = graph_width_of();
    let graph_style = format!("padding-inline-start:{graph_width}px");
    let list_style = move || {
        let height = drawn.with(graph_height_of);
        format!("min-height:{height}px")
    };
    let labels = Signal::derive(move || apply_labels_of(strategy.get()));
    let footer_line = move || {
        let line = preview_line_of(strategy.get(), feature_count.get());
        footer_line_of(is_integrated.get(), line)
    };
    let footer = move || {
        view! {
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2 px-1">
                <p class="text-muted-foreground min-w-0 flex-1 text-xs">{footer_line}</p>
                <ReplayButton is_shown=is_frozen on_replay=replay label="Start over" />
                <Show when=move || is_previewing.get()>
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        state=apply_state
                        labels=labels
                        on_click=apply
                    />
                </Show>
            </div>
        }
    };
    let panel = move || {
        let Some(target) = restore_target.get() else {
            return footer().into_any();
        };
        view! {
            <RestorePanel
                target=target
                later_count=later_count.get()
                on_confirm=confirm_restore
                on_cancel=cancel_restore
            />
        }
        .into_any()
    };
    view! {
        <div
            node_ref=root
            class="bg-card hairline-ring ring-border @container flex w-full max-w-[44rem] flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-1">
                <span class="flex items-center gap-2 text-[13px] font-medium">
                    <GitBranchIcon class="text-muted-foreground size-4" />
                    "coder/flat-fee into main"
                </span>
                <Show when=move || strategies_presence.is_mounted()>
                    <span
                        class="flex"
                        style=move || strategies_presence.style()
                        node_ref=strategies_presence.node()
                    >
                        <Segments
                            value=strategy_value
                            segments=strategies()
                            on_value_change=change_strategy
                            label="Preview a strategy"
                            class="w-64 max-w-full"
                        />
                    </span>
                </Show>
            </header>
            <div class="relative" style=graph_style>
                <BranchGraph view=drawn_view />
                <ul aria-label="Commits" class="flex flex-col" style=list_style node_ref=slide.node()>
                    <For each=move || rows.rows() key=|row| row.key let:row>
                        {
                            let key = row.key;
                            let first = row.item.clone();
                            let node = Signal::derive(move || latest_of(rows.rows(), &key, first.clone()));
                            view! {
                                <CommitItem
                                    node=node
                                    tips=tips
                                    presence=row.presence
                                    can_restore=can_restore
                                    on_restore=ask_restore
                                />
                            }
                        }
                    </For>
                </ul>
            </div>
            <AnimatedSize>{panel}</AnimatedSize>
            <LiveRegion message=notice />
        </div>
    }
    .into_any()
}
