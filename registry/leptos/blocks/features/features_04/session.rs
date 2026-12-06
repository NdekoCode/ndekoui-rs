use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{PLAN_STEPS, PROMPT_TEXT};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    Upcoming,
    Running,
    Waiting,
    Done,
    Skipped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrayStatus {
    Idle,
    Reading,
    Planned,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    None,
    Waiting,
    Approved,
    Declined,
}

#[derive(Clone, PartialEq)]
pub struct RunState {
    pub prompt: String,
    pub tray: TrayStatus,
    pub steps: Vec<PlanStatus>,
    pub context: i32,
    pub cost: f64,
    pub approval: Approval,
}

#[derive(Clone, PartialEq)]
pub enum RunAction {
    Typed { value: String },
    Sent,
    Read,
    Planned,
    Advanced { step: i32, context: i32, cost: f64 },
    Asked,
    Approved,
    Declined,
}

type Step = SessionStep<RunState, RunAction>;

const LAST_STEP: i32 = PLAN_STEPS.len() as i32 - 1;

const APPROVED_COST_USD: f64 = 0.014;

const APPROVED_CONTEXT_PERCENT: i32 = 8;

fn steps_of(status: PlanStatus) -> Vec<PlanStatus> {
    vec![status; PLAN_STEPS.len()]
}

pub fn initial() -> RunState {
    RunState {
        prompt: String::new(),
        tray: TrayStatus::Idle,
        steps: steps_of(PlanStatus::Upcoming),
        context: 0,
        cost: f64::from(0),
        approval: Approval::None,
    }
}

fn with_step(steps: &[PlanStatus], index: i32, status: PlanStatus) -> Vec<PlanStatus> {
    steps
        .iter()
        .enumerate()
        .map(|(position, &current)| {
            if position as i32 == index {
                return status;
            }
            current
        })
        .collect::<Vec<_>>()
}

fn planned(state: &RunState) -> RunState {
    let is_not_started = state.steps[0] == PlanStatus::Upcoming;
    if !is_not_started {
        return RunState {
            tray: TrayStatus::Planned,
            ..state.clone()
        };
    }
    let steps = with_step(&state.steps, 0, PlanStatus::Running);
    RunState {
        tray: TrayStatus::Planned,
        steps,
        ..state.clone()
    }
}

fn advanced(state: &RunState, step: usize, context: i32, cost: f64) -> RunState {
    let mut steps = with_step(&state.steps, step as i32, PlanStatus::Done);
    let next = step + 1;
    let is_automatic = (next as i32) < LAST_STEP;
    let is_upcoming = state.steps[next] == PlanStatus::Upcoming;
    if is_automatic && is_upcoming {
        steps = with_step(&steps, next as i32, PlanStatus::Running);
    }
    RunState {
        steps,
        context,
        cost,
        ..state.clone()
    }
}

fn asked(state: &RunState) -> RunState {
    if state.approval != Approval::None {
        return state.clone();
    }
    let steps = with_step(&state.steps, LAST_STEP, PlanStatus::Waiting);
    RunState {
        steps,
        approval: Approval::Waiting,
        ..state.clone()
    }
}

fn approved(state: &RunState) -> RunState {
    if state.approval != Approval::Waiting {
        return state.clone();
    }
    let steps = with_step(&state.steps, LAST_STEP, PlanStatus::Done);
    RunState {
        steps,
        approval: Approval::Approved,
        cost: state.cost + APPROVED_COST_USD,
        context: state.context + APPROVED_CONTEXT_PERCENT,
        ..state.clone()
    }
}

fn declined(state: &RunState) -> RunState {
    if state.approval != Approval::Waiting {
        return state.clone();
    }
    let steps = with_step(&state.steps, LAST_STEP, PlanStatus::Skipped);
    RunState {
        steps,
        approval: Approval::Declined,
        ..state.clone()
    }
}

pub fn reducer(state: &RunState, action: &RunAction) -> RunState {
    match action {
        RunAction::Typed { value } => RunState {
            prompt: value.clone(),
            ..state.clone()
        },
        RunAction::Sent => RunState {
            tray: TrayStatus::Reading,
            ..state.clone()
        },
        RunAction::Read => RunState {
            context: 18,
            cost: 0.012,
            ..state.clone()
        },
        RunAction::Planned => planned(state),
        RunAction::Advanced {
            step,
            context,
            cost,
        } => advanced(
            state,
            usize::try_from(*step).unwrap_or_default(),
            *context,
            *cost,
        ),
        RunAction::Asked => asked(state),
        RunAction::Approved => approved(state),
        RunAction::Declined => declined(state),
    }
}

pub fn done_count_of(state: &RunState) -> usize {
    let done = state
        .steps
        .iter()
        .filter(|status| **status == PlanStatus::Done)
        .copied()
        .collect::<Vec<_>>();
    done.len()
}

const KEY_MS: i32 = 38;

pub const TRAY_READ_MS: i32 = 1400;

fn typing(text: &str, start_after: i32) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            SessionStep::new(
                key_delay_of(
                    index,
                    u64::try_from(start_after).unwrap_or_default(),
                    u64::try_from(KEY_MS).unwrap_or_default(),
                ) as f64,
                RunAction::Typed { value },
            )
            .by(StepBy::Demo)
        })
        .collect()
}

fn has_answered(state: &RunState) -> bool {
    state.approval != Approval::Waiting
}

pub fn script() -> Vec<Step> {
    [
        typing(PROMPT_TEXT, 700),
        vec![
            SessionStep::new(600.0, RunAction::Sent)
                .by(StepBy::Demo)
                .press("send"),
            SessionStep::new(1100.0, RunAction::Read),
            SessionStep::new(900.0, RunAction::Planned),
            SessionStep::new(
                1100.0,
                RunAction::Advanced {
                    step: 0,
                    context: 34,
                    cost: 0.027,
                },
            ),
            SessionStep::new(
                1200.0,
                RunAction::Advanced {
                    step: 1,
                    context: 52,
                    cost: 0.041,
                },
            ),
            SessionStep::new(
                1200.0,
                RunAction::Advanced {
                    step: 2,
                    context: 63,
                    cost: 0.052,
                },
            ),
            SessionStep::new(700.0, RunAction::Asked),
            SessionStep::new(2600.0, RunAction::Approved)
                .by(StepBy::Person)
                .press("approve")
                .answered_when(has_answered),
        ],
    ]
    .concat()
}

pub fn resting() -> RunState {
    RunState {
        prompt: PROMPT_TEXT.to_string(),
        tray: TrayStatus::Planned,
        steps: vec![
            PlanStatus::Done,
            PlanStatus::Done,
            PlanStatus::Done,
            PlanStatus::Waiting,
        ],
        context: 63,
        cost: 0.052,
        approval: Approval::Waiting,
    }
}

pub const LOOP_AFTER_MS: i32 = 4200;
