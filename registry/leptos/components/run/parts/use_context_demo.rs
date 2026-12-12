//! A context that fills turn by turn, played as a session: turns arrive, a
//! person removes files and compacts.

use leptos::html::Div;
use leptos::prelude::*;

use crate::components::hooks::use_session::{
    Session, SessionConfig, SessionStep, StepBy, use_session,
};
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

use super::context::{
    Compaction, ContextBudget, ContextItem, ContextSlot, TURN_COUNT, all_turns, budget_of,
    compaction_of,
};

/// Where a compaction stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactStatus {
    Idle,
    Compacting,
}

const COMPACT_MS: f64 = 900.0;

/// An offer that waits on a person is taken by the demonstration after
/// this long.
const COMPACT_AFTER_MS: f64 = 2500.0;

/// The demos open on a conversation already under way and fill it one turn
/// at a time.
const OPENING_TURNS: usize = 5;

const TURN_EVERY_MS: f64 = 900.0;

const FILLING_LOOP_AFTER_MS: f64 = 3400.0;

/// A context that fills turn by turn.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextState {
    /// How many turns of the conversation the context holds.
    pub turn_count: usize,
    pub removed_file_ids: Vec<String>,
    pub compaction: Option<Compaction>,
    pub compact_status: CompactStatus,
    /// The part a demonstration points at, in the views that light one
    /// part.
    pub spotlight: Option<ContextSlot>,
    /// Whether the breakdown is open, in the views that fold it.
    pub is_breakdown_open: bool,
}

/// What moves a context on.
#[derive(Clone, Debug, PartialEq)]
pub enum ContextAction {
    Turn,
    RemoveFile(String),
    Compact,
    Compacted,
    Spotlight(Option<ContextSlot>),
    Breakdown(bool),
}

pub type ContextStep = SessionStep<ContextState, ContextAction>;

pub type ContextSessionConfig = SessionConfig<ContextState, ContextAction>;

pub fn context_state_at(turn_count: usize) -> ContextState {
    ContextState {
        turn_count,
        removed_file_ids: Vec::new(),
        compaction: None,
        compact_status: CompactStatus::Idle,
        spotlight: None,
        is_breakdown_open: false,
    }
}

fn turns_in(state: &ContextState) -> Vec<ContextItem> {
    let turns = all_turns().into_iter().take(state.turn_count);
    turns.collect()
}

fn folded_turns_of(compaction: Option<Compaction>) -> usize {
    compaction.map_or(0, |compaction| compaction.folded_turns)
}

/// Compact is offered again only once new turns can be folded into the
/// summary.
fn can_compact_in(state: &ContextState) -> bool {
    let turns = turns_in(state);
    let next = compaction_of(&turns);
    let folded_now = folded_turns_of(state.compaction);
    let foldable_next = folded_turns_of(next);
    let has_new_turns_to_fold = foldable_next > folded_now;
    let is_idle = state.compact_status == CompactStatus::Idle;
    has_new_turns_to_fold && is_idle
}

fn with_turn(state: &ContextState) -> ContextState {
    let has_more = state.turn_count < TURN_COUNT;
    if !has_more {
        return state.clone();
    }
    ContextState {
        turn_count: state.turn_count + 1,
        ..state.clone()
    }
}

fn with_file_removed(state: &ContextState, file_id: &str) -> ContextState {
    let mut removed_file_ids = state.removed_file_ids.clone();
    removed_file_ids.push(file_id.to_string());
    ContextState {
        removed_file_ids,
        ..state.clone()
    }
}

fn with_compact_started(state: &ContextState) -> ContextState {
    if !can_compact_in(state) {
        return state.clone();
    }
    ContextState {
        compact_status: CompactStatus::Compacting,
        ..state.clone()
    }
}

/// The script and the hand of a person may both land the same compaction:
/// only the first one counts.
fn with_compact_landed(state: &ContextState) -> ContextState {
    let is_compacting = state.compact_status == CompactStatus::Compacting;
    if !is_compacting {
        return state.clone();
    }
    let turns = turns_in(state);
    let compaction = compaction_of(&turns);
    ContextState {
        compaction,
        compact_status: CompactStatus::Idle,
        ..state.clone()
    }
}

pub fn reduce_context(state: &ContextState, action: &ContextAction) -> ContextState {
    match action {
        ContextAction::Turn => with_turn(state),
        ContextAction::RemoveFile(file_id) => with_file_removed(state, file_id),
        ContextAction::Compact => with_compact_started(state),
        ContextAction::Compacted => with_compact_landed(state),
        ContextAction::Spotlight(slot) => ContextState {
            spotlight: *slot,
            ..state.clone()
        },
        ContextAction::Breakdown(is_open) => ContextState {
            is_breakdown_open: *is_open,
            ..state.clone()
        },
    }
}

fn has_compacted(state: &ContextState) -> bool {
    let is_compacting = state.compact_status == CompactStatus::Compacting;
    let is_compacted = state.compaction.is_some();
    is_compacting || is_compacted
}

/// A turn that arrives on its own: the conversation going on, which always
/// plays.
pub fn turn_step(after: f64) -> ContextStep {
    SessionStep::new(after, ContextAction::Turn)
}

/// A message a person sends: the demonstration presses Send for them until
/// they take over.
pub fn send_step(after: f64, turn_count: usize) -> ContextStep {
    let step = SessionStep::new(after, ContextAction::Turn);
    let by_person = step.by(StepBy::Person).press("send");
    by_person.answered_when(move |state: &ContextState| state.turn_count >= turn_count)
}

/// Compact pressed by the demonstration once it is offered, then the
/// summary landing.
pub fn compact_steps() -> Vec<ContextStep> {
    let compact = SessionStep::new(COMPACT_AFTER_MS, ContextAction::Compact);
    let pressed = compact.by(StepBy::Person).press("compact");
    vec![
        pressed.answered_when(has_compacted),
        SessionStep::new(COMPACT_MS, ContextAction::Compacted),
    ]
}

fn arriving_turns() -> Vec<ContextStep> {
    let count = TURN_COUNT - OPENING_TURNS;
    let steps = (0..count).map(|_| turn_step(TURN_EVERY_MS));
    steps.collect()
}

/// The conversation fills until Compact is offered, the demonstration takes
/// it and the summary lands.
pub fn filling_script() -> Vec<ContextStep> {
    let mut steps = arriving_turns();
    steps.extend(compact_steps());
    steps
}

/// Under reduced motion nothing plays: the context rests full, with Compact
/// on offer, which a person can still take.
pub fn filling_session() -> ContextSessionConfig {
    let initial = context_state_at(OPENING_TURNS);
    let resting = context_state_at(TURN_COUNT);
    SessionConfig::new(
        reduce_context,
        initial,
        resting,
        filling_script(),
        FILLING_LOOP_AFTER_MS,
    )
}

fn budget_in(state: &ContextState) -> ContextBudget {
    let turns = turns_in(state);
    budget_of(&turns, &state.removed_file_ids, state.compaction)
}

fn budget_before_in(state: &ContextState) -> ContextBudget {
    let turns = turns_in(state);
    budget_of(&turns, &state.removed_file_ids, None)
}

/// A context session: the session itself, its window with and without the
/// compaction, and what a person does to it.
#[derive(Clone, Copy)]
pub struct ContextDemo {
    pub session: Session<Div, ContextState, ContextAction>,
    timeouts: Timeouts,
    pub budget: Memo<ContextBudget>,
    /// The window as it was before the compaction landed.
    pub budget_before: Memo<ContextBudget>,
    pub can_compact: Memo<bool>,
}

impl ContextDemo {
    pub fn can_replay(self) -> bool {
        let is_finished = self.session.is_finished.get();
        let is_autoplaying = self.session.is_autoplaying.get();
        is_finished && !is_autoplaying
    }

    pub fn turns(self) -> Vec<ContextItem> {
        self.session.state.with(turns_in)
    }

    pub fn compaction(self) -> Option<Compaction> {
        self.session.state.with(|state| state.compaction)
    }

    pub fn compact_status(self) -> CompactStatus {
        self.session.state.with(|state| state.compact_status)
    }

    pub fn spotlight(self) -> Option<ContextSlot> {
        self.session.state.with(|state| state.spotlight)
    }

    pub fn is_breakdown_open(self) -> bool {
        self.session.state.with(|state| state.is_breakdown_open)
    }

    pub fn remove_file(self, file_id: String) {
        self.session.act.run(ContextAction::RemoveFile(file_id));
    }

    pub fn compact(self) {
        if !self.can_compact.get_untracked() {
            return;
        }
        let act = self.session.act;
        act.run(ContextAction::Compact);
        self.timeouts
            .schedule(move || act.run(ContextAction::Compacted), COMPACT_MS as u64);
    }

    pub fn send(self) {
        self.session.act.run(ContextAction::Turn);
    }

    pub fn set_breakdown_open(self, is_open: bool) {
        self.session.act.run(ContextAction::Breakdown(is_open));
    }

    pub fn replay(self) {
        self.timeouts.clear_all();
        self.session.restart.run(());
    }
}

/// Plays `config` and gives what a context view reads and does.
pub fn use_context_session(config: ContextSessionConfig) -> ContextDemo {
    let session = use_session::<Div, _, _>(config);
    let timeouts = use_timeouts();
    let state = session.state;
    let budget = Memo::new(move |_| state.with(budget_in));
    let budget_before = Memo::new(move |_| state.with(budget_before_in));
    let can_compact = Memo::new(move |_| state.with(can_compact_in));
    ContextDemo {
        session,
        timeouts,
        budget,
        budget_before,
        can_compact,
    }
}
