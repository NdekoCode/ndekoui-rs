use std::collections::BTreeMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronRightIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::use_timeouts::use_timeouts;
use crate::components::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, RiskLevel, RunAgent,
    RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, format_cost, pending_approvals_of,
    reduce_run,
};
use crate::components::demonstration::spoken_unless;
use crate::components::motion_presets::row_presence_of;
use crate::components::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::agent_actions::{AgentActions, pending_approval_of};
use self::parts::agent_clock::AgentClock;
use self::parts::agent_status::{AgentStatusDot, pulsing_ids_of, status_word_of};
use self::parts::agent_tile::{AgentTile, AgentTileSize};
use self::parts::cost_figure::CostFigure;
use self::parts::crew::{PAGE_ERROR, RUN_TITLE, coder, planner, researcher, writer};
use self::parts::demo::{DECIDE_AFTER_MS, pressed_id_of};
use self::parts::focus_later::focus_later;
use self::parts::use_agent_announcement::use_agent_announcement;

const INDENT_PX: usize = 18;

const GUIDE_OFFSET_PX: usize = 12;

/// How long the second try of an agent takes: the script lands it that
/// long after the retry.
const RETRY_MS: u64 = 1600;

const LOOP_AFTER_MS: f64 = 3000.0;

/// Motion's own fade, which a `motion.p` with only an opacity plays.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const SUMMARY_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: DEFAULT_FADE,
    exit_delay: 0.0,
};

/// The branch that ties a sub-agent to the one that started it draws
/// itself when the row arrives: the stem grows down from the parent, then
/// the twig reaches the row. Two transitions on `scale`.
const STEM_DRAW: &str =
    "origin-top transition-[scale] duration-300 ease-(--ease-out-strong) starting:scale-y-0";

const TWIG: &str = "bg-border absolute top-[18px] h-px w-2";

const TWIG_DRAW: &str = "origin-left transition-[scale] delay-150 duration-200 ease-(--ease-out-strong) rtl:origin-right starting:scale-x-0";

const ROW_CLASS: &str = "group/row hover:bg-foreground/[0.025] focus-visible:ring-ring/25 overflow-hidden rounded-lg outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

/// A visible row of the tree.
#[derive(Clone, Debug, Default, PartialEq)]
struct TreeRow {
    agent: RunAgent,
    depth: usize,
    position: usize,
    set_size: usize,
    parent_id: Option<String>,
    has_children: bool,
    is_folded: bool,
    subtree_cost: f64,
    hidden: Vec<RunAgent>,
}

fn is_root_of(agent: &RunAgent, agents: &[RunAgent]) -> bool {
    let Some(parent_id) = agent.parent_id.as_deref() else {
        return true;
    };
    let has_parent = agents.iter().any(|candidate| candidate.id == parent_id);
    !has_parent
}

fn children_of(agents: &[RunAgent], parent_id: &str) -> Vec<RunAgent> {
    let children = agents
        .iter()
        .filter(|agent| agent.parent_id.as_deref() == Some(parent_id));
    children.cloned().collect()
}

fn descendants_of(agents: &[RunAgent], agent_id: &str) -> Vec<RunAgent> {
    let mut descendants = Vec::new();
    let children = children_of(agents, agent_id);
    for child in children {
        let deeper = descendants_of(agents, &child.id);
        descendants.push(child);
        descendants.extend(deeper);
    }
    descendants
}

fn cost_of(agent: &RunAgent) -> f64 {
    agent.cost_usd.unwrap_or_default()
}

fn subtree_cost_of(agent: &RunAgent, descendants: &[RunAgent]) -> f64 {
    let mut total = cost_of(agent);
    for descendant in descendants {
        total += cost_of(descendant);
    }
    total
}

fn hidden_of(is_folded: bool, descendants: Vec<RunAgent>) -> Vec<RunAgent> {
    if is_folded {
        return descendants;
    }
    Vec::new()
}

fn append_rows(
    rows: &mut Vec<TreeRow>,
    agents: &[RunAgent],
    siblings: &[RunAgent],
    depth: usize,
    folded: &[String],
) {
    for (index, agent) in siblings.iter().enumerate() {
        let children = children_of(agents, &agent.id);
        let descendants = descendants_of(agents, &agent.id);
        let has_children = !children.is_empty();
        let is_folded = folded.contains(&agent.id);
        let subtree_cost = subtree_cost_of(agent, &descendants);
        rows.push(TreeRow {
            agent: agent.clone(),
            depth,
            position: index + 1,
            set_size: siblings.len(),
            parent_id: agent.parent_id.clone(),
            has_children,
            is_folded,
            subtree_cost,
            hidden: hidden_of(is_folded, descendants),
        });
        let shows_children = has_children && !is_folded;
        if shows_children {
            append_rows(rows, agents, &children, depth + 1, folded);
        }
    }
}

fn visible_rows_of(agents: &[RunAgent], folded: &[String]) -> Vec<TreeRow> {
    let roots = agents.iter().filter(|agent| is_root_of(agent, agents));
    let roots: Vec<RunAgent> = roots.cloned().collect();
    let mut rows = Vec::new();
    append_rows(&mut rows, agents, &roots, 0, folded);
    rows
}

fn count_with_status(agents: &[RunAgent], status: AgentState) -> usize {
    let matching = agents.iter().filter(|agent| agent.status == status);
    matching.count()
}

fn folded_summary_of(hidden: &[RunAgent]) -> String {
    let count = count_of(hidden.len(), "agent", None);
    let inside = format!("{count} inside");
    let waiting_count = count_with_status(hidden, AgentState::Waiting);
    let failed_count = count_with_status(hidden, AgentState::Failed);
    let mut notes = Vec::new();
    if waiting_count > 0 {
        notes.push(format!("{waiting_count} waiting on you"));
    }
    if failed_count > 0 {
        notes.push(format!("{failed_count} failed"));
    }
    if notes.is_empty() {
        return inside;
    }
    let note_text = notes.join(", ");
    format!("{inside}: {note_text}")
}

fn task_tone_of(status: AgentState) -> &'static str {
    if status == AgentState::Failed {
        return "text-destructive-ink";
    }
    if status == AgentState::Waiting {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-90";
    }
    "rotate-0"
}

fn tab_index_of(is_tabbable: bool) -> i32 {
    if is_tabbable {
        return 0;
    }
    -1
}

fn expanded_of(row: &TreeRow) -> Option<&'static str> {
    if !row.has_children {
        return None;
    }
    if row.is_folded {
        return Some("false");
    }
    Some("true")
}

fn tabbable_id_of(focused_id: Option<&str>, rows: &[TreeRow]) -> Option<String> {
    let is_visible = rows
        .iter()
        .any(|row| Some(row.agent.id.as_str()) == focused_id);
    if is_visible {
        return focused_id.map(str::to_string);
    }
    let first = rows.first();
    first.map(|row| row.agent.id.clone())
}

fn row_label_of(row: &TreeRow) -> String {
    let agent = &row.agent;
    let word = status_word_of(agent.status);
    let cost = format_cost(row.subtree_cost);
    let task = agent.task.clone().unwrap_or_default();
    let mut parts = vec![
        agent.name.clone(),
        word.to_string(),
        task,
        format!("{cost} for this branch"),
    ];
    if row.is_folded {
        parts.push(folded_summary_of(&row.hidden));
    }
    parts.join(". ")
}

fn shortcuts_of(can_approve: bool, can_retry: bool) -> Option<&'static str> {
    if can_approve {
        return Some("A");
    }
    if can_retry {
        return Some("R");
    }
    None
}

fn hint_of(can_approve: bool, can_retry: bool) -> &'static str {
    if can_approve {
        return "Press A to approve";
    }
    if can_retry {
        return "Press R to retry";
    }
    ""
}

fn described_by_of(has_hint: bool, hint_id: &str) -> Option<String> {
    if has_hint {
        return Some(hint_id.to_string());
    }
    None
}

fn has_modifier_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let has_command_key = modifiers.meta() || modifiers.ctrl();
    has_command_key || modifiers.alt()
}

fn stem_of(is_own_branch: bool, draws_branch: bool) -> &'static str {
    let draws_stem = is_own_branch && draws_branch;
    if draws_stem {
        return STEM_DRAW;
    }
    ""
}

fn twig_of(draws_branch: bool) -> &'static str {
    if draws_branch {
        return TWIG_DRAW;
    }
    ""
}

fn guide_style_of(level: usize) -> String {
    let start = level * INDENT_PX + GUIDE_OFFSET_PX;
    format!("inset-inline-start:{start}px")
}

fn padding_style_of(depth: usize) -> String {
    let start = depth * INDENT_PX + 4;
    format!("padding-inline-start:{start}px")
}

fn guide_class_of(level: usize, depth: usize, draws_branch: bool) -> String {
    let is_own_branch = level + 1 == depth;
    cn(&[
        "bg-border absolute inset-y-0 w-px",
        stem_of(is_own_branch, draws_branch),
    ])
}

fn attempt_in(attempts: &BTreeMap<String, u32>, agent_id: &str) -> u32 {
    let attempt = attempts.get(agent_id);
    attempt.copied().unwrap_or(1)
}

/// The summary of a folded row keeps its last words while it fades out.
fn kept_summary_of(row: &TreeRow, previous: Option<&String>) -> String {
    let has_hidden = !row.hidden.is_empty();
    let shows_summary = row.is_folded && has_hidden;
    if shows_summary {
        return folded_summary_of(&row.hidden);
    }
    previous.cloned().unwrap_or_default()
}

/// The inside of a row: its branch, its agent and state, its actions, and
/// the cost and time of its branch.
#[component]
fn TreeRowContent(
    row: TreeRow,
    attempt: u32,
    approvals: Vec<ApprovalRequest>,
    is_still: bool,
    /// False for the rows the tree was first shown with: they are there,
    /// they do not arrive.
    draws_branch: bool,
    is_approve_pressed: bool,
    is_retry_pressed: bool,
    on_approve: Option<EventHandler<String>>,
    on_retry: Option<EventHandler<String>>,
) -> Element {
    let agent = row.agent.clone();
    let depth = row.depth;
    let is_open = !row.is_folded;
    let has_branch = depth > 0;
    let own_level = depth.saturating_sub(1);
    let was_retried = attempt > 1;
    let has_hidden = !row.hidden.is_empty();
    let shows_summary = row.is_folded && has_hidden;
    let summary = use_presence(shows_summary, SUMMARY_FADE);
    let mut kept_summary = use_hook(|| CopyValue::new(String::new()));
    let previous_summary = kept_summary.peek().clone();
    let summary_text = kept_summary_of(&row, Some(&previous_summary));
    *kept_summary.write() = summary_text.clone();
    let chevron_turn = chevron_turn_of(is_open);
    let chevron_class = cn(&[
        "text-muted-foreground size-3.5 transition-transform duration-200 ease-(--ease-out-strong) rtl:-scale-x-100",
        chevron_turn,
    ]);
    let task_class = cn(&["truncate text-xs leading-5", task_tone_of(agent.status)]);
    let twig_class = cn(&[TWIG, twig_of(draws_branch)]);
    let task = agent.task.clone().unwrap_or_default();
    rsx! {
        div {
            class: "relative flex items-start gap-1.5 py-2 pe-2.5",
            style: padding_style_of(depth),
            for level in 0..depth {
                span {
                    key: "{level}",
                    "aria-hidden": "true",
                    class: guide_class_of(level, depth, draws_branch),
                    style: guide_style_of(level),
                }
            }
            if has_branch {
                span {
                    "aria-hidden": "true",
                    class: twig_class,
                    style: guide_style_of(own_level),
                }
            }
            span { class: "flex size-4 shrink-0 items-center justify-center pt-1",
                if row.has_children {
                    ChevronRightIcon { class: chevron_class }
                }
            }
            span { class: "relative mt-px shrink-0",
                AgentTile {
                    name: agent.name.clone(),
                    series: agent.series,
                    size: AgentTileSize::Sm,
                }
                AgentStatusDot {
                    status: agent.status,
                    is_still,
                    class: "ring-card absolute -end-1 -bottom-1 rounded-full ring-2",
                }
            }
            div { class: "min-w-0 flex-1 ps-1.5",
                p { class: "flex items-center gap-2",
                    span { class: "truncate text-[13px] leading-5 font-medium", "{agent.name}" }
                    if was_retried {
                        Badge { variant: BadgeVariant::Secondary, "Retried" }
                    }
                }
                p { class: task_class, "{task}" }
                if summary.is_mounted() {
                    p {
                        class: "text-muted-foreground text-xs leading-5",
                        style: summary.style(),
                        "data-ndekoui-presence": summary.mark(),
                        onmounted: move |event| summary.on_mounted(event),
                        "{summary_text}"
                    }
                }
                AgentActions {
                    agent: agent.clone(),
                    approvals,
                    on_approve,
                    on_retry,
                    has_key_hints: true,
                    is_approve_pressed,
                    is_retry_pressed,
                }
            }
            div { class: "shrink-0 text-end",
                p { class: "text-[13px] leading-5",
                    CostFigure { usd: row.subtree_cost }
                }
                p { class: "text-muted-foreground text-xs leading-5",
                    AgentClock { agent: agent.clone() }
                }
            }
        }
    }
}

fn ids_of(agents: &[RunAgent]) -> Vec<String> {
    let ids = agents.iter().map(|agent| agent.id.clone());
    ids.collect()
}

fn with_fold(folded: &[String], agent_id: &str, is_folded: bool) -> Vec<String> {
    let others = folded.iter().filter(|id| id.as_str() != agent_id);
    let mut next: Vec<String> = others.cloned().collect();
    if is_folded {
        next.push(agent_id.to_string());
    }
    next
}

fn row_with_id(rows: &[TreeRow], agent_id: &str) -> Option<(usize, TreeRow)> {
    let index = rows.iter().position(|row| row.agent.id == agent_id)?;
    let row = rows[index].clone();
    Some((index, row))
}

/// A crew as a tree of who started whom, with the cost and time of each
/// branch: fold a branch, approve or retry from the keyboard.
#[component]
pub fn Agent05() -> Element {
    let timeouts = use_timeouts();
    let session = use_session(session_config());
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let run = state.run;
    let agents = run.agents.clone();
    let message = use_agent_announcement(&agents, announcement_of);
    let total_cost = total_cost_of(&agents);
    let is_ended = run.ended_at.is_some();
    let can_replay = is_ended && !is_autoplaying;
    let spoken = spoken_unless(is_autoplaying, &message).to_string();
    let agent_count = count_of(agents.len(), "agent", None);
    let tree_label = format!("Agents on the {}", run.title);
    let pressed_approve_id = pressed_id_of(pressed, "approve", "writer");
    let pressed_retry_id = pressed_id_of(pressed, "retry", "page-reader");
    let kept = use_kept_height();
    let approve =
        EventHandler::new(move |approval_id: String| session.act(TreeAction::Approve(approval_id)));
    let retry = EventHandler::new(move |agent_id: String| {
        let landed_id = agent_id.clone();
        session.act(TreeAction::Retry(agent_id));
        timeouts.schedule(
            move || session.act(TreeAction::Retried(landed_id)),
            RETRY_MS,
        );
    });
    let replay = move |_| {
        timeouts.clear_all();
        session.restart();
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[35rem] w-full max-w-[34rem] flex-col gap-2",
            section {
                "aria-label": "Who started whom",
                class: "bg-card hairline-ring ring-border flex flex-col gap-2 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                header { class: "flex items-baseline justify-between gap-3 px-2 pt-1.5",
                    div { class: "min-w-0",
                        h3 { class: "truncate text-sm font-medium", "{run.title}" }
                        p { class: "text-muted-foreground text-xs",
                            "{agent_count}"
                            ", arrows to move and fold"
                        }
                    }
                    p { class: "shrink-0 text-[13px] font-medium",
                        CostFigure { usd: total_cost }
                    }
                }
                ClockGate { is_active: session.is_in_view(),
                    AgentTree {
                        agents,
                        approvals: run.approvals.clone(),
                        attempts: state.attempts,
                        on_approve: approve,
                        on_retry: retry,
                        pressed_approve_id,
                        pressed_retry_id,
                        label: tree_label,
                    }
                }
            }
            div { class: "flex h-7 items-center justify-between gap-2 px-1",
                span { class: "text-muted-foreground text-xs", "Costs are illustrative" }
                ReplayButton { is_shown: can_replay, on_replay: replay }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// Moves focus to the row of an agent, once the page has drawn it.
fn focus_agent_row(mut focused_id: Signal<Option<String>>, agent_id: String) {
    let selector = format!("[data-agent-row=\"{agent_id}\"]");
    focused_id.set(Some(agent_id));
    focus_later(selector);
}

/// Moves focus to the row at `index`, when there is one.
fn focus_row_at(focused_id: Signal<Option<String>>, rows: &[TreeRow], index: Option<usize>) {
    let row = index.and_then(|position| rows.get(position));
    let Some(row) = row else {
        return;
    };
    focus_agent_row(focused_id, row.agent.id.clone());
}

/// Once a person folds or unfolds, every row that shows up arrives: none
/// is quiet any more.
fn fold_in(
    mut folded: Signal<Vec<String>>,
    mut quiet_ids: Signal<Vec<String>>,
    agent_id: &str,
    is_folded: bool,
) {
    let next = with_fold(&folded.peek(), agent_id, is_folded);
    folded.set(next);
    quiet_ids.set(Vec::new());
}

/// A key the tree acts on, and the row it was pressed on.
#[derive(Clone)]
struct RowKey {
    event: KeyboardEvent,
    agent_id: String,
}

/// The tree of agents, each under the one that started it: arrows move and
/// fold, Enter toggles, A approves and R retries the focused row.
#[component]
fn AgentTree(
    agents: Vec<RunAgent>,
    #[props(default)] approvals: Vec<ApprovalRequest>,
    /// How many times each agent ran. From the second, its row says it was
    /// retried.
    #[props(default)]
    attempts: BTreeMap<String, u32>,
    on_approve: Option<EventHandler<String>>,
    on_retry: Option<EventHandler<String>>,
    #[props(default)] default_folded: Vec<String>,
    /// The agent whose Approve a demonstration holds down.
    #[props(default)]
    pressed_approve_id: Option<String>,
    /// The agent whose Retry a demonstration holds down.
    #[props(default)]
    pressed_retry_id: Option<String>,
    #[props(into, default = String::from("Agents"))] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let folded = use_signal(|| default_folded);
    let mut focused_id = use_signal(|| None::<String>);
    let quiet_ids = use_signal(|| ids_of(&agents));
    let hint_prefix = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let rows = visible_rows_of(&agents, &folded.read());
    let tabbable_id = tabbable_id_of(focused_id.read().as_deref(), &rows);
    let pulsing_ids = pulsing_ids_of(&agents);
    let list = use_presence_list(
        &rows,
        |row: &TreeRow| row.agent.id.clone(),
        PresenceMode::Sync,
    );
    let key_rows = rows.clone();
    let key_approvals = approvals.clone();
    let handle_key = use_callback(move |pressed: RowKey| {
        let RowKey { event, agent_id } = pressed;
        let found = row_with_id(&key_rows, &agent_id);
        let Some((index, row)) = found else {
            return;
        };
        let key = event.key().to_string();
        if key == "ArrowDown" {
            event.prevent_default();
            focus_row_at(focused_id, &key_rows, Some(index + 1));
            return;
        }
        if key == "ArrowUp" {
            event.prevent_default();
            focus_row_at(focused_id, &key_rows, index.checked_sub(1));
            return;
        }
        if key == "Home" {
            event.prevent_default();
            focus_row_at(focused_id, &key_rows, Some(0));
            return;
        }
        if key == "End" {
            event.prevent_default();
            focus_row_at(focused_id, &key_rows, key_rows.len().checked_sub(1));
            return;
        }
        if key == "ArrowRight" {
            event.prevent_default();
            if !row.has_children {
                return;
            }
            if row.is_folded {
                fold_in(folded, quiet_ids, &row.agent.id, false);
                return;
            }
            focus_row_at(focused_id, &key_rows, Some(index + 1));
            return;
        }
        if key == "ArrowLeft" {
            event.prevent_default();
            let can_fold = row.has_children && !row.is_folded;
            if can_fold {
                fold_in(folded, quiet_ids, &row.agent.id, true);
                return;
            }
            if let Some(parent_id) = row.parent_id.clone() {
                focus_agent_row(focused_id, parent_id);
            }
            return;
        }
        let is_toggle_key = key == "Enter" || key == " ";
        if is_toggle_key {
            event.prevent_default();
            if row.has_children {
                fold_in(folded, quiet_ids, &row.agent.id, !row.is_folded);
            }
            return;
        }
        if has_modifier_key(&event) {
            return;
        }
        let lower_key = key.to_lowercase();
        let pending = pending_approval_of(&key_approvals, &row.agent.id);
        let is_failed = row.agent.status == AgentState::Failed;
        let is_approve_key = lower_key == "a";
        if let Some(pending) = pending.filter(|_| is_approve_key) {
            event.prevent_default();
            if let Some(on_approve) = on_approve {
                on_approve.call(pending.id.clone());
            }
            return;
        }
        let is_retry = lower_key == "r" && is_failed;
        if is_retry {
            event.prevent_default();
            if let Some(on_retry) = on_retry {
                on_retry.call(row.agent.id.clone());
            }
        }
    });
    let toggle_rows = rows.clone();
    let toggle_row = use_callback(move |agent_id: String| {
        let found = row_with_id(&toggle_rows, &agent_id);
        let Some((_, row)) = found else {
            return;
        };
        if !row.has_children {
            return;
        }
        fold_in(folded, quiet_ids, &agent_id, !row.is_folded);
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["flex flex-col", &caller_classes]);
    let quiet = quiet_ids.read().clone();
    let items = list.rows().into_iter().map(|item| {
        let agent_id = item.item.agent.id.clone();
        let is_tabbable = tabbable_id.as_deref() == Some(agent_id.as_str());
        let is_still = !pulsing_ids.contains(&agent_id);
        let draws_branch = !quiet.contains(&agent_id);
        let attempt = attempt_in(&attempts, &agent_id);
        let is_approve_pressed = pressed_approve_id.as_deref() == Some(agent_id.as_str());
        let is_retry_pressed = pressed_retry_id.as_deref() == Some(agent_id.as_str());
        rsx! {
            TreeItem {
                key: "{item.key}",
                row: item.item,
                presence: item.presence,
                motion: row_motion,
                hint_prefix: hint_prefix.clone(),
                is_tabbable,
                is_still,
                draws_branch,
                attempt,
                approvals: approvals.clone(),
                is_approve_pressed,
                is_retry_pressed,
                on_approve,
                on_retry,
                on_key: handle_key,
                on_focus: move |agent_id: String| focused_id.set(Some(agent_id)),
                on_toggle: toggle_row,
            }
        }
    });
    rsx! {
        ul { role: "tree", "aria-label": label, class: classes, {items} }
    }
}

/// One row of the tree, entering, at rest or leaving.
#[component]
fn TreeItem(
    row: TreeRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    hint_prefix: String,
    is_tabbable: bool,
    is_still: bool,
    draws_branch: bool,
    attempt: u32,
    approvals: Vec<ApprovalRequest>,
    is_approve_pressed: bool,
    is_retry_pressed: bool,
    on_approve: Option<EventHandler<String>>,
    on_retry: Option<EventHandler<String>>,
    on_key: Callback<RowKey>,
    on_focus: EventHandler<String>,
    on_toggle: Callback<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let agent_id = row.agent.id.clone();
    let hint_id = format!("{hint_prefix}-{agent_id}");
    let pending = pending_approval_of(&approvals, &agent_id);
    let can_approve = pending.is_some();
    let can_retry = row.agent.status == AgentState::Failed;
    let hint = hint_of(can_approve, can_retry);
    let has_hint = !hint.is_empty();
    let key_id = agent_id.clone();
    let focus_id = agent_id.clone();
    let toggle_id = agent_id.clone();
    rsx! {
        li {
            role: "treeitem",
            "aria-level": row.depth + 1,
            "aria-setsize": row.set_size,
            "aria-posinset": row.position,
            "aria-expanded": expanded_of(&row),
            "aria-label": row_label_of(&row),
            "aria-describedby": described_by_of(has_hint, &hint_id),
            "aria-keyshortcuts": shortcuts_of(can_approve, can_retry),
            tabindex: tab_index_of(is_tabbable),
            "data-agent-row": agent_id,
            onkeydown: move |event: KeyboardEvent| {
                on_key
                    .call(RowKey {
                        event,
                        agent_id: key_id.clone(),
                    });
            },
            onfocusin: move |_| on_focus.call(focus_id.clone()),
            onclick: move |_| on_toggle.call(toggle_id.clone()),
            class: ROW_CLASS,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            TreeRowContent {
                row: row.clone(),
                attempt,
                approvals,
                is_still,
                draws_branch,
                is_approve_pressed,
                is_retry_pressed,
                on_approve,
                on_retry,
            }
            if has_hint {
                span { id: hint_id.clone(), class: "sr-only", "{hint}" }
            }
        }
    }
}

fn page_reader() -> RunAgent {
    RunAgent {
        id: "page-reader".to_string(),
        name: "Page reader".to_string(),
        series: researcher().series,
        status: AgentState::Running,
        model: Some("Claude Haiku".to_string()),
        parent_id: Some("researcher".to_string()),
        task: Some("Reading brightmoor-supply.example/pricing".to_string()),
        ..RunAgent::default()
    }
}

fn sheet_reader() -> RunAgent {
    RunAgent {
        id: "sheet-reader".to_string(),
        name: "Sheet reader".to_string(),
        task: Some("Reading q3-invoices.xlsx".to_string()),
        ..page_reader()
    }
}

fn checker() -> RunAgent {
    RunAgent {
        id: "checker".to_string(),
        name: "Checker".to_string(),
        series: coder().series,
        parent_id: Some("coder".to_string()),
        task: Some("Trying compare_prices.py on 10 lines".to_string()),
        ..page_reader()
    }
}

fn send_approval() -> ApprovalRequest {
    ApprovalRequest {
        id: "send-credit-request".to_string(),
        title: "Send the credit request to accounts@brightmoor-supply.example".to_string(),
        risk: RiskLevel::Medium,
        agent_id: Some("writer".to_string()),
        ..ApprovalRequest::default()
    }
}

fn with_task(agent: RunAgent, task: &str) -> RunAgent {
    RunAgent {
        task: Some(task.to_string()),
        ..agent
    }
}

fn initial_run() -> RunSnapshot {
    let lead = with_task(planner(), "Waits to start");
    RunSnapshot {
        id: "brightmoor-tree".to_string(),
        title: RUN_TITLE.to_string(),
        agents: vec![lead],
        ..RunSnapshot::default()
    }
}

fn patch(id: &str, changes: RunAgentPatch) -> RunEvent {
    RunEvent::AgentUpdated {
        id: id.to_string(),
        patch: changes,
    }
}

fn status_patch(status: AgentState, task: &str, cost_usd: f64) -> RunAgentPatch {
    RunAgentPatch {
        status: Some(status),
        task: Some(task.to_string()),
        cost_usd: Some(cost_usd),
        ..RunAgentPatch::default()
    }
}

/// An agent joins idle and starts in the same batch, so its clock is
/// stamped from the moment it shows up.
fn joined(agent: RunAgent) -> Vec<RunEvent> {
    let starting = RunAgentPatch {
        status: Some(AgentState::Running),
        ..RunAgentPatch::default()
    };
    let starting = patch(&agent.id, starting);
    let idle = RunAgent {
        status: AgentState::Idle,
        ..agent
    };
    vec![RunEvent::AgentAdded(idle), starting]
}

/// What the tree shows, as the script and the person move it.
#[derive(Clone, Debug, PartialEq)]
struct TreeState {
    run: RunSnapshot,
    attempts: BTreeMap<String, u32>,
}

#[derive(Clone, Debug, PartialEq)]
enum TreeAction {
    Events(RunBatch),
    Approve(String),
    Retry(String),
    Retried(String),
}

type TreeStep = SessionStep<TreeState, TreeAction>;

fn initial() -> TreeState {
    TreeState {
        run: initial_run(),
        attempts: BTreeMap::new(),
    }
}

fn agent_of<'a>(state: &'a TreeState, agent_id: &str) -> Option<&'a RunAgent> {
    let agents = &state.run.agents;
    agents.iter().find(|agent| agent.id == agent_id)
}

fn attempt_of(state: &TreeState, agent_id: &str) -> u32 {
    attempt_in(&state.attempts, agent_id)
}

fn with_approval(state: &TreeState, approval_id: &str, now: f64) -> TreeState {
    let resolution = RunEvent::ApprovalResolved {
        id: approval_id.to_string(),
        decision: ApprovalDecision::Approved,
        scope: None,
    };
    let resolved = reduce_run(state.run.clone(), resolution, now);
    let sending = RunAgentPatch {
        status: Some(AgentState::Running),
        task: Some("Sending the credit request".to_string()),
        ..RunAgentPatch::default()
    };
    let sending = patch("writer", sending);
    let run = reduce_run(resolved, sending, now);
    TreeState {
        run,
        ..state.clone()
    }
}

/// A second try starts its clock again: the end of the first try goes.
fn without_end(run: RunSnapshot, agent_id: &str) -> RunSnapshot {
    let mut next = run;
    for agent in next.agents.iter_mut() {
        if agent.id == agent_id {
            agent.started_at = None;
            agent.ended_at = None;
        }
    }
    next
}

fn with_retry(state: &TreeState, agent_id: &str, now: f64) -> TreeState {
    let agent = agent_of(state, agent_id);
    let is_failed = agent.is_some_and(|agent| agent.status == AgentState::Failed);
    if !is_failed {
        return state.clone();
    }
    let previous = attempt_of(state, agent_id);
    let mut attempts = state.attempts.clone();
    attempts.insert(agent_id.to_string(), previous + 1);
    let second_try = RunAgentPatch {
        status: Some(AgentState::Running),
        task: Some("Second try through the cached copy".to_string()),
        ..RunAgentPatch::default()
    };
    let second_try = patch(agent_id, second_try);
    let cleared = without_end(state.run.clone(), agent_id);
    let run = reduce_run(cleared, second_try, now);
    TreeState { run, attempts }
}

/// The script and the hand of a person may both land the same retry: only
/// the first one counts.
fn with_retry_landed(state: &TreeState, agent_id: &str, now: f64) -> TreeState {
    let agent = agent_of(state, agent_id);
    let is_running = agent.is_some_and(|agent| agent.status == AgentState::Running);
    let was_retried = attempt_of(state, agent_id) > 1;
    let is_retrying = is_running && was_retried;
    if !is_retrying {
        return state.clone();
    }
    let landed = status_patch(AgentState::Done, "Read the cached pricing page", 0.01);
    let landed = patch(agent_id, landed);
    let run = reduce_run(state.run.clone(), landed, now);
    TreeState {
        run,
        ..state.clone()
    }
}

fn apply_at(state: &TreeState, action: &TreeAction, now: f64) -> TreeState {
    match action {
        TreeAction::Approve(approval_id) => with_approval(state, approval_id, now),
        TreeAction::Retry(agent_id) => with_retry(state, agent_id, now),
        TreeAction::Retried(agent_id) => with_retry_landed(state, agent_id, now),
        TreeAction::Events(events) => {
            let run = apply_batch_at(&state.run, events, now);
            TreeState {
                run,
                ..state.clone()
            }
        }
    }
}

/// Times are stamped when an action lands, as a backend would stream it.
fn reducer(state: &TreeState, action: &TreeAction) -> TreeState {
    apply_at(state, action, now_ms())
}

fn landing(after: f64, events: Vec<RunEvent>) -> TreeStep {
    let action = TreeAction::Events(batch_of(events));
    SessionStep::new(after, action)
}

fn has_retried_page_reader(state: &TreeState) -> bool {
    attempt_of(state, "page-reader") > 1
}

fn has_decided(state: &TreeState) -> bool {
    let pending = pending_approvals_of(&state.run);
    pending.is_empty()
}

fn script() -> Vec<TreeStep> {
    let lead_start = status_patch(
        AgentState::Running,
        "Splitting the review between three agents",
        0.006,
    );
    let watching = RunAgentPatch {
        task: Some("Watching the agents".to_string()),
        cost_usd: Some(0.011),
        ..RunAgentPatch::default()
    };
    let waiting = status_patch(AgentState::Waiting, "Waits for you before sending", 0.014);
    let lead_done = status_patch(AgentState::Done, "Review finished", 0.016);
    let retry = TreeAction::Retry("page-reader".to_string());
    let approve = TreeAction::Approve("send-credit-request".to_string());
    vec![
        landing(
            400.0,
            vec![
                RunEvent::RunStarted { title: None },
                patch("planner", lead_start),
            ],
        ),
        landing(
            900.0,
            joined(with_task(researcher(), "Collecting the price lists")),
        ),
        landing(300.0, vec![patch("planner", watching)]),
        landing(600.0, joined(page_reader())),
        landing(200.0, joined(sheet_reader())),
        landing(
            1300.0,
            vec![patch(
                "sheet-reader",
                status_patch(AgentState::Done, "Read 117 invoice lines", 0.018),
            )],
        ),
        landing(
            500.0,
            vec![patch(
                "page-reader",
                status_patch(AgentState::Failed, PAGE_ERROR, 0.004),
            )],
        ),
        SessionStep::new(DECIDE_AFTER_MS, retry)
            .by(StepBy::Person)
            .press("retry")
            .answered_when(has_retried_page_reader),
        landing(
            700.0,
            vec![patch(
                "researcher",
                status_patch(AgentState::Done, "Found 14 vendors with prices", 0.031),
            )],
        ),
        landing(
            300.0,
            joined(with_task(coder(), "Comparing invoices with list prices")),
        ),
        SessionStep::new(600.0, TreeAction::Retried("page-reader".to_string())),
        landing(100.0, joined(checker())),
        landing(
            1400.0,
            vec![patch(
                "checker",
                status_patch(AgentState::Done, "The script holds on 10 lines", 0.009),
            )],
        ),
        landing(
            900.0,
            vec![patch(
                "coder",
                status_patch(AgentState::Done, "Six lines above the list price", 0.052),
            )],
        ),
        landing(
            300.0,
            joined(with_task(writer(), "Drafting the credit request")),
        ),
        landing(
            1600.0,
            vec![
                patch("writer", waiting),
                RunEvent::ApprovalRequested(send_approval()),
            ],
        ),
        SessionStep::new(DECIDE_AFTER_MS, approve)
            .by(StepBy::Person)
            .press("approve")
            .answered_when(has_decided),
        landing(
            900.0,
            vec![patch(
                "writer",
                status_patch(AgentState::Done, "Sent the credit request", 0.019),
            )],
        ),
        landing(
            400.0,
            vec![
                patch("planner", lead_done),
                RunEvent::RunFinished(RunOutcome::Done),
            ],
        ),
    ]
}

fn session_config() -> SessionConfig<TreeState, TreeAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_at);
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(agent: &RunAgent) -> String {
    let word = status_word_of(agent.status);
    let task = agent.task.clone().unwrap_or_default();
    format!("{}: {word}. {task}", agent.name)
}

fn total_cost_of(agents: &[RunAgent]) -> f64 {
    let mut total = 0.0;
    for agent in agents {
        total += cost_of(agent);
    }
    total
}

/// The parts this component shares with others of its category.
pub mod parts;
