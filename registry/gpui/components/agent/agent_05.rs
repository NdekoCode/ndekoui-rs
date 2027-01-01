use std::collections::BTreeMap;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, RiskLevel, RunAgent,
    RunAgentPatch, RunEvent, RunOutcome, RunSnapshot, format_cost, pending_approvals_of,
    reduce_run,
};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_actions::{AgentActions, pending_approval_of};
use super::parts::agent_clock::AgentClock;
use super::parts::agent_status::{AgentStatusDot, pulsing_ids_of, status_word_of};
use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::cost_figure::CostFigure;
use super::parts::crew::{PAGE_ERROR, RUN_TITLE, coder, planner, researcher, writer};
use super::parts::demo::{DECIDE_AFTER_MS, pressed_id_of};
use super::parts::focus_later::focus_later;
use super::parts::use_agent_announcement::use_agent_announcement;

const INDENT_PX: usize = 18;

const GUIDE_OFFSET_PX: usize = 12;

const RETRY_MS: u64 = 1600;

const LOOP_AFTER_MS: f64 = 3000.0;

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

fn stem_draw_look() -> Look {
    Look::new()
        .origin(0.5, 0.0)
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| look.scale_y(0.0))
}

fn twig_look() -> Look {
    Look::new()
        .bg(theme().border)
        .absolute()
        .top(px(18.0))
        .h_px()
        .w_2()
}

fn twig_draw_look() -> Look {
    Look::new()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .transition_delay(150)
        .starting(|look| look.scale_x(0.0))
}

fn row_look() -> Look {
    Look::new()
        .group("row")
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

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

fn task_tone_of(status: AgentState) -> Look {
    if status == AgentState::Failed {
        return Look::new().text_color(theme().destructive_ink);
    }
    if status == AgentState::Waiting {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(90.0);
    }
    Look::new().rotate(0.0)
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

fn has_modifier_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let has_command_key = modifiers.platform || modifiers.control;
    has_command_key || modifiers.alt
}

fn stem_of(is_own_branch: bool, draws_branch: bool) -> Look {
    let draws_stem = is_own_branch && draws_branch;
    if draws_stem {
        return stem_draw_look();
    }
    Look::new()
}

fn twig_of(draws_branch: bool) -> Look {
    if draws_branch {
        return twig_draw_look();
    }
    Look::new()
}

fn guide_style_of(level: usize) -> Look {
    let start = level * INDENT_PX + GUIDE_OFFSET_PX;
    Look::new().left(px(start as f32))
}

fn padding_style_of(depth: usize) -> Look {
    let start = depth * INDENT_PX + 4;
    Look::new().pl(px(start as f32))
}

fn guide_look_of(level: usize, depth: usize, draws_branch: bool) -> Look {
    let is_own_branch = level + 1 == depth;
    cn([
        Look::new()
            .bg(theme().border)
            .absolute()
            .top_0()
            .bottom_0()
            .w_px(),
        stem_of(is_own_branch, draws_branch),
    ])
}

fn attempt_in(attempts: &BTreeMap<String, u32>, agent_id: &str) -> u32 {
    let attempt = attempts.get(agent_id);
    attempt.copied().unwrap_or(1)
}

fn kept_summary_of(row: &TreeRow, previous: Option<&String>) -> String {
    let has_hidden = !row.hidden.is_empty();
    let shows_summary = row.is_folded && has_hidden;
    if shows_summary {
        return folded_summary_of(&row.hidden);
    }
    previous.cloned().unwrap_or_default()
}

struct TreeRowContent {
    key: Key,
    row: TreeRow,
    attempt: u32,
    approvals: Vec<ApprovalRequest>,
    is_still: bool,
    draws_branch: bool,
    is_approve_pressed: bool,
    is_retry_pressed: bool,
    on_approve: Option<EventHandler<String>>,
    on_retry: Option<EventHandler<String>>,
}

component!(TreeRowContent);

impl TreeRowContent {
    #[track_caller]
    pub fn new(row: TreeRow, approvals: Vec<ApprovalRequest>) -> Self {
        Self {
            key: Key::here(),
            row,
            attempt: 0,
            approvals,
            is_still: false,
            draws_branch: false,
            is_approve_pressed: false,
            is_retry_pressed: false,
            on_approve: None,
            on_retry: None,
        }
    }

    pub fn attempt(mut self, attempt: u32) -> Self {
        self.attempt = attempt;
        self
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn draws_branch(mut self, draws_branch: bool) -> Self {
        self.draws_branch = draws_branch;
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Some(Callback::new(on_approve));
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Some(Callback::new(on_retry));
        self
    }
}

impl RenderOnce for TreeRowContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            attempt,
            approvals,
            is_still,
            draws_branch,
            is_approve_pressed,
            is_retry_pressed,
            on_approve,
            on_retry,
            ..
        } = self;

        let agent = row.agent.clone();
        let depth = row.depth;
        let is_open = !row.is_folded;
        let has_branch = depth > 0;
        let own_level = depth.saturating_sub(1);
        let was_retried = attempt > 1;
        let has_hidden = !row.hidden.is_empty();
        let shows_summary = row.is_folded && has_hidden;
        let summary = use_presence(window, cx, shows_summary, SUMMARY_FADE);
        let kept_summary = use_hook(window, cx, || CopyValue::new(String::new()));
        let previous_summary = kept_summary.peek().clone();
        let summary_text = kept_summary_of(&row, Some(&previous_summary));
        *kept_summary.write() = summary_text.clone();
        let chevron_turn = chevron_turn_of(is_open);
        let chevron_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .size_3p5()
                .transition(Moves::MOVE, 200, Curve::OutStrong),
            chevron_turn,
        ]);
        let task_look = cn([
            Look::new().truncate().text_xs().line_height(rems(1.25)),
            task_tone_of(agent.status),
        ]);
        let own_twig_look = cn([twig_look(), twig_of(draws_branch)]);
        let task = agent.task.clone().unwrap_or_default();
        div()
            .look(cn([
                Look::new()
                    .relative()
                    .flex()
                    .items_start()
                    .gap_1p5()
                    .py_2()
                    .pr_2p5(),
                padding_style_of(depth),
            ]))
            .children((0..depth).map(|level| {
                div()
                    .id(level)
                    .look(cn([
                        guide_look_of(level, depth, draws_branch),
                        guide_style_of(level),
                    ]))
                    .data("aria-hidden", true)
            }))
            .when(has_branch, |parent| {
                parent.child(
                    div()
                        .look(cn([own_twig_look, guide_style_of(own_level)]))
                        .data("aria-hidden", true),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .size_4()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .pt_1(),
                    )
                    .when(row.has_children, |parent| {
                        parent.child(ChevronRightIcon::new().look(chevron_look))
                    }),
            )
            .child(
                div()
                    .look(Look::new().relative().mt_px().flex_shrink_0())
                    .child(
                        AgentTile::new(agent.series)
                            .name(agent.name.clone())
                            .size(AgentTileSize::Sm),
                    )
                    .child(
                        AgentStatusDot::new(agent.status)
                            .look(
                                Look::new()
                                    .ring(px(2.0), theme().card)
                                    .absolute()
                                    .right_neg_1()
                                    .bottom_neg_1()
                                    .rounded_full(),
                            )
                            .is_still(is_still),
                    ),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().pl_1p5())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name.clone()),
                            )
                            .when(was_retried, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Retried"),
                                )
                            }),
                    )
                    .child(div().look(task_look).child(task))
                    .when(summary.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                    summary.look(),
                                ]))
                                .child(summary_text)
                                .carried(summary),
                        )
                    })
                    .child(
                        AgentActions::new(agent.clone(), approvals)
                            .when_some(on_approve, |parent, on_approve| {
                                parent.on_approve(move |event| on_approve.call(event))
                            })
                            .when_some(on_retry, |parent, on_retry| {
                                parent.on_retry(move |event| on_retry.call(event))
                            })
                            .has_key_hints(true)
                            .is_approve_pressed(is_approve_pressed)
                            .is_retry_pressed(is_retry_pressed),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex_shrink_0().text_right())
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                            .child(CostFigure::new().usd(row.subtree_cost)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(AgentClock::new(agent.clone())),
                    ),
            )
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

pub struct Agent05 {
    key: Key,
}

component!(Agent05);
ndekoui_gpui::default_new!(Agent05);

#[allow(dead_code)]
impl Agent05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let run = state.run;
        let agents = run.agents.clone();
        let message = use_agent_announcement(window, cx, &agents, announcement_of);
        let total_cost = total_cost_of(&agents);
        let is_ended = run.ended_at.is_some();
        let can_replay = is_ended && !is_autoplaying;
        let spoken = spoken_unless(is_autoplaying, &message).to_string();
        let agent_count = count_of(agents.len(), "agent", None);
        let tree_label = format!("Agents on the {}", run.title);
        let pressed_approve_id = pressed_id_of(pressed, "approve", "writer");
        let pressed_retry_id = pressed_id_of(pressed, "retry", "page-reader");
        let kept = use_kept_height(window, cx);
        let approve = EventHandler::new({
            let session = session.clone();
            move |approval_id: String| session.act(TreeAction::Approve(approval_id))
        });
        let retry = EventHandler::new({
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |agent_id: String| {
                let landed_id = agent_id.clone();
                session.act(TreeAction::Retry(agent_id));
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(TreeAction::Retried(landed_id))
                    },
                    RETRY_MS,
                );
            }
        });
        let replay = {
            let session = session.clone();
            move |_| {
                timeouts.clear_all();
                session.restart();
            }
        };
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(35.0))
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_xl)
                            .p_2()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .role(Role::Region)
                    .aria_label("Who started whom")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_3()
                                    .px_2()
                                    .pt_1p5(),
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
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!(
                                                "{agent_count}, arrows to move and fold"
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex_shrink_0()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(CostFigure::new().usd(total_cost)),
                            ),
                    )
                    .child(
                        ClockGate::new().is_active(session.is_in_view()).child(
                            AgentTree::new(agents)
                                .approvals(run.approvals.clone())
                                .attempts(state.attempts)
                                .on_approve(move |event| approve.call(event))
                                .on_retry(move |event| retry.call(event))
                                .when_some(pressed_approve_id, |parent, pressed_approve_id| {
                                    parent.pressed_approve_id(pressed_approve_id)
                                })
                                .when_some(pressed_retry_id, |parent, pressed_retry_id| {
                                    parent.pressed_retry_id(pressed_retry_id)
                                })
                                .label(tree_label),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Costs are illustrative"),
                    )
                    .child(ReplayButton::new().is_shown(can_replay).on_replay(replay)),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

fn focus_agent_row(focused_id: Signal<Option<String>>, agent_id: String) {
    let selector = format!("[data-agent-row=\"{agent_id}\"]");
    focused_id.set(Some(agent_id));
    focus_later(selector);
}

fn focus_row_at(focused_id: Signal<Option<String>>, rows: &[TreeRow], index: Option<usize>) {
    let row = index.and_then(|position| rows.get(position));
    let Some(row) = row else {
        return;
    };
    focus_agent_row(focused_id, row.agent.id.clone());
}

fn fold_in(
    folded: Signal<Vec<String>>,
    quiet_ids: Signal<Vec<String>>,
    agent_id: &str,
    is_folded: bool,
) {
    let next = with_fold(&folded.peek(), agent_id, is_folded);
    folded.set(next);
    quiet_ids.set(Vec::new());
}

#[derive(Clone)]
struct RowKey {
    event: KeyDownEvent,
    agent_id: String,
}

struct AgentTree {
    key: Key,
    agents: Vec<RunAgent>,
    approvals: Vec<ApprovalRequest>,
    attempts: BTreeMap<String, u32>,
    on_approve: Option<EventHandler<String>>,
    on_retry: Option<EventHandler<String>>,
    default_folded: Vec<String>,
    pressed_approve_id: Option<String>,
    pressed_retry_id: Option<String>,
    label: String,
    look: Option<Look>,
}

component!(AgentTree);

impl AgentTree {
    #[track_caller]
    pub fn new(agents: Vec<RunAgent>) -> Self {
        Self {
            key: Key::here(),
            agents,
            approvals: Default::default(),
            attempts: Default::default(),
            on_approve: None,
            on_retry: None,
            default_folded: Default::default(),
            pressed_approve_id: None,
            pressed_retry_id: None,
            label: String::from("Agents"),
            look: None,
        }
    }

    pub fn approvals(mut self, approvals: Vec<ApprovalRequest>) -> Self {
        self.approvals = approvals;
        self
    }

    pub fn attempts(mut self, attempts: BTreeMap<String, u32>) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Some(Callback::new(on_approve));
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Some(Callback::new(on_retry));
        self
    }

    pub fn default_folded(mut self, default_folded: Vec<String>) -> Self {
        self.default_folded = default_folded;
        self
    }

    pub fn pressed_approve_id(mut self, pressed_approve_id: impl Into<String>) -> Self {
        self.pressed_approve_id = Some(pressed_approve_id.into());
        self
    }

    pub fn pressed_retry_id(mut self, pressed_retry_id: impl Into<String>) -> Self {
        self.pressed_retry_id = Some(pressed_retry_id.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentTree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agents,
            approvals,
            attempts,
            on_approve,
            on_retry,
            default_folded,
            pressed_approve_id,
            pressed_retry_id,
            label,
            look,
            ..
        } = self;

        let folded = use_signal(window, cx, || default_folded);
        let focused_id = use_signal(window, cx, || None::<String>);
        let quiet_ids = use_signal(window, cx, || ids_of(&agents));
        let hint_prefix = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let rows = visible_rows_of(&agents, &folded.read());
        let tabbable_id = tabbable_id_of(focused_id.read().as_deref(), &rows);
        let pulsing_ids = pulsing_ids_of(&agents);
        let list = use_presence_list(
            window,
            cx,
            &rows,
            |row: &TreeRow| row.agent.id.clone(),
            PresenceMode::Sync,
        );
        let key_rows = rows.clone();
        let key_approvals = approvals.clone();
        let handle_key = use_callback(window, cx, {
            let focused_id = focused_id.clone();
            let folded = folded.clone();
            let on_approve = on_approve.clone();
            let on_retry = on_retry.clone();
            let quiet_ids = quiet_ids.clone();
            move |pressed: RowKey| {
                let RowKey { event, agent_id } = pressed;
                let found = row_with_id(&key_rows, &agent_id);
                let Some((index, row)) = found else {
                    return;
                };
                let key = html::key_of(&event).to_string();
                if key == "ArrowDown" {
                    prevent_default();
                    focus_row_at(focused_id, &key_rows, Some(index + 1));
                    return;
                }
                if key == "ArrowUp" {
                    prevent_default();
                    focus_row_at(focused_id, &key_rows, index.checked_sub(1));
                    return;
                }
                if key == "Home" {
                    prevent_default();
                    focus_row_at(focused_id, &key_rows, Some(0));
                    return;
                }
                if key == "End" {
                    prevent_default();
                    focus_row_at(focused_id, &key_rows, key_rows.len().checked_sub(1));
                    return;
                }
                if key == "ArrowRight" {
                    prevent_default();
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
                    prevent_default();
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
                    prevent_default();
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
                    prevent_default();
                    if let Some(on_approve) = on_approve.clone() {
                        on_approve.call(pending.id.clone());
                    }
                    return;
                }
                let is_retry = lower_key == "r" && is_failed;
                if is_retry {
                    prevent_default();
                    if let Some(on_retry) = on_retry.clone() {
                        on_retry.call(row.agent.id.clone());
                    }
                }
            }
        });
        let toggle_rows = rows.clone();
        let toggle_row = use_callback(window, cx, {
            let quiet_ids = quiet_ids.clone();
            move |agent_id: String| {
                let found = row_with_id(&toggle_rows, &agent_id);
                let Some((_, row)) = found else {
                    return;
                };
                if !row.has_children {
                    return;
                }
                fold_in(folded, quiet_ids, &agent_id, !row.is_folded);
            }
        });
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().flex().flex_col(), caller_looks]);
        let quiet = quiet_ids.read().clone();
        let items = list.rows().into_iter().map(|item| {
            let agent_id = item.item.agent.id.clone();
            let is_tabbable = tabbable_id.as_deref() == Some(agent_id.as_str());
            let is_still = !pulsing_ids.contains(&agent_id);
            let draws_branch = !quiet.contains(&agent_id);
            let attempt = attempt_in(&attempts, &agent_id);
            let is_approve_pressed = pressed_approve_id.as_deref() == Some(agent_id.as_str());
            let is_retry_pressed = pressed_retry_id.as_deref() == Some(agent_id.as_str());
            TreeItem::new(item.item, item.presence, row_motion, approvals.clone())
                .key(item.key.clone())
                .hint_prefix(hint_prefix.clone())
                .is_tabbable(is_tabbable)
                .is_still(is_still)
                .draws_branch(draws_branch)
                .attempt(attempt)
                .is_approve_pressed(is_approve_pressed)
                .is_retry_pressed(is_retry_pressed)
                .when_some(on_approve.clone(), |parent, on_approve| {
                    parent.on_approve(move |event| on_approve.call(event))
                })
                .when_some(on_retry.clone(), |parent, on_retry| {
                    parent.on_retry(move |event| on_retry.call(event))
                })
                .on_key({
                    let handle_key = handle_key.clone();
                    move |event| handle_key.call(event)
                })
                .on_focus({
                    let focused_id = focused_id.clone();
                    move |agent_id: String| focused_id.set(Some(agent_id))
                })
                .on_toggle({
                    let toggle_row = toggle_row.clone();
                    move |event| toggle_row.call(event)
                })
                .into_any_element()
        });
        div()
            .look(looks)
            .role(Role::Tree)
            .aria_label(label)
            .children(items)
    }
}

#[allow(dead_code)]
struct TreeItem {
    key: Key,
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
}

component!(TreeItem);

#[allow(dead_code)]
impl TreeItem {
    #[track_caller]
    pub fn new(
        row: TreeRow,
        presence: PresenceRow,
        motion: PresenceMotion,
        approvals: Vec<ApprovalRequest>,
    ) -> Self {
        Self {
            key: Key::here(),
            row,
            presence,
            motion,
            hint_prefix: String::new(),
            is_tabbable: false,
            is_still: false,
            draws_branch: false,
            attempt: 0,
            approvals,
            is_approve_pressed: false,
            is_retry_pressed: false,
            on_approve: None,
            on_retry: None,
            on_key: Callback::new(|_| {}),
            on_focus: Callback::new(|_| {}),
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn hint_prefix(mut self, hint_prefix: impl Into<String>) -> Self {
        self.hint_prefix = hint_prefix.into();
        self
    }

    pub fn is_tabbable(mut self, is_tabbable: bool) -> Self {
        self.is_tabbable = is_tabbable;
        self
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn draws_branch(mut self, draws_branch: bool) -> Self {
        self.draws_branch = draws_branch;
        self
    }

    pub fn attempt(mut self, attempt: u32) -> Self {
        self.attempt = attempt;
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn is_retry_pressed(mut self, is_retry_pressed: bool) -> Self {
        self.is_retry_pressed = is_retry_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Some(Callback::new(on_approve));
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Some(Callback::new(on_retry));
        self
    }

    pub fn on_key(mut self, on_key: impl Fn(RowKey) + 'static) -> Self {
        self.on_key = Callback::new(on_key);
        self
    }

    pub fn on_focus(mut self, on_focus: impl Fn(String) + 'static) -> Self {
        self.on_focus = Callback::new(on_focus);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TreeItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            presence,
            motion,
            is_tabbable,
            is_still,
            draws_branch,
            attempt,
            approvals,
            is_approve_pressed,
            is_retry_pressed,
            on_approve,
            on_retry,
            on_key,
            on_focus,
            on_toggle,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let agent_id = row.agent.id.clone();
        let pending = pending_approval_of(&approvals, &agent_id);
        let can_approve = pending.is_some();
        let can_retry = row.agent.status == AgentState::Failed;
        let hint = hint_of(can_approve, can_retry);
        let has_hint = !hint.is_empty();
        let key_id = agent_id.clone();
        let focus_id = agent_id.clone();
        let toggle_id = agent_id.clone();
        html::tag()
            .look(cn([row_look(), presence.look()]))
            .role(Role::TreeItem)
            .aria_level(row.depth + 1)
            .aria_size_of_set(row.set_size)
            .aria_position_in_set(row.position)
            .aria_expanded(expanded_of(&row) == Some("true"))
            .aria_label(row_label_of(&row))
            .when_some(shortcuts_of(can_approve, can_retry), |parent, text| {
                parent.aria_keyshortcuts(text)
            })
            .tabindex(tab_index_of(is_tabbable))
            .data(format!("agent-row={agent_id}"), true)
            .on_key_down(move |event: KeyDownEvent| {
                on_key.call(RowKey {
                    event,
                    agent_id: key_id.clone(),
                });
            })
            .on_focus_in(move |_| on_focus.call(focus_id.clone()))
            .on_click(move |_| on_toggle.call(toggle_id.clone()))
            .child(
                TreeRowContent::new(row.clone(), approvals)
                    .attempt(attempt)
                    .is_still(is_still)
                    .draws_branch(draws_branch)
                    .is_approve_pressed(is_approve_pressed)
                    .is_retry_pressed(is_retry_pressed)
                    .when_some(on_approve, |parent, on_approve| {
                        parent.on_approve(move |event| on_approve.call(event))
                    })
                    .when_some(on_retry, |parent, on_retry| {
                        parent.on_retry(move |event| on_retry.call(event))
                    }),
            )
            .when(has_hint, |parent| {
                parent.child(div().look(Look::new().sr_only()).child(hint))
            })
            .carried(presence)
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
