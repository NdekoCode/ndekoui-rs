use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{DONE_AT_FIRST, STEPS, StepId, WORKSPACE_NAME, step_of};

/// The guide is a card, a pill once snoozed, a short message once every
/// step is done, or put away.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Card,
    Pill,
    Complete,
    Gone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Demo,
    Person,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepStatus {
    Done,
    Current,
    Locked,
}

#[derive(Clone, PartialEq)]
pub struct ChecklistState {
    /// The steps that are done, in the order they were done.
    pub done: Vec<StepId>,
    pub open_id: Option<StepId>,
    /// The how-to that is unfolded inside the open step.
    pub how_to_id: Option<StepId>,
    pub view: View,
    /// Who did the last step: the message that follows only fades for the
    /// one who brought it up.
    pub completed_by: Option<Source>,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum ChecklistAction {
    StepToggled(StepId),
    HowToToggled(StepId),
    StepCompleted(StepId, Source),
    Snoozed,
    Resumed,
    Dismissed,
    CompletionFaded(Source),
}

type Step = SessionStep<ChecklistState, ChecklistAction>;

pub const TOTAL: usize = STEPS.len();

/// The steps are done in order: the first one that is not done is the
/// current one.
pub fn current_of(done: &[StepId]) -> Option<StepId> {
    let current = STEPS.iter().find(|step| !done.contains(&step.id));
    let step = current?;
    Some(step.id)
}

pub fn status_of(done: &[StepId], id: StepId) -> StepStatus {
    if done.contains(&id) {
        return StepStatus::Done;
    }
    if current_of(done) == Some(id) {
        return StepStatus::Current;
    }
    StepStatus::Locked
}

pub fn initial() -> ChecklistState {
    ChecklistState {
        done: DONE_AT_FIRST.to_vec(),
        open_id: current_of(DONE_AT_FIRST),
        how_to_id: None,
        view: View::Card,
        completed_by: None,
        spoken: String::new(),
    }
}

fn step_toggled(state: &ChecklistState, id: StepId) -> ChecklistState {
    let is_locked = status_of(&state.done, id) == StepStatus::Locked;
    if is_locked {
        return state.clone();
    }
    if state.open_id == Some(id) {
        return ChecklistState {
            open_id: None,
            how_to_id: None,
            ..state.clone()
        };
    }
    ChecklistState {
        open_id: Some(id),
        how_to_id: None,
        ..state.clone()
    }
}

fn how_to_toggled(state: &ChecklistState, id: StepId) -> ChecklistState {
    if state.open_id != Some(id) {
        return state.clone();
    }
    if state.how_to_id == Some(id) {
        return ChecklistState {
            how_to_id: None,
            ..state.clone()
        };
    }
    ChecklistState {
        how_to_id: Some(id),
        ..state.clone()
    }
}

/// Doing the current step ticks it, and the next one unlocks and opens.
/// After the last one the card says so.
fn step_completed(state: &ChecklistState, id: StepId, source: Source) -> ChecklistState {
    if current_of(&state.done) != Some(id) {
        return state.clone();
    }
    let mut done = state.done.clone();
    done.push(id);
    let Some(next_id) = current_of(&done) else {
        return ChecklistState {
            done,
            open_id: None,
            how_to_id: None,
            view: View::Complete,
            completed_by: Some(source),
            spoken: format!("All {TOTAL} steps done. {WORKSPACE_NAME} is set up"),
        };
    };
    let title = step_of(id).title;
    let next_title = step_of(next_id).title;
    let count = done.len();
    let spoken = format!("{title}: done, {count} of {TOTAL}. Next: {next_title}");
    ChecklistState {
        done,
        open_id: Some(next_id),
        how_to_id: None,
        spoken,
        ..state.clone()
    }
}

fn snoozed(state: &ChecklistState) -> ChecklistState {
    if state.view != View::Card {
        return state.clone();
    }
    ChecklistState {
        view: View::Pill,
        spoken: "Setup guide snoozed".to_string(),
        ..state.clone()
    }
}

fn resumed(state: &ChecklistState) -> ChecklistState {
    let is_pill = state.view == View::Pill;
    let is_gone = state.view == View::Gone;
    let is_put_away = is_pill || is_gone;
    if !is_put_away {
        return state.clone();
    }
    ChecklistState {
        view: View::Card,
        open_id: current_of(&state.done),
        how_to_id: None,
        spoken: "Setup guide opened".to_string(),
        ..state.clone()
    }
}

fn dismissed(state: &ChecklistState) -> ChecklistState {
    if state.view == View::Gone {
        return state.clone();
    }
    ChecklistState {
        view: View::Gone,
        spoken: "Setup guide dismissed. It stays in the top bar".to_string(),
        ..state.clone()
    }
}

fn completion_faded(state: &ChecklistState, source: Source) -> ChecklistState {
    let is_showing_message = state.view == View::Complete;
    let is_its_own = state.completed_by == Some(source);
    if !is_showing_message || !is_its_own {
        return state.clone();
    }
    ChecklistState {
        view: View::Gone,
        spoken: String::new(),
        ..state.clone()
    }
}

pub fn reducer(state: &ChecklistState, action: &ChecklistAction) -> ChecklistState {
    match action {
        ChecklistAction::StepToggled(id) => step_toggled(state, id),
        ChecklistAction::HowToToggled(id) => how_to_toggled(state, id),
        ChecklistAction::StepCompleted(id, source) => step_completed(state, id, *source),
        ChecklistAction::Snoozed => snoozed(state),
        ChecklistAction::Resumed => resumed(state),
        ChecklistAction::Dismissed => dismissed(state),
        ChecklistAction::CompletionFaded(source) => completion_faded(state, *source),
    }
}

/// How long the message that everything is done stays before the card
/// fades.
pub const COMPLETE_FOR_MS: u64 = 3600;

fn completes(after: f64, id: StepId, press: &'static str) -> Step {
    let action = ChecklistAction::StepCompleted(id, Source::Demo);
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(press)
}

/// Two steps are done with their how-to read first: the state the guide
/// rests in.
fn first_steps() -> Vec<Step> {
    let read_how_to = ChecklistAction::HowToToggled("invite");
    vec![
        SessionStep::new(1500.0, read_how_to)
            .by(StepBy::Demo)
            .press("howto-invite"),
        completes(2300.0, "invite", "cta-invite"),
    ]
}

/// A person does every step, so they are the demonstration's: the guide is
/// snoozed into its pill and brought back, then the last steps are done. The
/// fade that follows is the card's own doing, and it plays even when a
/// person took over while the message was up.
pub fn script() -> Vec<Step> {
    let mut steps = first_steps();
    let fade = ChecklistAction::CompletionFaded(Source::Demo);
    steps.extend([
        completes(2000.0, "source", "cta-source"),
        SessionStep::new(1700.0, ChecklistAction::Snoozed)
            .by(StepBy::Demo)
            .press("snooze"),
        SessionStep::new(1900.0, ChecklistAction::Resumed)
            .by(StepBy::Demo)
            .press("pill"),
        completes(1500.0, "agent", "cta-agent"),
        completes(1700.0, "run", "cta-run"),
        SessionStep::new(COMPLETE_FOR_MS as f64, fade),
    ]);
    steps
}

/// Under reduced motion two of five steps are done and the third is open,
/// with its button to press.
pub fn resting() -> ChecklistState {
    let mut state = initial();
    for step in first_steps() {
        state = reducer(&state, &step.action);
    }
    ChecklistState {
        spoken: String::new(),
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 2200.0;
