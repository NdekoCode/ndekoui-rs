use std::collections::HashMap;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::autoplay::{AutoplayOptions, use_autoplay};
use ndekoui_gpui::icons::{GitBranchIcon, HistoryIcon, UserIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    Current,
    Merge,
    Rebase,
    Squash,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct GraphAgent {
    name: &'static str,
    series: SeriesSlot,
}

#[derive(Clone, PartialEq)]
struct GraphCommit {
    id: &'static str,
    message: String,
    lane: usize,
    parents: Vec<&'static str>,
    minutes_ago: i64,
    agent: Option<GraphAgent>,
    model_brand: Option<BrandSlug>,
    model_name: Option<&'static str>,
    author: Option<&'static str>,
    is_checkpoint: bool,
}

#[derive(Clone, Copy)]
struct GraphLane {
    branch: &'static str,
    color: Hsla,
}

#[derive(Clone, PartialEq)]
struct GraphNode {
    commit: GraphCommit,
    lane: usize,
    row: usize,
    is_preview: bool,
    is_ghost: bool,
}

#[derive(Clone, Default, PartialEq)]
struct GraphView {
    nodes: Vec<GraphNode>,
    ghosts: Vec<GraphNode>,
}

#[derive(Clone, PartialEq)]
struct Edge {
    key: String,
    path: String,
    color: Hsla,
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

fn lanes() -> [GraphLane; 3] {
    [
        GraphLane {
            branch: "main",
            color: theme().muted_foreground,
        },
        GraphLane {
            branch: "coder/flat-fee",
            color: series_color_of(SeriesSlot::Five),
        },
        GraphLane {
            branch: "writer/notice",
            color: series_color_of(SeriesSlot::Three),
        },
    ]
}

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
    let lanes = lanes();
    let lane = lanes.get(index);
    lane.copied().unwrap_or(lanes[0])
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
    let last_lane = lanes().len() - 1;
    let lanes_width = x_of(last_lane);
    lanes_width + LANE_PAD
}

fn graph_height_of(view: &GraphView) -> i64 {
    view.nodes.len() as i64 * ROW_HEIGHT
}

fn dot_stroke_of(node: &GraphNode) -> &'static [f32] {
    if node.is_preview {
        return &[3.0, 2.0];
    }
    &[]
}

fn dot_fill_of(node: &GraphNode, color: Hsla) -> Hsla {
    let is_hollow = node.is_preview || node.commit.is_checkpoint;
    if is_hollow {
        return theme().card;
    }
    color
}

fn edge_dash_of(is_preview: bool) -> &'static [f32] {
    if is_preview {
        return &[3.0, 3.0];
    }
    &[]
}

fn ghost_opacity_of(is_ghost: bool) -> f64 {
    if is_ghost {
        return 0.0;
    }
    1.0
}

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
        Strategy::Merge => {
            format!("A merge commit joins {commits} of coder/flat-fee to main")
        }
        Strategy::Rebase => {
            format!("{commits} move onto the tip of main, one after the other")
        }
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

fn footer_line_of(is_integrated: bool, preview_line: String) -> String {
    if is_integrated {
        return "coder/flat-fee is in main".to_string();
    }
    preview_line
}

fn layout_key_of(view: &GraphView) -> String {
    let ids: Vec<&str> = view.nodes.iter().map(|node| node.commit.id).collect();
    ids.join(",")
}

fn edge_path(
    window: &mut Window,
    cx: &mut App,
    edge: Edge,
    presence: PresenceRow,
    glide: Transition,
) -> Shapes {
    let motion = graph_motion_of(1.0, glide);
    let presence = use_row_presence(window, cx, presence, motion);
    let dash = edge_dash_of(edge.is_preview);
    Shapes::new().shape(
        paint::path(&edge.path)
            .look(cn([
                Look::new().stroke_dash(dash),
                Look::new().stroke_width(px(1.75)),
                Look::new().stroke(edge.color),
                presence.look(),
            ]))
            .attribute("fill", "none")
            .attribute("stroke-linecap", "round"),
    )
}

fn commit_dot(
    window: &mut Window,
    cx: &mut App,
    node: GraphNode,
    presence: PresenceRow,
    glide: Transition,
) -> Shapes {
    let opacity = ghost_opacity_of(node.is_ghost);
    let motion = graph_motion_of(opacity, glide);
    let presence = use_row_presence(window, cx, presence, motion);
    let lane = lane_of(node.lane);
    let fill = dot_fill_of(&node, lane.color);
    let dash = dot_stroke_of(&node);
    let cx = x_of(node.lane);
    let cy = y_of(node.row);
    Shapes::new().shape(
        paint::circle(cx as f32, cy as f32, paint::number(DOT_RADIUS)).look(cn([
            Look::new().stroke_dash(dash),
            Look::new().stroke_width(px(1.75)),
            Look::new().stroke(lane.color),
            Look::new().fill(fill),
            presence.look(),
        ])),
    )
}

struct BranchGraph {
    key: Key,
    view: GraphView,
}

component!(BranchGraph);

impl BranchGraph {
    #[track_caller]
    pub fn new(view: GraphView) -> Self {
        Self {
            key: Key::here(),
            view,
        }
    }
}

impl RenderOnce for BranchGraph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { view, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let glide = slow_spring_of(should_reduce_motion());
        let edges = edges_of(&view.nodes);
        let dots = dots_of(&view);
        let edge_list = use_presence_list(
            window,
            cx,
            &edges,
            |edge: &Edge| edge.key.clone(),
            PresenceMode::Sync,
        );
        let edge_rows = edge_list.rows();
        let dot_list = use_presence_list(
            window,
            cx,
            &dots,
            |node: &GraphNode| node.commit.id,
            PresenceMode::Sync,
        );
        let dot_rows = dot_list.rows();
        let width = graph_width_of();
        let height = graph_height_of(&view);
        paint::vector(width as f32, height as f32)
            .look(cn([
                Look::new().h(px(height as f32)),
                Look::new().w(px(width as f32)),
                Look::new().absolute().left_0().top_0().overflow_visible(),
            ]))
            .data("aria-hidden", true)
            .shapes(edge_rows.into_iter().flat_map(|row| {
                let name = format!("edge {}", row.key);
                Shapes::new().row(name, window, cx, |window, cx| {
                    edge_path(window, cx, row.item, row.presence, glide)
                })
            }))
            .shapes(dot_rows.into_iter().flat_map(|row| {
                let name = format!("dot {}", row.key);
                Shapes::new().row(name, window, cx, |window, cx| {
                    commit_dot(window, cx, row.item, row.presence, glide)
                })
            }))
    }
}

struct AuthorMark {
    key: Key,
    agent: Option<GraphAgent>,
}

component!(AuthorMark);

impl AuthorMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            agent: None,
        }
    }

    pub fn agent(mut self, agent: Option<GraphAgent>) -> Self {
        self.agent = agent;
        self
    }
}

impl RenderOnce for AuthorMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { agent, .. } = self;

        let Some(agent) = agent else {
            return div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .size_5()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(px(5.0)),
                )
                .child(UserIcon::new().look(Look::new().size_3()))
                .into_any_element();
        };
        let color = series_color_of(agent.series);
        MeshTile::new()
            .seed(agent.name)
            .color(color)
            .into_any_element()
    }
}

struct CommitRow {
    key: Key,
    node: GraphNode,
    tip_branch: Option<&'static str>,
    can_restore: bool,
    on_restore: EventHandler<&'static str>,
}

component!(CommitRow);

impl CommitRow {
    #[track_caller]
    pub fn new(node: GraphNode) -> Self {
        Self {
            key: Key::here(),
            node,
            tip_branch: None,
            can_restore: false,
            on_restore: Callback::new(|_| {}),
        }
    }

    pub fn tip_branch(mut self, tip_branch: Option<&'static str>) -> Self {
        self.tip_branch = tip_branch;
        self
    }

    pub fn can_restore(mut self, can_restore: bool) -> Self {
        self.can_restore = can_restore;
        self
    }

    pub fn on_restore(mut self, on_restore: impl Fn(&'static str) + 'static) -> Self {
        self.on_restore = Callback::new(on_restore);
        self
    }
}

impl RenderOnce for CommitRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            node,
            tip_branch,
            can_restore,
            on_restore,
            ..
        } = self;

        let commit = node.commit.clone();
        let tip_lane = lane_of(node.lane);
        let shows_restore = commit.is_checkpoint && can_restore;
        let author_words = author_words_of(&commit);
        let commit_id = commit.id;
        let restore_label = format!("Restore to the checkpoint {}", commit.message);
        let time_label = time_label_of(commit.minutes_ago);
        let message = commit.message.clone();
        div()
            .look(Look::new().flex().h_10().min_w_0().items_center().gap_2())
            .child(AuthorMark::new().agent(commit.agent))
            .when_some(tip_branch, |parent, branch| {
                parent.child(
                    Chip::new()
                        .look(
                            Look::new()
                                .hidden()
                                .max_w_32()
                                .at_container(px(448.0), |look| look.flex()),
                        )
                        .color(tip_lane.color)
                        .child(GitBranchIcon::new())
                        .child(div().look(Look::new().truncate()).child(branch)),
                )
            })
            .child(
                html::sentence()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(message)
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!(", {author_words}")),
                    )
                    .when(commit.is_checkpoint, |parent| {
                        parent.child(div().look(Look::new().sr_only()).child(", checkpoint"))
                    }),
            )
            .when(node.is_preview, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .hairline_border()
                                .border_color(theme().foreground.opacity(0.25))
                                .flex_shrink_0()
                                .rounded(theme().radius_md)
                                .border_dashed()
                                .px_1p5()
                                .text_size(px(11.0)),
                        )
                        .child("Preview"),
                )
            })
            .when_some(commit.model_brand, |parent, brand| {
                parent.child(BrandTile::new().brand(brand).size(BrandTileSize::Sm))
            })
            .when(shows_restore, |parent| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .h_7()
                                .px_2(),
                        )
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_restore.call(commit_id))
                        .aria_label(restore_label)
                        .child(HistoryIcon::new().look(Look::new().size_3p5()))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .hidden()
                                        .at_container(px(384.0), |look| look.block()),
                                )
                                .child("Restore"),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .w_12()
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular()
                            .at_container(px(384.0), |look| look.block()),
                    )
                    .child(time_label),
            )
    }
}

struct CommitItem {
    key: Key,
    node: GraphNode,
    tips: HashMap<usize, &'static str>,
    presence: PresenceRow,
    can_restore: bool,
    on_restore: EventHandler<&'static str>,
}

component!(CommitItem);

impl CommitItem {
    #[track_caller]
    pub fn new(node: GraphNode, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            node,
            tips: Default::default(),
            presence,
            can_restore: false,
            on_restore: Callback::new(|_| {}),
        }
    }

    pub fn tips(mut self, tips: HashMap<usize, &'static str>) -> Self {
        self.tips = tips;
        self
    }

    pub fn can_restore(mut self, can_restore: bool) -> Self {
        self.can_restore = can_restore;
        self
    }

    pub fn on_restore(mut self, on_restore: impl Fn(&'static str) + 'static) -> Self {
        self.on_restore = Callback::new(on_restore);
        self
    }
}

impl RenderOnce for CommitItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            node,
            tips,
            presence,
            can_restore,
            on_restore,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let tip_branch = tip_branch_of(&tips, &node);
        div()
            .look(cn([Look::new().overflow_hidden().pl_2(), presence.look()]))
            .child(
                CommitRow::new(node)
                    .tip_branch(tip_branch)
                    .can_restore(can_restore)
                    .on_restore(move |event| on_restore.call(event)),
            )
            .carried(presence)
    }
}

struct RestorePanel {
    key: Key,
    target: GraphCommit,
    later_count: usize,
    on_confirm: EventHandler<()>,
    on_cancel: EventHandler<()>,
}

component!(RestorePanel);

impl RestorePanel {
    #[track_caller]
    pub fn new(target: GraphCommit) -> Self {
        Self {
            key: Key::here(),
            target,
            later_count: 0,
            on_confirm: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn later_count(mut self, later_count: usize) -> Self {
        self.later_count = later_count;
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(()) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for RestorePanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            target,
            later_count,
            on_confirm,
            on_cancel,
            ..
        } = self;

        let later = count_of(later_count, "later commit", None);
        let message = target.message.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().warning.opacity(0.1))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .at_container(px(448.0), |look| look.flex_row().items_center()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().warning_foreground)
                            .min_w_0()
                            .flex_1()
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(format!(
                        "Restore coder/flat-fee to “{message}”? {later} move to backup/flat-fee."
                    )),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().items_center().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_confirm.call(()))
                            .child(HistoryIcon::new())
                            .child("Restore"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_cancel.call(()))
                            .child("Cancel"),
                    ),
            )
    }
}

fn kept_after_restore(history: &[GraphCommit], later: &[GraphCommit]) -> Vec<GraphCommit> {
    let later_ids: Vec<&str> = later.iter().map(|commit| commit.id).collect();
    let kept = history
        .iter()
        .filter(|commit| !later_ids.contains(&commit.id));
    kept.cloned().collect()
}

pub struct Review07 {
    key: Key,
}

component!(Review07);
ndekoui_gpui::default_new!(Review07);

#[allow(dead_code)]
impl Review07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own_history = use_signal(window, cx, || None::<Vec<GraphCommit>>);
        let strategy = use_signal(window, cx, || Strategy::Current);
        let apply_state = use_signal(window, cx, || MorphState::Idle);
        let restore_id = use_signal(window, cx, || None::<&'static str>);
        let is_integrated = use_signal(window, cx, || false);
        let notice = use_signal(window, cx, String::new);
        let follow_only = AutoplayOptions::new().enabled(false);
        let in_view = use_autoplay(window, cx, Vec::new(), follow_only);
        let kept = use_kept_height(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let timeouts = use_timeouts(window, cx);
        let own = own_history();
        let is_frozen = own.is_some();
        let is_in_view = in_view.is_in_view();
        let is_script_active = is_in_view && !is_frozen;
        let options = RunScriptOptions {
            is_active: is_script_active,
            ..RunScriptOptions::new(initial_run())
        };
        let run = use_run_script(window, cx, script(), options);
        let restart = run.restart.clone();
        let history = own.unwrap_or_else(|| history_with_live(&run.snapshot));
        let current_strategy = strategy();
        let current_restore = restore_id();
        let restore_target = restore_target_of(&history, current_restore);
        let view = view_of(&history, current_strategy);
        let tips = tips_of(&view.nodes);
        let feature_count = feature_commits_of(&history).len();
        let is_previewing = current_strategy != Strategy::Current;
        let integrated = is_integrated();
        let can_integrate = feature_count > 0;
        let shows_strategies = can_integrate && !integrated;
        let can_restore = !is_previewing && !integrated;
        let later_count = later_commits_of(&history, current_restore).len();
        let preview_line = preview_line_of(current_strategy, feature_count);
        let footer_line = footer_line_of(integrated, preview_line);
        let graph_width = graph_width_of();
        let graph_height = graph_height_of(&view);
        let glide = slow_spring_of(reduce);
        let slide = use_layout_slide(window, cx);
        let layout_key = layout_key_of(&view);
        slide.follow(&layout_key, &glide, reduce);
        let list = use_presence_list(
            window,
            cx,
            &view.nodes,
            |node: &GraphNode| node.commit.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let strategies_presence = use_presence(window, cx, shows_strategies, STRATEGIES_FADE);
        let labels = apply_labels_of(current_strategy);
        let strategy_value = strategy_value_of(current_strategy);
        let change_strategy = {
            let apply_state = apply_state.clone();
            let notice = notice.clone();
            let restore_id = restore_id.clone();
            let strategy = strategy.clone();
            move |value: String| {
                let next = strategy_from(&value);
                strategy.set(next);
                restore_id.set(None);
                apply_state.set(MorphState::Idle);
                let line = preview_line_of(next, feature_count);
                notice.set(line);
            }
        };
        let apply_history = history.clone();
        let apply = {
            let apply_state = apply_state.clone();
            let is_integrated = is_integrated.clone();
            let is_previewing = is_previewing.clone();
            let notice = notice.clone();
            let own_history = own_history.clone();
            let strategy = strategy.clone();
            let timeouts = timeouts.clone();
            move |_: ClickEvent| {
                if !is_previewing {
                    return;
                }
                apply_state.set(MorphState::Busy);
                let current = apply_history.clone();
                let finish = {
                    let apply_state = apply_state.clone();
                    let current_strategy = current_strategy.clone();
                    let is_integrated = is_integrated.clone();
                    let notice = notice.clone();
                    let own_history = own_history.clone();
                    let strategy = strategy.clone();
                    move || {
                        let applied = applied_history_of(&current, current_strategy);
                        own_history.set(Some(applied));
                        apply_state.set(MorphState::Done);
                        is_integrated.set(true);
                        strategy.set(Strategy::Current);
                        let verb = strategy_verb_of(current_strategy);
                        notice.set(format!("Applied the {verb}: coder/flat-fee is in main"));
                    }
                };
                timeouts.schedule(finish, APPLYING_MS);
            }
        };
        let ask_restore = Callback::new({
            let restore_id = restore_id.clone();
            move |commit_id: &'static str| restore_id.set(Some(commit_id))
        });
        let restore_history = history.clone();
        let confirm_restore = {
            let notice = notice.clone();
            let own_history = own_history.clone();
            let restore_id = restore_id.clone();
            move |()| {
                let id = restore_id();
                if id.is_none() {
                    return;
                }
                let later = later_commits_of(&restore_history, id);
                let kept_commits = kept_after_restore(&restore_history, &later);
                own_history.set(Some(kept_commits));
                restore_id.set(None);
                let moved = count_of(later.len(), "commit", None);
                notice.set(format!(
                    "Restored coder/flat-fee. {moved} kept on backup/flat-fee"
                ));
            }
        };
        let replay = {
            let apply_state = apply_state.clone();
            let notice = notice.clone();
            let restore_id = restore_id.clone();
            move |()| {
                timeouts.clear_all();
                own_history.set(None);
                strategy.set(Strategy::Current);
                apply_state.set(MorphState::Idle);
                restore_id.set(None);
                is_integrated.set(false);
                notice.set(String::new());
                restart.call(());
            }
        };
        div()
            .look(cn([
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .flex()
                    .w_full()
                    .max_w(rems(44.0))
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                GitBranchIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ),
                            )
                            .child("coder/flat-fee into main"),
                    )
                    .when(strategies_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex(), strategies_presence.look()]))
                                .child(
                                    Segments::new()
                                        .look(Look::new().w_64().max_w_full())
                                        .value(strategy_value)
                                        .segments(strategies())
                                        .on_value_change(change_strategy)
                                        .label("Preview a strategy"),
                                )
                                .carried(strategies_presence),
                        )
                    }),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().relative(),
                        Look::new().pl(px(graph_width as f32)),
                    ]))
                    .child(BranchGraph::new(view.clone()))
                    .child(
                        div()
                            .look(cn([
                                Look::new().flex().flex_col(),
                                Look::new().min_h(px(graph_height as f32)),
                            ]))
                            .role(Role::List)
                            .aria_label("Commits")
                            .children(rows.into_iter().map(|row| {
                                CommitItem::new(row.item, row.presence)
                                    .key(row.key)
                                    .tips(tips.clone())
                                    .can_restore(can_restore)
                                    .on_restore({
                                        let ask_restore = ask_restore.clone();
                                        move |event| ask_restore.call(event)
                                    })
                            })),
                    ),
            )
            .child(AnimatedSize::new().map(|parent| {
                if let Some(target) = restore_target {
                    return parent.child(
                        RestorePanel::new(target)
                            .later_count(later_count)
                            .on_confirm(confirm_restore)
                            .on_cancel(move |()| restore_id.set(None)),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_x_3()
                                .gap_y_2()
                                .px_1(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(footer_line),
                        )
                        .child(
                            ReplayButton::new()
                                .is_shown(is_frozen)
                                .on_replay(replay)
                                .label("Start over"),
                        )
                        .when(is_previewing, |parent| {
                            parent.child(
                                MorphButton::new()
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .state(apply_state())
                                    .labels(labels)
                                    .on_click(apply),
                            )
                        }),
                )
            }))
            .child(LiveRegion::new().message(notice()))
            .child(in_view.probe())
            .child(kept.probe())
    }
}
