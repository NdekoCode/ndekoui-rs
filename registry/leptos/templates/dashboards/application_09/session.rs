use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::run_session::resting_of;

use super::data::{
    AGENT_COUNT, AGENT_ORDER, AgentId, BASE_FIGURES, BASE_SPEND, INITIAL_PENDING, INITIAL_RUNS,
    PageId, RequestId, RunId, RunSeed, agent_of, request_of, run_of,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Running,
    Done,
}

/// What a line of the activity feed keeps its place by: a run keeps it
/// while it goes from running to done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntryKey {
    Run(RunId),
    Decision(RequestId),
}

/// A line of the activity feed: a run of an agent, or a person's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityEntry {
    Run(RunId, RunStatus),
    Decision(RequestId, Decision),
}

impl ActivityEntry {
    pub fn key(&self) -> EntryKey {
        match *self {
            Self::Run(id, _) => EntryKey::Run(id),
            Self::Decision(request_id, _) => EntryKey::Decision(request_id),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotificationEntry {
    pub id: String,
    pub agent_id: AgentId,
    pub text: String,
    pub age: &'static str,
    pub is_unread: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DashboardState {
    pub pending: Vec<RequestId>,
    pub activity: Vec<ActivityEntry>,
    pub notifications: Vec<NotificationEntry>,
    pub runs_today: u32,
    pub hours_saved: f64,
    /// What each agent spent this month, in `AGENT_ORDER`.
    pub spend: [f64; AGENT_COUNT],
    pub page_id: PageId,
    pub is_nav_open: bool,
    pub spoken: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DashboardAction {
    Finished(RunId),
    Ran(RunId),
    Requested(RequestId),
    Decided(RequestId, Decision),
    Read,
    Page(PageId),
    Nav(bool),
}

type Step = SessionStep<DashboardState, DashboardAction>;

pub const LOOP_AFTER_MS: f64 = 3600.0;

fn initial_entry_of(id: &RunId) -> ActivityEntry {
    if *id == RunId::Digest {
        return ActivityEntry::Run(*id, RunStatus::Running);
    }
    ActivityEntry::Run(*id, RunStatus::Done)
}

fn earlier_note(id: &str, agent_id: AgentId, text: &str, age: &'static str) -> NotificationEntry {
    NotificationEntry {
        id: id.to_string(),
        agent_id,
        text: text.to_string(),
        age,
        is_unread: false,
    }
}

fn initial_notifications() -> Vec<NotificationEntry> {
    vec![
        earlier_note(
            "note-bank",
            AgentId::Reconciler,
            run_of(RunId::Bank).done_text,
            "26 min ago",
        ),
        earlier_note(
            "note-vendors",
            AgentId::Researcher,
            run_of(RunId::Vendors).done_text,
            "1 h ago",
        ),
        earlier_note(
            "note-forecast",
            AgentId::Reviewer,
            run_of(RunId::Forecast).done_text,
            "2 h ago",
        ),
    ]
}

fn initial() -> DashboardState {
    let runs = INITIAL_RUNS.iter().map(initial_entry_of);
    let activity = runs.collect();
    DashboardState {
        pending: INITIAL_PENDING.to_vec(),
        activity,
        notifications: initial_notifications(),
        runs_today: BASE_FIGURES.runs_today,
        hours_saved: BASE_FIGURES.hours_saved,
        spend: BASE_SPEND,
        page_id: PageId::Overview,
        is_nav_open: false,
        spoken: String::new(),
    }
}

fn rounded_to(value: f64, places: i32) -> f64 {
    let factor = 10_f64.powi(places);
    let scaled = value * factor;
    scaled.round() / factor
}

pub fn total_spend_of(spend: &[f64; AGENT_COUNT]) -> f64 {
    let mut total = 0.0;
    for agent_id in AGENT_ORDER {
        total += spend[agent_id.index()];
    }
    rounded_to(total, 2)
}

pub fn lowercased_first(text: &str) -> String {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let lowered = first.to_lowercase();
    let rest = chars.as_str();
    format!("{lowered}{rest}")
}

pub fn decision_text_of(request_id: RequestId, decision: Decision) -> String {
    let request = request_of(request_id);
    let agent = agent_of(request.agent_id);
    let task = lowercased_first(request.title);
    if decision == Decision::Approved {
        return format!("You allowed {} to {task}", agent.name);
    }
    format!("You denied {} the request to {task}", agent.name)
}

fn completed(state: DashboardState, seed: &RunSeed) -> DashboardState {
    let slot = seed.agent_id.index();
    let agent_spend = state.spend[slot] + seed.cost_usd;
    let mut spend = state.spend;
    spend[slot] = rounded_to(agent_spend, 2);
    let hours_saved = rounded_to(state.hours_saved + seed.hours_saved, 1);
    let runs_today = state.runs_today + 1;
    DashboardState {
        runs_today,
        hours_saved,
        spend,
        ..state
    }
}

fn is_run_entry_of(entry: &ActivityEntry, id: RunId) -> bool {
    let ActivityEntry::Run(entry_id, _) = *entry else {
        return false;
    };
    entry_id == id
}

fn is_running_entry_of(entry: &ActivityEntry, id: RunId) -> bool {
    let ActivityEntry::Run(entry_id, status) = *entry else {
        return false;
    };
    let is_same_run = entry_id == id;
    let is_running = status == RunStatus::Running;
    is_same_run && is_running
}

fn is_approval_of(entry: &ActivityEntry, request_id: RequestId) -> bool {
    let ActivityEntry::Decision(entry_request_id, decision) = *entry else {
        return false;
    };
    let is_same_request = entry_request_id == request_id;
    let is_approved_entry = decision == Decision::Approved;
    is_same_request && is_approved_entry
}

fn has_run_entry(state: &DashboardState, id: RunId) -> bool {
    let mut entries = state.activity.iter();
    entries.any(|entry| is_run_entry_of(entry, id))
}

fn is_approved(state: &DashboardState, request_id: RequestId) -> bool {
    let mut entries = state.activity.iter();
    entries.any(|entry| is_approval_of(entry, request_id))
}

fn with_entry_done(entry: &ActivityEntry, id: RunId) -> ActivityEntry {
    let is_this_run = is_run_entry_of(entry, id);
    if !is_this_run {
        return *entry;
    }
    ActivityEntry::Run(id, RunStatus::Done)
}

fn notification_of_run(seed: &RunSeed) -> NotificationEntry {
    NotificationEntry {
        id: format!("note-{}", seed.id.value()),
        agent_id: seed.agent_id,
        text: seed.done_text.to_string(),
        age: "Just now",
        is_unread: true,
    }
}

fn notification_of_request(request_id: RequestId) -> NotificationEntry {
    let request = request_of(request_id);
    let agent = agent_of(request.agent_id);
    let task = lowercased_first(request.title);
    NotificationEntry {
        id: format!("note-ask-{}", request_id.value()),
        agent_id: request.agent_id,
        text: format!("{} asks to {task}", agent.name),
        age: "Just now",
        is_unread: true,
    }
}

fn with_notification(state: &DashboardState, note: NotificationEntry) -> Vec<NotificationEntry> {
    let mut notifications = vec![note];
    let earlier = state.notifications.iter().cloned();
    notifications.extend(earlier);
    notifications
}

fn finished(state: &DashboardState, id: RunId) -> DashboardState {
    let mut entries = state.activity.iter();
    let is_running = entries.any(|entry| is_running_entry_of(entry, id));
    if !is_running {
        return state.clone();
    }
    let seed = run_of(id);
    let marked = state
        .activity
        .iter()
        .map(|entry| with_entry_done(entry, id));
    let activity = marked.collect();
    let note = notification_of_run(seed);
    let notifications = with_notification(state, note);
    let changed = DashboardState {
        activity,
        notifications,
        ..state.clone()
    };
    let next = completed(changed, seed);
    DashboardState {
        spoken: seed.done_text.to_string(),
        ..next
    }
}

fn ran(state: &DashboardState, id: RunId) -> DashboardState {
    let seed = run_of(id);
    let is_known = has_run_entry(state, id);
    let after_approval = seed.after_approval;
    let is_blocked = after_approval.is_some_and(|request_id| !is_approved(state, request_id));
    let is_skipped = is_known || is_blocked;
    if is_skipped {
        return state.clone();
    }
    let entry = ActivityEntry::Run(id, RunStatus::Done);
    let mut activity = vec![entry];
    let earlier = state.activity.iter().copied();
    activity.extend(earlier);
    let note = notification_of_run(seed);
    let notifications = with_notification(state, note);
    let changed = DashboardState {
        activity,
        notifications,
        ..state.clone()
    };
    let next = completed(changed, seed);
    DashboardState {
        spoken: seed.done_text.to_string(),
        ..next
    }
}

fn requested(state: &DashboardState, id: RequestId) -> DashboardState {
    let is_waiting = state.pending.contains(&id);
    if is_waiting {
        return state.clone();
    }
    let notification = notification_of_request(id);
    let spoken = notification.text.clone();
    let notifications = with_notification(state, notification);
    let mut pending = state.pending.clone();
    pending.push(id);
    DashboardState {
        pending,
        notifications,
        spoken,
        ..state.clone()
    }
}

fn decided(state: &DashboardState, id: RequestId, decision: Decision) -> DashboardState {
    let is_waiting = state.pending.contains(&id);
    if !is_waiting {
        return state.clone();
    }
    let mut pending = state.pending.clone();
    pending.retain(|request_id| *request_id != id);
    let entry = ActivityEntry::Decision(id, decision);
    let mut activity = vec![entry];
    let earlier = state.activity.iter().copied();
    activity.extend(earlier);
    DashboardState {
        pending,
        activity,
        spoken: decision_text_of(id, decision),
        ..state.clone()
    }
}

fn read(state: &DashboardState) -> DashboardState {
    let mut notifications = state.notifications.clone();
    for note in notifications.iter_mut() {
        note.is_unread = false;
    }
    DashboardState {
        notifications,
        ..state.clone()
    }
}

pub fn reducer(state: &DashboardState, action: &DashboardAction) -> DashboardState {
    match *action {
        DashboardAction::Finished(id) => finished(state, id),
        DashboardAction::Ran(id) => ran(state, id),
        DashboardAction::Requested(id) => requested(state, id),
        DashboardAction::Decided(id, decision) => decided(state, id, decision),
        DashboardAction::Read => read(state),
        DashboardAction::Page(page_id) => DashboardState {
            page_id,
            ..state.clone()
        },
        DashboardAction::Nav(is_open) => DashboardState {
            is_nav_open: is_open,
            ..state.clone()
        },
    }
}

fn is_answered(request_id: RequestId) -> impl Fn(&DashboardState) -> bool + Send + Sync + 'static {
    move |state: &DashboardState| !state.pending.contains(&request_id)
}

fn person_decides(
    after: f64,
    request_id: RequestId,
    decision: Decision,
    press: &'static str,
) -> Step {
    let action = DashboardAction::Decided(request_id, decision);
    let step = SessionStep::new(after, action).by(StepBy::Person);
    let pressed = step.press(press);
    pressed.answered_when(is_answered(request_id))
}

/// The Writer finishes its digest and asks to send it. A person allows the
/// journal entries, so the Reconciler posts them, then turns the refund
/// down. The agents' steps play for everyone, the two answers are the
/// person's.
fn script() -> Vec<Step> {
    vec![
        SessionStep::new(2600.0, DashboardAction::Finished(RunId::Digest)),
        SessionStep::new(1100.0, DashboardAction::Requested(RequestId::Digest)),
        person_decides(
            2400.0,
            RequestId::Entries,
            Decision::Approved,
            "allow-entries",
        ),
        SessionStep::new(1500.0, DashboardAction::Ran(RunId::Posting)),
        person_decides(2800.0, RequestId::Refund, Decision::Denied, "deny-refund"),
    ]
}

fn apply_at(state: &DashboardState, action: &DashboardAction, _now: f64) -> DashboardState {
    reducer(state, action)
}

/// Under reduced motion the round is over: the entries are posted, the
/// refund is turned down and the digest waits.
fn resting() -> DashboardState {
    let steps = script();
    let ended = resting_of(initial(), &steps, apply_at);
    DashboardState {
        is_nav_open: false,
        spoken: String::new(),
        ..ended
    }
}

/// The overview's session.
pub fn session() -> SessionConfig<DashboardState, DashboardAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
