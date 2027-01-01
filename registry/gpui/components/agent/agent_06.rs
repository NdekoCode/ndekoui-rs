use std::sync::OnceLock;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_agent_run::ClockGateContext;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    AgentStatus as AgentState, ApprovalDecision, ApprovalRequest, ApprovalStatus, RiskLevel,
    RunAgent, RunAgentPatch, RunEvent, RunSnapshot, SeriesSlot, reduce_run,
};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::{rise_presence_of, spring_of};
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::agent_actions::{AgentActions, pending_approval_of};
use super::parts::agent_clock::AgentClock;
use super::parts::agent_status::{AgentStatus, AgentStatusSize, pulsing_ids_of, status_word_of};
use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::cost_figure::CostFigure;
use super::parts::crew::{coder, planner, researcher, reviewer, writer};
use super::parts::demo::{DECIDE_AFTER_MS, pressed_id_of};
use super::parts::focus_later::focus_later;
use super::parts::keyed_height::KeyedHeight;
use super::parts::use_agent_announcement::use_agent_announcement;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum FleetView {
    #[default]
    Rows,
    Cards,
}

impl FleetView {
    const fn value(self) -> &'static str {
        match self {
            Self::Rows => "rows",
            Self::Cards => "cards",
        }
    }

    fn from_value(value: &str) -> Option<Self> {
        match value {
            "rows" => Some(Self::Rows),
            "cards" => Some(Self::Cards),
            _ => None,
        }
    }

    fn list_surface(self) -> Look {
        match self {
            Self::Rows => Look::new()
                .m_0()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
            Self::Cards => Look::new().rounded(theme().radius_xl),
        }
    }

    fn list_layout(self) -> Look {
        match self {
            Self::Rows => Look::new().flex().flex_col().gap_0p5().p_0p5(),
            Self::Cards => Look::new()
                .grid()
                .grid_cols(1)
                .gap_3()
                .at_container(px(448.0), |look| look.grid_cols(2)),
        }
    }

    fn item_look(self) -> Look {
        match self {
            Self::Rows => Look::new().rounded(theme().radius_lg).px_2().py_2(),
            Self::Cards => Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .p_3()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
        }
    }

    fn figures_look(self) -> Look {
        match self {
            Self::Rows => Look::new().flex().flex_col().items_end().text_right(),
            Self::Cards => Look::new()
                .flex()
                .items_baseline()
                .justify_between()
                .gap_3()
                .pt_1(),
        }
    }

    fn sub_list_look(self) -> Look {
        match self {
            Self::Rows => Look::new().pl_9(),
            Self::Cards => Look::new().pl_0(),
        }
    }
}

fn views() -> Vec<Segment> {
    vec![Segment::new("rows", "Rows"), Segment::new("cards", "Cards")]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FleetFilter {
    All,
    NeedsYou,
    Failed,
}

const FILTERS: [FleetFilter; 3] = [FleetFilter::All, FleetFilter::NeedsYou, FleetFilter::Failed];

impl FleetFilter {
    const fn value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::NeedsYou => "needs-you",
            Self::Failed => "failed",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::NeedsYou => "Needs you",
            Self::Failed => "Failed",
        }
    }

    const fn empty_line(self) -> &'static str {
        match self {
            Self::All => "No agents are running",
            Self::NeedsYou => "Nothing waits on you right now",
            Self::Failed => "No agent has failed",
        }
    }

    fn from_value(value: &str) -> Option<Self> {
        FILTERS
            .into_iter()
            .find(|candidate| candidate.value() == value)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct FleetEntry {
    agent: RunAgent,
    sub_agents: Vec<RunAgent>,
    spend: f64,
}

#[derive(Clone)]
struct Attention {
    look: fn() -> Look,
    text: String,
}

const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const QUICK_EXIT: Transition = Transition::tween(0.14, EASE_OUT);

const CARD_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.98),
        ..Target::NONE
    },
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

const FADE_ONLY: PresenceMotion = PresenceMotion {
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
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

fn item_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_ONLY;
    }
    CARD_PRESENCE
}

fn item_transition_look() -> Look {
    Look::new().transition(Moves::COLORS | Moves::SHADOW, 300, Curve::OutStrong)
}

fn sub_agent_row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .flex()
        .items_start()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn total_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn empty_note_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .px_4()
        .py_8()
        .text_center()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn is_main_agent(agent: &RunAgent) -> bool {
    agent.parent_id.is_none()
}

fn cost_of(agent: &RunAgent) -> f64 {
    agent.cost_usd.unwrap_or(0.0)
}

fn total_cost_of(agents: &[RunAgent]) -> f64 {
    let mut total = 0.0;
    for agent in agents {
        total += cost_of(agent);
    }
    total
}

fn spend_of(agent: &RunAgent, sub_agents: &[RunAgent]) -> f64 {
    let own_cost = cost_of(agent);
    let sub_agent_cost = total_cost_of(sub_agents);
    own_cost + sub_agent_cost
}

fn sub_agents_of(agents: &[RunAgent], agent_id: &str) -> Vec<RunAgent> {
    let started = agents
        .iter()
        .filter(|candidate| candidate.parent_id.as_deref() == Some(agent_id));
    started.cloned().collect()
}

fn entries_of(agents: &[RunAgent]) -> Vec<FleetEntry> {
    let main_agents = agents.iter().filter(|agent| is_main_agent(agent));
    let entries = main_agents.map(|agent| {
        let sub_agents = sub_agents_of(agents, &agent.id);
        let spend = spend_of(agent, &sub_agents);
        FleetEntry {
            agent: agent.clone(),
            sub_agents,
            spend,
        }
    });
    entries.collect()
}

fn members_of(entry: &FleetEntry) -> impl Iterator<Item = &RunAgent> {
    let main = std::iter::once(&entry.agent);
    main.chain(&entry.sub_agents)
}

fn needs_person(entry: &FleetEntry, approvals: &[ApprovalRequest]) -> bool {
    let mut members = members_of(entry);
    members.any(|member| pending_approval_of(approvals, &member.id).is_some())
}

fn has_failure(entry: &FleetEntry) -> bool {
    let mut members = members_of(entry);
    members.any(|member| member.status == AgentState::Failed)
}

fn matches_filter(entry: &FleetEntry, filter: FleetFilter, approvals: &[ApprovalRequest]) -> bool {
    match filter {
        FleetFilter::NeedsYou => needs_person(entry, approvals),
        FleetFilter::Failed => has_failure(entry),
        FleetFilter::All => true,
    }
}

fn visible_of(
    entries: &[FleetEntry],
    filter: FleetFilter,
    approvals: &[ApprovalRequest],
) -> Vec<FleetEntry> {
    let matching = entries
        .iter()
        .filter(|entry| matches_filter(entry, filter, approvals));
    matching.cloned().collect()
}

fn count_for(entries: &[FleetEntry], filter: FleetFilter, approvals: &[ApprovalRequest]) -> usize {
    let matching = entries
        .iter()
        .filter(|entry| matches_filter(entry, filter, approvals));
    matching.count()
}

fn count_with_status(agents: &[RunAgent], status: AgentState) -> usize {
    let matching = agents.iter().filter(|agent| agent.status == status);
    matching.count()
}

fn pending_count_of(approvals: &[ApprovalRequest]) -> usize {
    let pending = approvals
        .iter()
        .filter(|approval| approval.status == ApprovalStatus::Pending);
    pending.count()
}

fn attention_of(entry: &FleetEntry, approvals: &[ApprovalRequest]) -> Option<Attention> {
    let waiting = entry
        .sub_agents
        .iter()
        .filter(|sub_agent| pending_approval_of(approvals, &sub_agent.id).is_some());
    let waiting_count = waiting.count();
    let failed_count = count_with_status(&entry.sub_agents, AgentState::Failed);
    if waiting_count > 0 {
        let waiting_word = count_of(waiting_count, "sub-agent", None);
        let text = format!("{waiting_word} waiting");
        let attention = Attention {
            look: || {
                Look::new()
                    .text_xs()
                    .line_height(rems(1.0))
                    .text_color(theme().warning_foreground)
            },
            text,
        };
        return Some(attention);
    }
    if failed_count > 0 {
        let failed_word = count_of(failed_count, "sub-agent", None);
        let text = format!("{failed_word} failed");
        let attention = Attention {
            look: || {
                Look::new()
                    .text_xs()
                    .line_height(rems(1.0))
                    .text_color(theme().destructive_ink)
            },
            text,
        };
        return Some(attention);
    }
    None
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn toggle_label_of(entry: &FleetEntry, is_open: bool) -> String {
    let sub_agents = count_of(entry.sub_agents.len(), "sub-agent", None);
    let name = &entry.agent.name;
    if is_open {
        return format!("Hide the {sub_agents} of {name}");
    }
    format!("Show the {sub_agents} of {name}")
}

fn with_open(open_ids: &[String], agent_id: &str, is_open: bool) -> Vec<String> {
    let others = open_ids
        .iter()
        .filter(|open_id| open_id.as_str() != agent_id);
    let mut next: Vec<String> = others.cloned().collect();
    if is_open {
        next.push(agent_id.to_string());
    }
    next
}

fn layout_key_of(view: FleetView, entries: &[FleetEntry]) -> String {
    let ids: Vec<&str> = entries
        .iter()
        .map(|entry| entry.agent.id.as_str())
        .collect();
    let joined = ids.join(" ");
    format!("{}|{joined}", view.value())
}

fn main_pulsing_ids_of(entries: &[FleetEntry]) -> Vec<String> {
    let main_agents: Vec<RunAgent> = entries.iter().map(|entry| entry.agent.clone()).collect();
    pulsing_ids_of(&main_agents)
}

fn is_gate_open(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open()
}

fn hidden_of(is_empty: bool) -> Look {
    if is_empty {
        return Look::new().hidden();
    }
    Look::new()
}

fn empty_filters_of(is_empty: bool, filter: FleetFilter) -> Vec<FleetFilter> {
    if is_empty {
        return vec![filter];
    }
    Vec::new()
}

fn filter_counts_of(
    entries: &[FleetEntry],
    approvals: &[ApprovalRequest],
) -> Vec<(FleetFilter, f64)> {
    let mut counts = Vec::new();
    for filter in FILTERS {
        let counted = count_for(entries, filter, approvals);
        counts.push((filter, counted as f64));
    }
    counts
}

fn focus_row(agent_id: String) {
    let selector = format!("[data-sub-agent=\"{agent_id}\"]");
    focus_later(selector);
}

pub struct Agent06 {
    key: Key,
}

component!(Agent06);
ndekoui_gpui::default_new!(Agent06);

#[allow(dead_code)]
impl Agent06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let is_finished = session.is_finished();
        let agents = state.run.agents.clone();
        let message = use_agent_announcement(window, cx, &agents, announcement_of);
        let can_replay = is_finished && !is_autoplaying;
        let spoken = spoken_unless(is_autoplaying, &message).to_string();
        let pressed_approve_id = pressed_id_of(pressed, "approve", CLAUSE_FINDER_ID);
        let pressed_retry_id = pressed_id_of(pressed, "retry", TEST_RUNNER_ID);
        let pressed_toggle_id = pressed_toggle_of(pressed);
        let kept = use_kept_height(window, cx);
        let approve = EventHandler::new(move |approval_id: String| {
            session.act(FleetAction::Approve(approval_id));
            timeouts.schedule(
                move || session.act(FleetAction::Shared),
                u64::from(SHARE_MS),
            );
        });
        let retry = EventHandler::new(move |agent_id: String| {
            let landed_id = agent_id.clone();
            session.act(FleetAction::Retry(agent_id));
            timeouts.schedule(
                move || session.act(FleetAction::Retried(landed_id)),
                RETRY_MS,
            );
        });
        let change_view =
            EventHandler::new(move |next: FleetView| session.act(FleetAction::View(next)));
        let change_open = EventHandler::new(move |(agent_id, is_open): (String, bool)| {
            session.act(FleetAction::Open(agent_id, is_open));
        });
        let replay = move |_| {
            timeouts.clear_all();
            session.restart();
        };
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(48.5))
                    .w_full()
                    .max_w(rems(44.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    AgentFleet::new(
                        agents,
                        state.run.approvals.clone(),
                        state.view,
                        state.open_ids.clone(),
                    )
                    .earlier_spend(EARLIER_SPEND)
                    .on_approve(move |event| approve.call(event))
                    .on_retry(move |event| retry.call(event))
                    .on_view_change(move |event| change_view.call(event))
                    .on_open_change(move |event| change_open.call(event))
                    .when_some(pressed_approve_id, |parent, pressed_approve_id| {
                        parent.pressed_approve_id(pressed_approve_id)
                    })
                    .when_some(pressed_retry_id, |parent, pressed_retry_id| {
                        parent.pressed_retry_id(pressed_retry_id)
                    })
                    .when_some(pressed_toggle_id, |parent, pressed_toggle_id| {
                        parent.pressed_toggle_id(pressed_toggle_id)
                    }),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay(replay)),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

struct FleetTotal {
    key: Key,
    label: &'static str,
    note: Option<&'static str>,
    children: Vec<AnyElement>,
}

component!(FleetTotal);

impl FleetTotal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            note: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn note(mut self, note: &'static str) -> Self {
        self.note = Some(note);
        self
    }
}

impl ParentElement for FleetTotal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FleetTotal {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            note,
            children,
            ..
        } = self;

        div()
            .look(total_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .children(children),
            )
            .when_some(note, |parent, note| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(11.0)),
                        )
                        .child(note),
                )
            })
    }
}

struct AgentFleet {
    key: Key,
    agents: Vec<RunAgent>,
    approvals: Vec<ApprovalRequest>,
    earlier_spend: f64,
    on_approve: EventHandler<String>,
    on_retry: EventHandler<String>,
    view: FleetView,
    on_view_change: EventHandler<FleetView>,
    open_ids: Vec<String>,
    on_open_change: EventHandler<(String, bool)>,
    pressed_approve_id: Option<String>,
    pressed_retry_id: Option<String>,
    pressed_toggle_id: Option<String>,
}

component!(AgentFleet);

impl AgentFleet {
    #[track_caller]
    pub fn new(
        agents: Vec<RunAgent>,
        approvals: Vec<ApprovalRequest>,
        view: FleetView,
        open_ids: Vec<String>,
    ) -> Self {
        Self {
            key: Key::here(),
            agents,
            approvals,
            earlier_spend: 0.0,
            on_approve: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
            view,
            on_view_change: Callback::new(|_| {}),
            open_ids,
            on_open_change: Callback::new(|_| {}),
            pressed_approve_id: None,
            pressed_retry_id: None,
            pressed_toggle_id: None,
        }
    }

    pub fn earlier_spend(mut self, earlier_spend: f64) -> Self {
        self.earlier_spend = earlier_spend;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }

    pub fn on_view_change(mut self, on_view_change: impl Fn(FleetView) + 'static) -> Self {
        self.on_view_change = Callback::new(on_view_change);
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn((String, bool)) + 'static) -> Self {
        self.on_open_change = Callback::new(on_open_change);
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

    pub fn pressed_toggle_id(mut self, pressed_toggle_id: impl Into<String>) -> Self {
        self.pressed_toggle_id = Some(pressed_toggle_id.into());
        self
    }
}

impl RenderOnce for AgentFleet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agents,
            approvals,
            earlier_spend,
            on_approve,
            on_retry,
            view,
            on_view_change,
            open_ids,
            on_open_change,
            pressed_approve_id,
            pressed_retry_id,
            pressed_toggle_id,
            ..
        } = self;

        let filter = use_signal(window, cx, || FleetFilter::All);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let item_motion = item_presence_of(reduce);
        let rise = rise_presence_of(reduce);
        let spring = spring_of(reduce);
        let chosen = filter();
        let entries = entries_of(&agents);
        let visible_entries = visible_of(&entries, chosen, &approvals);
        let pulsing_ids = main_pulsing_ids_of(&entries);
        let filter_counts = filter_counts_of(&entries, &approvals);
        let layout_key = layout_key_of(view, &visible_entries);
        let is_empty = visible_entries.is_empty();
        let running_count = count_with_status(&agents, AgentState::Running) as f64;
        let waiting_count = pending_count_of(&approvals) as f64;
        let failed_count = count_with_status(&agents, AgentState::Failed) as f64;
        let agent_spend = total_cost_of(&agents);
        let spend_today = earlier_spend + agent_spend;
        let filter_values = vec![chosen.value().to_string()];
        let change_filter = move |values: Vec<String>| {
            let Some(next) = values.first() else {
                return;
            };
            let Some(found) = FleetFilter::from_value(next) else {
                return;
            };
            filter.set(found);
        };
        let change_view = move |value: String| {
            let Some(next) = FleetView::from_value(&value) else {
                return;
            };
            on_view_change.call(next);
        };
        let shown_open_ids = open_ids.clone();
        let toggle = EventHandler::new(move |agent_id: String| {
            let is_open = !open_ids.contains(&agent_id);
            on_open_change.call((agent_id, is_open));
        });
        let show_all = EventHandler::new(move |_: ClickEvent| filter.set(FleetFilter::All));
        let frame_look = cn([
            item_transition_look(),
            view.list_surface(),
            hidden_of(is_empty),
        ]);
        let list_look = cn([Look::new().relative(), view.list_layout()]);
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout_key, &spring, reduce);
        let rows = use_presence_list(
            window,
            cx,
            &visible_entries,
            |entry: &FleetEntry| entry.agent.id.clone(),
            PresenceMode::PopLayout,
        );
        let item_rows = rows.rows();
        let empty_filters = empty_filters_of(is_empty, chosen);
        let notes = use_presence_list(
            window,
            cx,
            &empty_filters,
            |shown: &FleetFilter| *shown,
            PresenceMode::Sync,
        );
        let note_rows = notes.rows();
        div()
            .look(Look::new().container().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Agent fleet")
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_2()
                            .at_container(px(448.0), |look| look.grid_cols(4)),
                    )
                    .child(
                        FleetTotal::new()
                            .label("Running")
                            .child(MotionNumber::new().value(running_count)),
                    )
                    .child(
                        FleetTotal::new()
                            .label("Waiting on you")
                            .child(MotionNumber::new().value(waiting_count)),
                    )
                    .child(
                        FleetTotal::new()
                            .label("Failed")
                            .child(MotionNumber::new().value(failed_count)),
                    )
                    .child(
                        FleetTotal::new()
                            .label("Spend today")
                            .note("Illustrative")
                            .child(CostFigure::new().usd(spend_today)),
                    ),
            )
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
                        ToggleGroup::new()
                            .look(Look::new().gap_1())
                            .aria_label("Show agents")
                            .value(filter_values)
                            .on_value_change(change_filter)
                            .travel(true)
                            .size(ToggleSize::Sm)
                            .children(filter_counts.into_iter().map(|(candidate, count)| {
                                ToggleGroupItem::new()
                                    .key(candidate.value())
                                    .look(
                                        Look::new()
                                            .rounded_full()
                                            .px_3()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .value(candidate.value())
                                    .child(candidate.label())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .tabular(),
                                            )
                                            .child(MotionNumber::new().value(count)),
                                    )
                            })),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_32())
                            .value(view.value())
                            .segments(views())
                            .on_value_change(change_view)
                            .label("Layout"),
                    ),
            )
            .child(
                KeyedHeight::new()
                    .look(frame_look)
                    .change_key(layout_key)
                    .child(
                        div()
                            .look(list_look)
                            .role(Role::List)
                            .aria_label("Main agents")
                            .children(item_rows.into_iter().map(|row| {
                                FleetItem::new(
                                    row.item,
                                    row.presence,
                                    item_motion,
                                    view,
                                    approvals.clone(),
                                )
                                .key(row.key.clone())
                                .is_open(shown_open_ids.contains(&row.key))
                                .is_still(!pulsing_ids.contains(&row.key))
                                .is_toggle_pressed(
                                    pressed_toggle_id.as_deref() == Some(row.key.as_str()),
                                )
                                .when_some(
                                    pressed_approve_id.clone(),
                                    |parent, pressed_approve_id| {
                                        parent.pressed_approve_id(pressed_approve_id)
                                    },
                                )
                                .when_some(pressed_retry_id.clone(), |parent, pressed_retry_id| {
                                    parent.pressed_retry_id(pressed_retry_id)
                                })
                                .on_toggle({
                                    let toggle = toggle.clone();
                                    move |event| toggle.call(event)
                                })
                                .on_approve({
                                    let on_approve = on_approve.clone();
                                    move |event| on_approve.call(event)
                                })
                                .on_retry({
                                    let on_retry = on_retry.clone();
                                    move |event| on_retry.call(event)
                                })
                            })),
                    ),
            )
            .children(note_rows.into_iter().map(|row| {
                EmptyNote::new(row.item, row.presence, rise)
                    .key(row.key.value())
                    .on_show_all({
                        let show_all = show_all.clone();
                        move |event| show_all.call(event)
                    })
            }))
    }
}

struct EmptyNote {
    key: Key,
    filter: FleetFilter,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_show_all: EventHandler<ClickEvent>,
}

component!(EmptyNote);

impl EmptyNote {
    #[track_caller]
    pub fn new(filter: FleetFilter, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            filter,
            presence,
            motion,
            on_show_all: Callback::new(|_| {}),
        }
    }

    pub fn on_show_all(mut self, on_show_all: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_show_all = Callback::new(on_show_all);
        self
    }
}

impl RenderOnce for EmptyNote {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            filter,
            presence,
            motion,
            on_show_all,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([empty_note_look(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child(filter.empty_line()),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |event| on_show_all.call(event))
                    .child("Show all agents"),
            )
            .carried(presence)
    }
}

struct FleetItem {
    key: Key,
    entry: FleetEntry,
    presence: PresenceRow,
    motion: PresenceMotion,
    view: FleetView,
    approvals: Vec<ApprovalRequest>,
    is_open: bool,
    is_still: bool,
    is_toggle_pressed: bool,
    pressed_approve_id: Option<String>,
    pressed_retry_id: Option<String>,
    on_toggle: EventHandler<String>,
    on_approve: EventHandler<String>,
    on_retry: EventHandler<String>,
}

component!(FleetItem);

impl FleetItem {
    #[track_caller]
    pub fn new(
        entry: FleetEntry,
        presence: PresenceRow,
        motion: PresenceMotion,
        view: FleetView,
        approvals: Vec<ApprovalRequest>,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
            view,
            approvals,
            is_open: false,
            is_still: false,
            is_toggle_pressed: false,
            pressed_approve_id: None,
            pressed_retry_id: None,
            on_toggle: Callback::new(|_| {}),
            on_approve: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn is_toggle_pressed(mut self, is_toggle_pressed: bool) -> Self {
        self.is_toggle_pressed = is_toggle_pressed;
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

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }
}

impl RenderOnce for FleetItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            view,
            approvals,
            is_open,
            is_still,
            is_toggle_pressed,
            pressed_approve_id,
            pressed_retry_id,
            on_toggle,
            on_approve,
            on_retry,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let panel_id = use_id(window, cx);
        let gate = try_use_context::<ClockGateContext>(window, cx);
        let is_watched = is_gate_open(gate);
        let are_sub_clocks_live = is_open && is_watched;
        let agent = entry.agent.clone();
        let has_sub_agents = !entry.sub_agents.is_empty();
        let attention = attention_of(&entry, &approvals);
        let model = agent.model.clone();
        let model = model.unwrap_or_default();
        let task = agent.task.clone();
        let task = task.unwrap_or_default();
        let item_look = cn([item_transition_look(), view.item_look()]);
        let figures_look = cn([Look::new().text_size(px(13.0)), view.figures_look()]);
        let toggle_label = toggle_label_of(&entry, is_open);
        let toggle_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_toggle_pressed),
        ]);
        let chevron_look = cn([
            Look::new().transition(Moves::MOVE, 200, Curve::OutStrong),
            chevron_turn_of(is_open),
        ]);
        let toggle_id = agent.id.clone();
        let tile = div()
            .look(Look::new().flex_shrink_0())
            .child(AgentTile::new(agent.series).name(agent.name.clone()));
        let title = div()
            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(agent.name.clone()),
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
                    .child(model),
            );
        let meta = div()
            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground.opacity(0.85))
                            .line_clamp(2)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(task),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_0p5(),
                    )
                    .child(AgentStatus::new(agent.status).is_still(is_still))
                    .when_some(attention, |parent, attention| {
                        parent.child(div().look((attention.look)()).child(attention.text.clone()))
                    }),
            );
        let figures = div()
            .look(figures_look)
            .child(
                div()
                    .look(
                        Look::new()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(CostFigure::new().usd(entry.spend)),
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
            );
        let toggle = div()
            .look(Look::new().flex_shrink_0())
            .when(has_sub_agents, |parent| {
                parent.child(
                    Button::new()
                        .look(toggle_look)
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_expanded(is_open)
                        .aria_label(toggle_label)
                        .on_click(move |_: ClickEvent| on_toggle.call(toggle_id.clone()))
                        .child(ChevronDownIcon::new().look(chevron_look)),
                )
            });
        let summary = match view {
            FleetView::Rows => div()
                .look(Look::new().flex().items_start().gap_x_3())
                .child(tile)
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_y_1())
                        .child(title)
                        .child(meta),
                )
                .child(figures)
                .child(toggle),
            FleetView::Cards => div()
                .look(Look::new().flex().flex_col().gap_y_1())
                .child(
                    div()
                        .look(Look::new().flex().items_start().gap_x_3())
                        .child(tile)
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1())
                                .child(title),
                        )
                        .child(toggle),
                )
                .child(meta)
                .child(figures),
        };
        div()
            .look(cn([item_look, presence.look()]))
            .child(summary)
            .when(has_sub_agents, |parent| {
                parent.child(
                    div().child(
                        Fold::new()
                            .look(view.sub_list_look())
                            .open(is_open)
                            .id(panel_id)
                            .child(
                                ClockGate::new().is_active(are_sub_clocks_live).child(
                                    SubAgentList::new(entry.sub_agents.clone(), approvals)
                                        .owner_name(agent.name.clone())
                                        .when_some(
                                            pressed_approve_id,
                                            |parent, pressed_approve_id| {
                                                parent.pressed_approve_id(pressed_approve_id)
                                            },
                                        )
                                        .when_some(pressed_retry_id, |parent, pressed_retry_id| {
                                            parent.pressed_retry_id(pressed_retry_id)
                                        })
                                        .on_approve(move |event| on_approve.call(event))
                                        .on_retry(move |event| on_retry.call(event)),
                                ),
                            ),
                    ),
                )
            })
            .carried(presence)
    }
}

struct SubAgentList {
    key: Key,
    owner_name: String,
    sub_agents: Vec<RunAgent>,
    approvals: Vec<ApprovalRequest>,
    pressed_approve_id: Option<String>,
    pressed_retry_id: Option<String>,
    on_approve: EventHandler<String>,
    on_retry: EventHandler<String>,
}

component!(SubAgentList);

impl SubAgentList {
    #[track_caller]
    pub fn new(sub_agents: Vec<RunAgent>, approvals: Vec<ApprovalRequest>) -> Self {
        Self {
            key: Key::here(),
            owner_name: String::new(),
            sub_agents,
            approvals,
            pressed_approve_id: None,
            pressed_retry_id: None,
            on_approve: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
        }
    }

    pub fn owner_name(mut self, owner_name: impl Into<String>) -> Self {
        self.owner_name = owner_name.into();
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

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }
}

impl RenderOnce for SubAgentList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            owner_name,
            sub_agents,
            approvals,
            pressed_approve_id,
            pressed_retry_id,
            on_approve,
            on_retry,
            ..
        } = self;

        let label = format!("Sub-agents of {owner_name}");
        div()
            .look(Look::new().flex().flex_col().gap_1().pt_2())
            .role(Role::List)
            .aria_label(label)
            .children(sub_agents.into_iter().map(|sub_agent| {
                SubAgentRow::new(sub_agent.clone(), approvals.clone())
                    .key(sub_agent.id.clone())
                    .is_approve_pressed(
                        pressed_approve_id.as_deref() == Some(sub_agent.id.as_str()),
                    )
                    .is_retry_pressed(pressed_retry_id.as_deref() == Some(sub_agent.id.as_str()))
                    .on_approve({
                        let on_approve = on_approve.clone();
                        move |event| on_approve.call(event)
                    })
                    .on_retry({
                        let on_retry = on_retry.clone();
                        move |event| on_retry.call(event)
                    })
            }))
    }
}

struct SubAgentRow {
    key: Key,
    agent: RunAgent,
    approvals: Vec<ApprovalRequest>,
    is_approve_pressed: bool,
    is_retry_pressed: bool,
    on_approve: EventHandler<String>,
    on_retry: EventHandler<String>,
}

component!(SubAgentRow);

impl SubAgentRow {
    #[track_caller]
    pub fn new(agent: RunAgent, approvals: Vec<ApprovalRequest>) -> Self {
        Self {
            key: Key::here(),
            agent,
            approvals,
            is_approve_pressed: false,
            is_retry_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
        }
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
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(String) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }
}

impl RenderOnce for SubAgentRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            approvals,
            is_approve_pressed,
            is_retry_pressed,
            on_approve,
            on_retry,
            ..
        } = self;

        let cost = cost_of(&agent);
        let task = agent.task.clone();
        let task = task.unwrap_or_default();
        let sub_agent_id = agent.id.clone();
        html::tag()
            .look(sub_agent_row_look())
            .tabindex(-1)
            .data(format!("sub-agent={sub_agent_id}"), true)
            .child(
                AgentTile::new(agent.series)
                    .look(Look::new().mt_px())
                    .name(agent.name.clone())
                    .size(AgentTileSize::Sm),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_x_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name.clone()),
                            )
                            .child(
                                AgentStatus::new(agent.status)
                                    .size(AgentStatusSize::Sm)
                                    .is_still(true),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(task),
                    )
                    .child(
                        AgentActions::new(agent.clone(), approvals)
                            .on_approve(move |event| on_approve.call(event))
                            .on_retry(move |event| on_retry.call(event))
                            .on_decided(focus_row)
                            .is_approve_pressed(is_approve_pressed)
                            .is_retry_pressed(is_retry_pressed),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(div().child(CostFigure::new().usd(cost)))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(AgentClock::new(agent)),
                    ),
            )
    }
}

const MINUTE_MS: f64 = 60_000.0;

const EARLIER_SPEND: f64 = 9.42;

const RETRY_MS: u64 = 1800;

const SHARE_MS: u32 = 1400;

const LOOP_AFTER_MS: f64 = 3000.0;

const TEST_RUNNER_ID: &str = "test-runner";

const CLAUSE_FINDER_ID: &str = "clause-finder";

const SHARE_APPROVAL_ID: &str = "share-summary";

const TOGGLE_PREFIX: &str = "toggle:";

const CODER_TOGGLE: &str = "toggle:coder";

const REVIEWER_TOGGLE: &str = "toggle:reviewer";

fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn since(minutes: f64) -> f64 {
    let ago = minutes * MINUTE_MS;
    loaded_at() - ago
}

fn lead(agent: RunAgent, task: &str, cost_usd: f64, minutes: f64) -> RunAgent {
    RunAgent {
        parent_id: None,
        status: AgentState::Running,
        task: Some(task.to_string()),
        cost_usd: Some(cost_usd),
        started_at: Some(since(minutes)),
        ..agent
    }
}

fn helper(id: &str, name: &str, series: SeriesSlot, model: &str, parent_id: &str) -> RunAgent {
    RunAgent {
        id: id.to_string(),
        name: name.to_string(),
        series,
        status: AgentState::Running,
        model: Some(model.to_string()),
        parent_id: Some(parent_id.to_string()),
        ..RunAgent::default()
    }
}

fn working(agent: RunAgent, task: &str, cost_usd: f64, minutes: f64) -> RunAgent {
    RunAgent {
        task: Some(task.to_string()),
        cost_usd: Some(cost_usd),
        started_at: Some(since(minutes)),
        ..agent
    }
}

fn ended(agent: RunAgent, minutes: f64) -> RunAgent {
    RunAgent {
        status: AgentState::Done,
        ended_at: Some(since(minutes)),
        ..agent
    }
}

fn fleet() -> Vec<RunAgent> {
    let price_reader = helper(
        "price-reader",
        "Price reader",
        SeriesSlot::Two,
        "Claude Haiku",
        "researcher",
    );
    let feed_reader = helper(
        "feed-reader",
        "Feed reader",
        SeriesSlot::Two,
        "Claude Haiku",
        "researcher",
    );
    let test_runner = helper(
        TEST_RUNNER_ID,
        "Test runner",
        SeriesSlot::Five,
        "Claude Haiku",
        "coder",
    );
    let log_reader = helper(
        "log-reader",
        "Log reader",
        SeriesSlot::Five,
        "Claude Haiku",
        "coder",
    );
    let clause_finder = helper(
        CLAUSE_FINDER_ID,
        "Clause finder",
        SeriesSlot::Four,
        "Claude Sonnet",
        "reviewer",
    );
    let feed_reader = working(
        feed_reader,
        "Read the Ostrava Supply price feed",
        0.034,
        9.0,
    );
    let log_reader = working(
        log_reader,
        "Found the timeout in the payment mock",
        0.047,
        15.0,
    );
    let planner = lead(planner(), "Drafted the Q4 roadmap in 9 themes", 0.884, 26.0);
    vec![
        lead(
            researcher(),
            "Watching competitor prices for the spring catalogue",
            0.412,
            12.0,
        ),
        working(
            price_reader,
            "Reading 6 product pages on Larkfield Goods",
            0.061,
            3.0,
        ),
        ended(feed_reader, 7.0),
        lead(
            writer(),
            "Writing the release notes for version 4.2",
            0.188,
            4.0,
        ),
        lead(coder(), "Fixing the flaky checkout test", 1.204, 21.0),
        working(test_runner, "Running checkout.spec.ts 20 times", 0.092, 2.0),
        ended(log_reader, 11.0),
        lead(
            reviewer(),
            "Checking the Fernhill Foods supply contract",
            0.356,
            7.0,
        ),
        working(
            clause_finder,
            "Listing the renewal and penalty clauses",
            0.073,
            5.0,
        ),
        ended(planner, 2.0),
    ]
}

fn share_approval() -> ApprovalRequest {
    ApprovalRequest {
        id: SHARE_APPROVAL_ID.to_string(),
        title: "Share the contract summary with legal@fernhill.example".to_string(),
        risk: RiskLevel::Medium,
        agent_id: Some(CLAUSE_FINDER_ID.to_string()),
        ..ApprovalRequest::default()
    }
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "fleet".to_string(),
        agents: fleet(),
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

fn task_patch(status: AgentState, task: &str) -> RunAgentPatch {
    RunAgentPatch {
        status: Some(status),
        task: Some(task.to_string()),
        ..RunAgentPatch::default()
    }
}

#[derive(Clone, Debug, PartialEq)]
struct FleetState {
    run: RunSnapshot,
    view: FleetView,
    open_ids: Vec<String>,
    retried_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
enum FleetAction {
    Events(RunBatch),
    Approve(String),
    Shared,
    Retry(String),
    Retried(String),
    View(FleetView),
    Open(String, bool),
}

type FleetStep = SessionStep<FleetState, FleetAction>;

fn initial() -> FleetState {
    FleetState {
        run: initial_run(),
        view: FleetView::Rows,
        open_ids: Vec::new(),
        retried_ids: Vec::new(),
    }
}

fn agent_of<'a>(state: &'a FleetState, agent_id: &str) -> Option<&'a RunAgent> {
    let agents = &state.run.agents;
    agents.iter().find(|agent| agent.id == agent_id)
}

fn has_status(state: &FleetState, agent_id: &str, status: AgentState) -> bool {
    let agent = agent_of(state, agent_id);
    agent.is_some_and(|agent| agent.status == status)
}

fn with_approval(state: &FleetState, approval_id: &str, now: f64) -> FleetState {
    let resolution = RunEvent::ApprovalResolved {
        id: approval_id.to_string(),
        decision: ApprovalDecision::Approved,
        scope: None,
    };
    let sharing = task_patch(AgentState::Running, "Sharing the summary with legal");
    let checking = task_patch(
        AgentState::Running,
        "Checking the Fernhill Foods supply contract",
    );
    let events = vec![
        resolution,
        patch(CLAUSE_FINDER_ID, sharing),
        patch("reviewer", checking),
    ];
    let run = apply_batch_at(&state.run, &batch_of(events), now);
    FleetState {
        run,
        ..state.clone()
    }
}

fn has_approved_share(state: &FleetState) -> bool {
    let approvals = &state.run.approvals;
    approvals.iter().any(|approval| {
        let is_share = approval.id == SHARE_APPROVAL_ID;
        let is_approved = approval.status == ApprovalStatus::Approved;
        is_share && is_approved
    })
}

fn with_share_landed(state: &FleetState, now: f64) -> FleetState {
    let is_running = has_status(state, CLAUSE_FINDER_ID, AgentState::Running);
    let is_sharing = is_running && has_approved_share(state);
    if !is_sharing {
        return state.clone();
    }
    let landed = status_patch(AgentState::Done, "Shared the summary with legal", 0.097);
    let landed = patch(CLAUSE_FINDER_ID, landed);
    let run = reduce_run(state.run.clone(), landed, now);
    FleetState {
        run,
        ..state.clone()
    }
}

fn without_times(run: RunSnapshot, agent_id: &str) -> RunSnapshot {
    let mut next = run;
    for agent in next.agents.iter_mut() {
        if agent.id == agent_id {
            agent.started_at = None;
            agent.ended_at = None;
        }
    }
    next
}

fn with_retry(state: &FleetState, agent_id: &str, now: f64) -> FleetState {
    let is_failed = has_status(state, agent_id, AgentState::Failed);
    if !is_failed {
        return state.clone();
    }
    let second_try = task_patch(
        AgentState::Running,
        "Second try with a longer payment timeout",
    );
    let fixing = RunAgentPatch {
        task: Some("Fixing the flaky checkout test".to_string()),
        ..RunAgentPatch::default()
    };
    let events = vec![patch(agent_id, second_try), patch("coder", fixing)];
    let cleared = without_times(state.run.clone(), agent_id);
    let run = apply_batch_at(&cleared, &batch_of(events), now);
    let mut retried_ids = state.retried_ids.clone();
    retried_ids.push(agent_id.to_string());
    FleetState {
        run,
        retried_ids,
        ..state.clone()
    }
}

fn with_retry_landed(state: &FleetState, agent_id: &str, now: f64) -> FleetState {
    let is_running = has_status(state, agent_id, AgentState::Running);
    let was_retried = state.retried_ids.iter().any(|retried| retried == agent_id);
    let is_retrying = is_running && was_retried;
    if !is_retrying {
        return state.clone();
    }
    let landed = status_patch(
        AgentState::Done,
        "checkout.spec.ts passed 20 times in a row",
        0.141,
    );
    let landed = patch(agent_id, landed);
    let run = reduce_run(state.run.clone(), landed, now);
    FleetState {
        run,
        ..state.clone()
    }
}

fn apply_at(state: &FleetState, action: &FleetAction, now: f64) -> FleetState {
    match action {
        FleetAction::Approve(approval_id) => with_approval(state, approval_id, now),
        FleetAction::Shared => with_share_landed(state, now),
        FleetAction::Retry(agent_id) => with_retry(state, agent_id, now),
        FleetAction::Retried(agent_id) => with_retry_landed(state, agent_id, now),
        FleetAction::View(view) => FleetState {
            view: *view,
            ..state.clone()
        },
        FleetAction::Open(agent_id, is_open) => {
            let open_ids = with_open(&state.open_ids, agent_id, *is_open);
            FleetState {
                open_ids,
                ..state.clone()
            }
        }
        FleetAction::Events(events) => {
            let run = apply_batch_at(&state.run, events, now);
            FleetState {
                run,
                ..state.clone()
            }
        }
    }
}

fn reducer(state: &FleetState, action: &FleetAction) -> FleetState {
    apply_at(state, action, now_ms())
}

fn apply_after_loading(state: &FleetState, action: &FleetAction, since_start: f64) -> FleetState {
    let at = loaded_at() + since_start;
    apply_at(state, action, at)
}

fn landing(after: f64, events: Vec<RunEvent>) -> FleetStep {
    let action = FleetAction::Events(batch_of(events));
    SessionStep::new(after, action)
}

fn demo(after: f64, action: FleetAction) -> FleetStep {
    SessionStep::new(after, action).by(StepBy::Demo)
}

fn fold(after: f64, agent_id: &str, toggle: &'static str, is_open: bool) -> FleetStep {
    let action = FleetAction::Open(agent_id.to_string(), is_open);
    demo(after, action).press(toggle)
}

fn script() -> Vec<FleetStep> {
    let price_read = RunAgentPatch {
        cost_usd: Some(0.083),
        ..RunAgentPatch::default()
    };
    let timed_out = status_patch(
        AgentState::Failed,
        "Run 7 of 20 timed out on the payment step",
        0.118,
    );
    let coder_waits = RunAgentPatch {
        task: Some("Waits for the test runner".to_string()),
        cost_usd: Some(1.231),
        ..RunAgentPatch::default()
    };
    let notes_ready = status_patch(
        AgentState::Done,
        "Release notes ready: 12 changes, 3 fixes",
        0.214,
    );
    let wants_share = status_patch(
        AgentState::Waiting,
        "Wants to share its summary with legal",
        0.091,
    );
    let reviewer_waits = task_patch(AgentState::Waiting, "Waits on the clause finder");
    let pages_read = status_patch(
        AgentState::Done,
        "Read 6 product pages, 2 prices changed",
        0.104,
    );
    let prices_found = status_patch(
        AgentState::Done,
        "Found 2 price changes on Larkfield Goods",
        0.437,
    );
    let retry = FleetAction::Retry(TEST_RUNNER_ID.to_string());
    let approve = FleetAction::Approve(SHARE_APPROVAL_ID.to_string());
    let retried = FleetAction::Retried(TEST_RUNNER_ID.to_string());
    vec![
        landing(1600.0, vec![patch("price-reader", price_read)]),
        landing(1400.0, vec![patch(TEST_RUNNER_ID, timed_out)]),
        landing(1200.0, vec![patch("coder", coder_waits)]),
        fold(900.0, "coder", CODER_TOGGLE, true),
        demo(DECIDE_AFTER_MS, retry).press("retry"),
        landing(1500.0, vec![patch("writer", notes_ready)]),
        SessionStep::new(300.0, retried),
        fold(1400.0, "coder", CODER_TOGGLE, false),
        landing(
            900.0,
            vec![
                patch(CLAUSE_FINDER_ID, wants_share),
                RunEvent::ApprovalRequested(share_approval()),
            ],
        ),
        landing(300.0, vec![patch("reviewer", reviewer_waits)]),
        fold(900.0, "reviewer", REVIEWER_TOGGLE, true),
        demo(DECIDE_AFTER_MS, approve).press("approve"),
        SessionStep::new(f64::from(SHARE_MS), FleetAction::Shared),
        fold(1400.0, "reviewer", REVIEWER_TOGGLE, false),
        demo(1100.0, FleetAction::View(FleetView::Cards)),
        landing(1800.0, vec![patch("price-reader", pages_read)]),
        landing(600.0, vec![patch("researcher", prices_found)]),
        demo(2000.0, FleetAction::View(FleetView::Rows)),
    ]
}

fn session_config() -> SessionConfig<FleetState, FleetAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_after_loading);
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn pressed_toggle_of(pressed: Option<&str>) -> Option<String> {
    let toggled = pressed?.strip_prefix(TOGGLE_PREFIX)?;
    Some(toggled.to_string())
}

fn announcement_of(agent: &RunAgent) -> String {
    let word = status_word_of(agent.status);
    let task = agent.task.clone().unwrap_or_default();
    format!("{}: {word}. {task}", agent.name)
}
