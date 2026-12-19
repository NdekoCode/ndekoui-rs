use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::TASKS;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Open,
    Replying,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormStatus {
    Idle,
    Invalid,
    Sending,
    Sent,
}

#[derive(Clone, PartialEq)]
pub struct CtaState {
    pub email: String,
    pub form: FormStatus,
    /// Counts the refused submits, so a second refusal nudges the field
    /// again.
    pub attempts: u32,
    pub sent_to: String,
    pub tasks: Vec<TaskStatus>,
}

#[derive(Clone)]
pub enum CtaAction {
    Typed { value: String },
    Submitted,
    Sent,
    Reset,
    Replying { index: usize },
    Resolved { index: usize },
}

type Step = SessionStep<CtaState, CtaAction>;

/// The control the demonstration presses to ask for the link.
pub const SUBMIT: &str = "submit";

fn is_inner_dot(index: usize, letter: char, last: usize) -> bool {
    let is_dot = letter == '.';
    let has_before = index > 0;
    let has_after = index < last;
    is_dot && has_before && has_after
}

/// Whether `domain` has a dot with something on each side of it.
fn has_inner_dot(domain: &str) -> bool {
    let last = domain.len().saturating_sub(1);
    let mut letters = domain.char_indices();
    letters.any(|(index, letter)| is_inner_dot(index, letter, last))
}

/// Whether `email` reads as an address once trimmed: no space, one `@`
/// with something before it, and a dot inside what follows, as React's
/// `/^[^\s@]+@[^\s@]+\.[^\s@]+$/`.
fn is_email_like(email: &str) -> bool {
    let text = email.trim();
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    if local.is_empty() {
        return false;
    }
    if domain.contains('@') {
        return false;
    }
    has_inner_dot(domain)
}

fn all_tasks(status: TaskStatus) -> Vec<TaskStatus> {
    vec![status; TASKS.len()]
}

pub fn initial() -> CtaState {
    CtaState {
        email: String::new(),
        form: FormStatus::Idle,
        attempts: 0,
        sent_to: String::new(),
        tasks: all_tasks(TaskStatus::Open),
    }
}

fn submitted(state: &CtaState) -> CtaState {
    let is_idle = state.form == FormStatus::Idle;
    let is_refused = state.form == FormStatus::Invalid;
    let can_submit = is_idle || is_refused;
    if !can_submit {
        return state.clone();
    }
    let is_shaped = is_email_like(&state.email);
    if !is_shaped {
        let attempts = state.attempts + 1;
        return CtaState {
            form: FormStatus::Invalid,
            attempts,
            ..state.clone()
        };
    }
    CtaState {
        form: FormStatus::Sending,
        ..state.clone()
    }
}

fn sent(state: &CtaState) -> CtaState {
    let is_sending = state.form == FormStatus::Sending;
    if !is_sending {
        return state.clone();
    }
    let sent_to = state.email.trim().to_string();
    CtaState {
        form: FormStatus::Sent,
        sent_to,
        ..state.clone()
    }
}

fn with_task(state: &CtaState, index: usize, status: TaskStatus) -> CtaState {
    let mut next = state.clone();
    let task = next.tasks.get_mut(index);
    if let Some(task) = task {
        *task = status;
    }
    next
}

pub fn reducer(state: &CtaState, action: &CtaAction) -> CtaState {
    match action {
        CtaAction::Typed { value } => CtaState {
            email: value.clone(),
            form: FormStatus::Idle,
            ..state.clone()
        },
        CtaAction::Submitted => submitted(state),
        CtaAction::Sent => sent(state),
        CtaAction::Reset => CtaState {
            email: String::new(),
            form: FormStatus::Idle,
            ..state.clone()
        },
        CtaAction::Replying { index } => with_task(state, *index, TaskStatus::Replying),
        CtaAction::Resolved { index } => with_task(state, *index, TaskStatus::Done),
    }
}

pub fn resolved_count_of(state: &CtaState) -> usize {
    let resolved = state
        .tasks
        .iter()
        .filter(|status| **status == TaskStatus::Done);
    resolved.count()
}

const TYPED_EMAIL: &str = "amina@lubumbashi-books.example";

const KEY_MS: u64 = 48;

pub const SEND_MS: u64 = 1100;

fn typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, value) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, start_after, KEY_MS);
        let action = CtaAction::Typed { value };
        let step = SessionStep::new(after as f64, action).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn replying(after: f64, index: usize) -> Step {
    SessionStep::new(after, CtaAction::Replying { index })
}

fn resolved(after: f64, index: usize) -> Step {
    SessionStep::new(after, CtaAction::Resolved { index })
}

fn submit(after: f64) -> Step {
    SessionStep::new(after, CtaAction::Submitted)
        .by(StepBy::Demo)
        .press(SUBMIT)
}

/// The queue clears on its own clock. Someone types an address and asks
/// for the link while the second conversation is being answered, and the
/// rest of the queue goes on after the link is sent.
pub fn script() -> Vec<Step> {
    let mut steps = vec![replying(1200.0, 0), resolved(1300.0, 0), replying(600.0, 1)];
    steps.extend(typing(TYPED_EMAIL, 500));
    steps.extend([
        resolved(500.0, 1),
        submit(900.0),
        replying(1500.0, 2),
        resolved(1300.0, 2),
        replying(700.0, 3),
        resolved(1200.0, 3),
        replying(700.0, 4),
        resolved(1200.0, 4),
    ]);
    steps
}

/// Under reduced motion the address is typed and the whole queue is
/// cleared.
pub fn resting() -> CtaState {
    CtaState {
        email: TYPED_EMAIL.to_string(),
        tasks: all_tasks(TaskStatus::Done),
        ..initial()
    }
}

pub const LOOP_AFTER_MS: f64 = 3600.0;
