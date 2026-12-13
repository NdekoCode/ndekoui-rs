use std::sync::OnceLock;

use leptos::ev;
use leptos::html::{Div, Ul};
use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

/// How the main agents are laid out.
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

    /// The places of an item's parts, as the item's inline style.
    const fn grid_style(self) -> &'static str {
        match self {
            Self::Rows => {
                "grid-template-columns:auto minmax(0, 1fr) auto auto;grid-template-areas:'tile title figures toggle' 'tile meta figures toggle'"
            }
            Self::Cards => {
                "grid-template-columns:auto minmax(0, 1fr) auto;grid-template-areas:'tile title toggle' 'meta meta meta' 'figures figures figures'"
            }
        }
    }

    const fn list_surface(self) -> &'static str {
        match self {
            Self::Rows => {
                "m-0 bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            }
            Self::Cards => "rounded-xl",
        }
    }

    const fn list_layout(self) -> &'static str {
        match self {
            Self::Rows => "flex flex-col gap-0.5 p-0.5",
            Self::Cards => "grid grid-cols-1 gap-3 @md:grid-cols-2",
        }
    }

    const fn item_class(self) -> &'static str {
        match self {
            Self::Rows => "rounded-lg px-2 py-2",
            Self::Cards => {
                "bg-card hairline-ring ring-border rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            }
        }
    }

    const fn figures_class(self) -> &'static str {
        match self {
            Self::Rows => "flex flex-col items-end text-end",
            Self::Cards => "flex items-baseline justify-between gap-3 pt-1",
        }
    }

    const fn sub_list_class(self) -> &'static str {
        match self {
            Self::Rows => "ps-9",
            Self::Cards => "ps-0",
        }
    }
}

fn views() -> Vec<Segment> {
    vec![Segment::new("rows", "Rows"), Segment::new("cards", "Cards")]
}

/// Which main agents show.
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

/// A main agent, the sub-agents it started and what they spent together.
#[derive(Clone, Debug, PartialEq)]
struct FleetEntry {
    agent: RunAgent,
    sub_agents: Vec<RunAgent>,
    spend: f64,
}

/// What an item says when its sub-agents need someone, and its classes.
struct Attention {
    class: &'static str,
    text: String,
}

/// Motion's own fade, which an opacity and a scale play when no transition
/// names them.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// motion's default `easeOut`, which the quick exit takes.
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

const ITEM_TRANSITION: &str =
    "transition-[background-color,box-shadow] duration-300 ease-(--ease-out-strong)";

const SUB_AGENT_ROW: &str = "bg-foreground/[0.025] dark:bg-foreground/[0.04] focus-visible:ring-ring/25 flex items-start gap-2.5 rounded-lg px-2.5 py-2 outline-none focus-visible:ring-[3px]";

const TOTAL: &str =
    "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-0.5 rounded-lg px-3 py-2.5";

const EMPTY_NOTE: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col items-center gap-3 rounded-xl px-4 py-8 text-center";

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
            class: "text-xs text-warning-foreground",
            text,
        };
        return Some(attention);
    }
    if failed_count > 0 {
        let failed_word = count_of(failed_count, "sub-agent", None);
        let text = format!("{failed_word} failed");
        let attention = Attention {
            class: "text-xs text-destructive-ink",
            text,
        };
        return Some(attention);
    }
    None
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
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

/// What decides where each item sits: the layout and which agents show.
/// An item travels only when it changes.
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

/// The entry of `agent_id` as it is now, or as it last was once it left.
fn entry_with_id(entries: &[FleetEntry], agent_id: &str, fallback: &FleetEntry) -> FleetEntry {
    let found = entries.iter().find(|entry| entry.agent.id == agent_id);
    found.unwrap_or(fallback).clone()
}

/// The sub-agent `agent_id` as it is now.
fn agent_with_id(agents: &[RunAgent], agent_id: &str, fallback: &RunAgent) -> RunAgent {
    let found = agents.iter().find(|agent| agent.id == agent_id);
    found.unwrap_or(fallback).clone()
}

/// The clocks hold still while a gate above is closed. With no gate, they
/// tick.
fn is_gate_open(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open.get()
}

fn hidden_of(is_empty: bool) -> &'static str {
    if is_empty {
        return "hidden";
    }
    ""
}

fn empty_filters_of(is_empty: bool, filter: FleetFilter) -> Vec<FleetFilter> {
    if is_empty {
        return vec![filter];
    }
    Vec::new()
}

/// Agents at work across the team: totals, a filter, rows or cards, and
/// the sub-agents of each main agent in a fold.
#[component]
pub fn Agent06() -> impl IntoView {
    let timeouts = use_timeouts();
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let agents = Signal::derive(move || state.with(|current| current.run.agents.clone()));
    let approvals = Signal::derive(move || state.with(|current| current.run.approvals.clone()));
    let view = Signal::derive(move || state.with(|current| current.view));
    let open_ids = Signal::derive(move || state.with(|current| current.open_ids.clone()));
    let message = use_agent_announcement(agents, announcement_of);
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_person_left = !is_autoplaying.get();
        has_finished && is_person_left
    });
    let spoken = Signal::derive(move || {
        let said = message.get();
        spoken_unless(is_autoplaying.get(), &said).to_string()
    });
    let approve = Callback::new(move |approval_id: String| {
        act.run(FleetAction::Approve(approval_id));
        timeouts.schedule(move || act.run(FleetAction::Shared), u64::from(SHARE_MS));
    });
    let retry = Callback::new(move |agent_id: String| {
        act.run(FleetAction::Retry(agent_id.clone()));
        timeouts.schedule(move || act.run(FleetAction::Retried(agent_id)), RETRY_MS);
    });
    let change_view = Callback::new(move |next: FleetView| act.run(FleetAction::View(next)));
    let change_open = Callback::new(move |(agent_id, is_open): (String, bool)| {
        act.run(FleetAction::Open(agent_id, is_open));
    });
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });
    let pressed_approve_id =
        Signal::derive(move || pressed_id_of(pressed.get(), "approve", CLAUSE_FINDER_ID));
    let pressed_retry_id =
        Signal::derive(move || pressed_id_of(pressed.get(), "retry", TEST_RUNNER_ID));
    let pressed_toggle_id = Signal::derive(move || pressed_toggle_of(pressed.get()));
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[48.5rem] w-full max-w-[44rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <AgentFleet
                    agents=agents
                    approvals=approvals
                    earlier_spend=EARLIER_SPEND
                    on_approve=approve
                    on_retry=retry
                    view=view
                    on_view_change=change_view
                    open_ids=open_ids
                    on_open_change=change_open
                    pressed_approve_id=pressed_approve_id
                    pressed_retry_id=pressed_retry_id
                    pressed_toggle_id=pressed_toggle_id
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

/// A figure over the whole fleet.
#[component]
fn FleetTotal(
    label: &'static str,
    #[prop(optional)] note: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let note_line =
        note.map(|text| view! { <dd class="text-muted-foreground text-[11px]">{text}</dd> });
    view! {
        <div class=TOTAL>
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class="text-lg leading-7 font-medium tabular-nums">{children()}</dd>
            {note_line}
        </div>
    }
}

/// The fleet: its totals, the filter and the layout, and the main agents.
/// The demonstration holds the layout and the open folds, so they come
/// from outside.
#[component]
fn AgentFleet(
    agents: Signal<Vec<RunAgent>>,
    approvals: Signal<Vec<ApprovalRequest>>,
    /// What was spent today before these agents, added to theirs in the
    /// total.
    earlier_spend: f64,
    on_approve: Callback<String>,
    on_retry: Callback<String>,
    view: Signal<FleetView>,
    on_view_change: Callback<FleetView>,
    /// The main agents whose sub-agents show.
    open_ids: Signal<Vec<String>>,
    on_open_change: Callback<(String, bool)>,
    pressed_approve_id: Signal<Option<String>>,
    pressed_retry_id: Signal<Option<String>>,
    pressed_toggle_id: Signal<Option<String>>,
) -> impl IntoView {
    let filter = RwSignal::new(FleetFilter::All);
    let should_reduce_motion = use_prefers_reduced_motion();
    let item_motion = Signal::derive(move || item_presence_of(should_reduce_motion.get()));
    let rise = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let entries = Memo::new(move |_| agents.with(|all| entries_of(all)));
    let visible_entries = Memo::new(move |_| {
        let chosen = filter.get();
        let current = approvals.get();
        entries.with(|all| visible_of(all, chosen, &current))
    });
    let pulsing_ids = Signal::derive(move || entries.with(|all| main_pulsing_ids_of(all)));
    // The page draws `drawn` and `drawn_view`: the items are measured
    // before they change, then slide to their new places.
    let drawn = RwSignal::new(visible_entries.get_untracked());
    let drawn_view = RwSignal::new(view.get_untracked());
    let slide = use_layout_slide();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let next = visible_entries.get();
        let next_view = view.get();
        let next_key = layout_key_of(next_view, &next);
        let shown_view = drawn_view.get_untracked();
        let shown_key = drawn.with_untracked(|shown| layout_key_of(shown_view, shown));
        if next_key != shown_key {
            let reduce = should_reduce_motion.get_untracked();
            let spring = spring_of(reduce);
            slide.slide_on_change(spring, reduce);
        }
        drawn.set(next);
        drawn_view.set(next_view);
    });
    let layout_key = Signal::derive(move || {
        let shown_view = drawn_view.get();
        drawn.with(|shown| layout_key_of(shown_view, shown))
    });
    let is_empty = Signal::derive(move || drawn.with(Vec::is_empty));
    let running_count = Signal::derive(move || {
        let counted = agents.with(|all| count_with_status(all, AgentState::Running));
        counted as f64
    });
    let waiting_count = Signal::derive(move || {
        let counted = approvals.with(|all| pending_count_of(all));
        counted as f64
    });
    let failed_count = Signal::derive(move || {
        let counted = agents.with(|all| count_with_status(all, AgentState::Failed));
        counted as f64
    });
    let spend_today = Signal::derive(move || {
        let agent_spend = agents.with(|all| total_cost_of(all));
        earlier_spend + agent_spend
    });
    let filter_values = Signal::derive(move || vec![filter.get().value().to_string()]);
    let change_filter = Callback::new(move |values: Vec<String>| {
        let Some(next) = values.first() else {
            return;
        };
        let Some(found) = FleetFilter::from_value(next) else {
            return;
        };
        filter.set(found);
    });
    let view_value = Signal::derive(move || view.get().value().to_string());
    let change_view = Callback::new(move |value: String| {
        let Some(next) = FleetView::from_value(&value) else {
            return;
        };
        on_view_change.run(next);
    });
    let toggle = Callback::new(move |agent_id: String| {
        let is_open = !open_ids.with_untracked(|ids| ids.contains(&agent_id));
        on_open_change.run((agent_id, is_open));
    });
    let show_all = Callback::new(move |_: ev::MouseEvent| filter.set(FleetFilter::All));
    let filter_items = move || {
        FILTERS
            .into_iter()
            .map(|candidate| {
                let count = Signal::derive(move || {
                    let current = approvals.get();
                    let counted = entries.with(|all| count_for(all, candidate, &current));
                    counted as f64
                });
                view! {
                    <ToggleGroupItem value=candidate.value() class="rounded-full px-3 text-xs">
                        {candidate.label()}
                        <span class="text-muted-foreground tabular-nums">
                            <MotionNumber value=count />
                        </span>
                    </ToggleGroupItem>
                }
            })
            .collect_view()
    };
    let frame_class = Signal::derive(move || {
        let surface = drawn_view.get().list_surface();
        let hidden = hidden_of(is_empty.get());
        cn(&[ITEM_TRANSITION, surface, hidden])
    });
    let list_class = move || cn(&["relative", drawn_view.get().list_layout()]);
    let rows = use_presence_list(
        drawn,
        |entry: &FleetEntry| entry.agent.id.clone(),
        PresenceMode::PopLayout,
    );
    let empty_filters = Signal::derive(move || empty_filters_of(is_empty.get(), filter.get()));
    let empty_rows = use_presence_list(
        empty_filters,
        |shown: &FleetFilter| *shown,
        PresenceMode::Sync,
    );
    view! {
        <section aria-label="Agent fleet" class="@container flex flex-col gap-3">
            <dl class="grid grid-cols-2 gap-2 @md:grid-cols-4">
                <FleetTotal label="Running">
                    <MotionNumber value=running_count />
                </FleetTotal>
                <FleetTotal label="Waiting on you">
                    <MotionNumber value=waiting_count />
                </FleetTotal>
                <FleetTotal label="Failed">
                    <MotionNumber value=failed_count />
                </FleetTotal>
                <FleetTotal label="Spend today" note="Illustrative">
                    <CostFigure usd=spend_today />
                </FleetTotal>
            </dl>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <ToggleGroup
                    attr:aria-label="Show agents"
                    value=filter_values
                    on_value_change=change_filter
                    travel=true
                    size=ToggleSize::Sm
                    class="gap-1"
                >
                    {filter_items}
                </ToggleGroup>
                <Segments
                    value=view_value
                    segments=views()
                    on_value_change=change_view
                    label="Layout"
                    class="w-32"
                />
            </div>
            <KeyedHeight change_key=layout_key class=frame_class>
                <ul aria-label="Main agents" class=list_class node_ref=slide.node()>
                    <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                        <FleetItem
                            fallback=row.item
                            entries=drawn
                            presence=row.presence
                            motion=item_motion
                            view=drawn_view
                            approvals=approvals
                            open_ids=open_ids
                            pulsing_ids=pulsing_ids
                            pressed_toggle_id=pressed_toggle_id
                            pressed_approve_id=pressed_approve_id
                            pressed_retry_id=pressed_retry_id
                            on_toggle=toggle
                            on_approve=on_approve
                            on_retry=on_retry
                        />
                    </For>
                </ul>
            </KeyedHeight>
            <For each=move || empty_rows.rows() key=|row| row.key let:row>
                <EmptyNote filter=row.item presence=row.presence motion=rise on_show_all=show_all />
            </For>
        </section>
    }
}

/// What shows when no main agent matches the filter.
#[component]
fn EmptyNote(
    filter: FleetFilter,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_show_all: Callback<ev::MouseEvent>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div class=EMPTY_NOTE style=move || presence.style() node_ref=presence.node()>
            <p class="text-muted-foreground text-[13px]">{filter.empty_line()}</p>
            <Button r#type="button" variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=on_show_all>
                "Show all agents"
            </Button>
        </div>
    }
}

/// A main agent: its picture, task, state, spend and clock, and the fold
/// of its sub-agents. It follows its entry while the entry shows, and keeps
/// its last look once it leaves. When the layout or the agents shown
/// change, the whole item slides to its new place.
#[component]
fn FleetItem(
    fallback: FleetEntry,
    entries: RwSignal<Vec<FleetEntry>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    view: RwSignal<FleetView>,
    approvals: Signal<Vec<ApprovalRequest>>,
    open_ids: Signal<Vec<String>>,
    pulsing_ids: Signal<Vec<String>>,
    pressed_toggle_id: Signal<Option<String>>,
    pressed_approve_id: Signal<Option<String>>,
    pressed_retry_id: Signal<Option<String>>,
    on_toggle: Callback<String>,
    on_approve: Callback<String>,
    on_retry: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let panel_id = use_id();
    let gate = use_context::<ClockGateContext>();
    let agent_id = fallback.agent.id.clone();
    let name = fallback.agent.name.clone();
    let model = fallback.agent.model.clone();
    let series = fallback.agent.series;
    let has_sub_agents = !fallback.sub_agents.is_empty();
    let lookup_id = agent_id.clone();
    let entry = Memo::new(move |_| entries.with(|all| entry_with_id(all, &lookup_id, &fallback)));
    let agent = Signal::derive(move || entry.with(|current| current.agent.clone()));
    let sub_agents = Signal::derive(move || entry.with(|current| current.sub_agents.clone()));
    let status = Signal::derive(move || entry.with(|current| current.agent.status));
    let spend = Signal::derive(move || entry.with(|current| current.spend));
    let task = move || entry.with(|current| current.agent.task.clone());
    let open_id = agent_id.clone();
    let is_open = Signal::derive(move || open_ids.with(|ids| ids.contains(&open_id)));
    let still_id = agent_id.clone();
    let is_still = Signal::derive(move || pulsing_ids.with(|ids| !ids.contains(&still_id)));
    let pressed_id = agent_id.clone();
    let is_toggle_pressed = Signal::derive(move || {
        pressed_toggle_id.with(|pressed| pressed.as_deref() == Some(pressed_id.as_str()))
    });
    // A closed fold keeps its rows in the page, so their clocks hold still
    // until it opens.
    let are_sub_clocks_live = Signal::derive(move || {
        let is_shown = is_open.get();
        let is_watched = is_gate_open(gate);
        is_shown && is_watched
    });
    let attention = move || {
        let current = approvals.get();
        let found = entry.with(|shown| attention_of(shown, &current));
        found.map(|attention| view! { <span class=attention.class>{attention.text}</span> })
    };
    let item_class = move || cn(&[ITEM_TRANSITION, view.get().item_class()]);
    let grid_style = move || view.get().grid_style();
    let figures_class = move || {
        cn(&[
            "text-[13px] [grid-area:figures]",
            view.get().figures_class(),
        ])
    };
    let sub_list_class = Signal::derive(move || view.get().sub_list_class().to_string());
    let toggle_id = agent_id.clone();
    let toggle = Callback::new(move |_: ev::MouseEvent| on_toggle.run(toggle_id.clone()));
    let toggle_label = move || entry.with(|current| toggle_label_of(current, is_open.get()));
    let expanded = move || is_open.get().to_string();
    let toggle_class = Signal::derive(move || {
        cn(&[
            "text-muted-foreground",
            pressed_quiet_of(is_toggle_pressed.get()),
        ])
    });
    let chevron_class = Signal::derive(move || {
        cn(&[
            "transition-transform duration-200 ease-(--ease-out-strong)",
            chevron_turn_of(is_open.get()),
        ])
    });
    let controls_id = panel_id.clone();
    let toggle_button = has_sub_agents.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-expanded=expanded
                attr:aria-controls=controls_id
                attr:aria-label=toggle_label
                on_click=toggle
                class=toggle_class
            >
                <ChevronDownIcon class=chevron_class />
            </Button>
        }
    });
    let owner_name = name.clone();
    let tile_name = name.clone();
    let sub_list = has_sub_agents.then(|| {
        view! {
            <div>
                <Fold open=is_open id=panel_id class=sub_list_class>
                    <ClockGate is_active=are_sub_clocks_live>
                        <SubAgentList
                            owner_name=owner_name
                            sub_agents=sub_agents
                            approvals=approvals
                            pressed_approve_id=pressed_approve_id
                            pressed_retry_id=pressed_retry_id
                            on_approve=on_approve
                            on_retry=on_retry
                        />
                    </ClockGate>
                </Fold>
            </div>
        }
    });
    view! {
        <li class=item_class style=move || presence.style() node_ref=presence.node()>
            <div class="grid items-start gap-x-3 gap-y-1" style=grid_style>
                <span class="[grid-area:tile]">
                    <AgentTile name=tile_name series=series />
                </span>
                <p class="flex min-w-0 items-baseline gap-2 [grid-area:title]">
                    <span class="truncate text-[13px] leading-6 font-medium">{name}</span>
                    <span class="text-muted-foreground truncate text-xs">{model}</span>
                </p>
                <div class="flex min-w-0 flex-col gap-0.5 [grid-area:meta]">
                    <p class="text-foreground/85 line-clamp-2 text-xs leading-5">{task}</p>
                    <p class="flex flex-wrap items-center gap-x-3 gap-y-0.5">
                        <AgentStatus status=status is_still=is_still />
                        {attention}
                    </p>
                </div>
                <div class=figures_class>
                    <span class="leading-6 font-medium">
                        <CostFigure usd=spend />
                    </span>
                    <span class="text-muted-foreground text-xs leading-5">
                        <AgentClock agent=agent />
                    </span>
                </div>
                <div class="[grid-area:toggle]">{toggle_button}</div>
            </div>
            {sub_list}
        </li>
    }
    .into_any()
}

/// The sub-agents of a main agent. Approve or Retry hands the focus to the
/// row once the pressed button leaves.
#[component]
fn SubAgentList(
    owner_name: String,
    sub_agents: Signal<Vec<RunAgent>>,
    approvals: Signal<Vec<ApprovalRequest>>,
    pressed_approve_id: Signal<Option<String>>,
    pressed_retry_id: Signal<Option<String>>,
    on_approve: Callback<String>,
    on_retry: Callback<String>,
) -> impl IntoView {
    let list_ref = NodeRef::<Ul>::new();
    let focus_row = Callback::new(move |agent_id: String| {
        let root = list_ref.get_untracked();
        let selector = format!("[data-sub-agent=\"{agent_id}\"]");
        focus_later(root.map(Into::into), selector);
    });
    let label = format!("Sub-agents of {owner_name}");
    view! {
        <ul node_ref=list_ref aria-label=label class="flex flex-col gap-1 pt-2">
            <For each=move || sub_agents.get() key=|sub_agent| sub_agent.id.clone() let:sub_agent>
                <SubAgentRow
                    fallback=sub_agent
                    sub_agents=sub_agents
                    approvals=approvals
                    pressed_approve_id=pressed_approve_id
                    pressed_retry_id=pressed_retry_id
                    on_approve=on_approve
                    on_retry=on_retry
                    on_decided=focus_row
                />
            </For>
        </ul>
    }
    .into_any()
}

/// A sub-agent: its picture, state, task, actions, cost and clock.
#[component]
fn SubAgentRow(
    fallback: RunAgent,
    sub_agents: Signal<Vec<RunAgent>>,
    approvals: Signal<Vec<ApprovalRequest>>,
    pressed_approve_id: Signal<Option<String>>,
    pressed_retry_id: Signal<Option<String>>,
    on_approve: Callback<String>,
    on_retry: Callback<String>,
    on_decided: Callback<String>,
) -> impl IntoView {
    let agent_id = fallback.id.clone();
    let name = fallback.name.clone();
    let tile_name = fallback.name.clone();
    let series = fallback.series;
    let lookup_id = agent_id.clone();
    let agent =
        Memo::new(move |_| sub_agents.with(|all| agent_with_id(all, &lookup_id, &fallback)));
    let agent: Signal<RunAgent> = agent.into();
    let status = Signal::derive(move || agent.with(|current| current.status));
    let cost = Signal::derive(move || agent.with(cost_of));
    let task = move || agent.with(|current| current.task.clone());
    let approve_id = agent_id.clone();
    let is_approve_pressed = Signal::derive(move || {
        pressed_approve_id.with(|pressed| pressed.as_deref() == Some(approve_id.as_str()))
    });
    let retry_id = agent_id.clone();
    let is_retry_pressed = Signal::derive(move || {
        pressed_retry_id.with(|pressed| pressed.as_deref() == Some(retry_id.as_str()))
    });
    view! {
        <li tabindex="-1" data-sub-agent=agent_id class=SUB_AGENT_ROW>
            <AgentTile name=tile_name series=series size=AgentTileSize::Sm class="mt-px" />
            <div class="min-w-0 flex-1">
                <p class="flex flex-wrap items-center gap-x-2">
                    <span class="text-[13px] leading-5 font-medium">{name}</span>
                    <AgentStatus status=status size=AgentStatusSize::Sm is_still=true />
                </p>
                <p class="text-muted-foreground truncate text-xs leading-5">{task}</p>
                <AgentActions
                    agent=agent
                    approvals=approvals
                    on_approve=Some(on_approve)
                    on_retry=Some(on_retry)
                    on_decided=on_decided
                    is_approve_pressed=is_approve_pressed
                    is_retry_pressed=is_retry_pressed
                />
            </div>
            <div class="shrink-0 text-end text-xs leading-5">
                <p>
                    <CostFigure usd=cost />
                </p>
                <p class="text-muted-foreground">
                    <AgentClock agent=agent />
                </p>
            </div>
        </li>
    }
    .into_any()
}

const MINUTE_MS: f64 = 60_000.0;

const EARLIER_SPEND: f64 = 9.42;

const RETRY_MS: u64 = 1800;

const SHARE_MS: u32 = 1400;

const LOOP_AFTER_MS: f64 = 3000.0;

const TEST_RUNNER_ID: &str = "test-runner";

const CLAUSE_FINDER_ID: &str = "clause-finder";

const SHARE_APPROVAL_ID: &str = "share-summary";

/// The demonstration presses the fold of a main agent under this name and
/// the agent's id.
const TOGGLE_PREFIX: &str = "toggle:";

const CODER_TOGGLE: &str = "toggle:coder";

const REVIEWER_TOGGLE: &str = "toggle:reviewer";

/// When the page loaded: the agents started minutes before.
fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn since(minutes: f64) -> f64 {
    let ago = minutes * MINUTE_MS;
    loaded_at() - ago
}

/// A main agent at work.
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

/// A sub-agent at work.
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

/// What the fleet shows, as the script and the person move it.
#[derive(Clone, Debug, PartialEq)]
struct FleetState {
    run: RunSnapshot,
    view: FleetView,
    open_ids: Vec<String>,
    /// The agents a person or the demonstration sent for a second try.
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

/// The script and the hand of a person may both land the same share: only
/// the first one counts.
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

/// A second try starts its clock again: the times of the first try go.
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

/// The same for a retry: the script lands it, and so does the timer a
/// person's click starts.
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

/// Times are stamped when an action lands, as a backend would stream it.
fn reducer(state: &FleetState, action: &FleetAction) -> FleetState {
    apply_at(state, action, now_ms())
}

/// The fleet started minutes ago, so its resting state is stamped on the
/// same clock as its agents.
fn apply_after_loading(state: &FleetState, action: &FleetAction, since_start: f64) -> FleetState {
    let at = loaded_at() + since_start;
    apply_at(state, action, at)
}

fn landing(after: f64, events: Vec<RunEvent>) -> FleetStep {
    let action = FleetAction::Events(batch_of(events));
    SessionStep::new(after, action)
}

/// What the demonstration does on its own: a person who takes over finds
/// the same controls, and the fleet goes on.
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

/// The main agent whose fold the demonstration holds down.
fn pressed_toggle_of(pressed: Option<&str>) -> Option<String> {
    let toggled = pressed?.strip_prefix(TOGGLE_PREFIX)?;
    Some(toggled.to_string())
}

fn announcement_of(agent: &RunAgent) -> String {
    let word = status_word_of(agent.status);
    let task = agent.task.clone().unwrap_or_default();
    format!("{}: {word}. {task}", agent.name)
}
