use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::ui::morph_button::MorphState;

use super::data::{DEMO_COMMENT, OLD_COMMENT, OLD_THREAD_LINE, TARGET_LINE};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReplyStatus {
    Typing,
    Suggestion,
    Note,
}

/// A conversation on a line: the comment, the agent's reply, where its
/// suggestion stands, and whether it is resolved and folded.
#[derive(Clone, PartialEq)]
pub struct Thread {
    pub line_key: &'static str,
    pub comment: String,
    pub reply: ReplyStatus,
    pub apply: MorphState,
    pub is_resolved: bool,
    pub is_folded: bool,
}

#[derive(Clone, PartialEq)]
pub struct ReviewState {
    /// The line whose comment field is open.
    pub open_line: Option<&'static str>,
    pub draft: String,
    pub threads: Vec<Thread>,
}

#[derive(Clone)]
pub enum ReviewAction {
    Opened(&'static str),
    Closed,
    Typed(String),
    Posted,
    Replied(&'static str),
    Applying(&'static str),
    Applied(&'static str),
    Resolved(&'static str),
    Folded(&'static str),
}

type Step = SessionStep<ReviewState, ReviewAction>;

fn old_thread() -> Thread {
    Thread {
        line_key: OLD_THREAD_LINE,
        comment: OLD_COMMENT.to_string(),
        reply: ReplyStatus::Note,
        apply: MorphState::Idle,
        is_resolved: true,
        is_folded: true,
    }
}

pub fn initial() -> ReviewState {
    ReviewState {
        open_line: None,
        draft: String::new(),
        threads: vec![old_thread()],
    }
}

pub fn thread_of<'a>(state: &'a ReviewState, line_key: &str) -> Option<&'a Thread> {
    state
        .threads
        .iter()
        .find(|thread| thread.line_key == line_key)
}

pub fn has_guard_of(state: &ReviewState) -> bool {
    let target = thread_of(state, TARGET_LINE);
    target.is_some_and(|thread| thread.apply == MorphState::Done)
}

fn patched(state: &ReviewState, line_key: &str, change: fn(&Thread) -> Thread) -> ReviewState {
    let threads = state
        .threads
        .iter()
        .map(|thread| patched_thread(thread, line_key, change))
        .collect();
    ReviewState {
        threads,
        ..state.clone()
    }
}

fn patched_thread(thread: &Thread, line_key: &str, change: fn(&Thread) -> Thread) -> Thread {
    if thread.line_key == line_key {
        return change(thread);
    }
    thread.clone()
}

fn comment_of(state: &ReviewState) -> String {
    let trimmed = state.draft.trim();
    if trimmed.is_empty() {
        return DEMO_COMMENT.to_string();
    }
    trimmed.to_string()
}

fn posted(state: &ReviewState) -> ReviewState {
    let Some(line_key) = state.open_line else {
        return state.clone();
    };
    let thread = Thread {
        line_key,
        comment: comment_of(state),
        reply: ReplyStatus::Typing,
        apply: MorphState::Idle,
        is_resolved: false,
        is_folded: false,
    };
    let mut threads = state.threads.clone();
    threads.push(thread);
    ReviewState {
        open_line: None,
        draft: String::new(),
        threads,
    }
}

fn reply_for(line_key: &str) -> ReplyStatus {
    if line_key == TARGET_LINE {
        return ReplyStatus::Suggestion;
    }
    ReplyStatus::Note
}

fn replied(thread: &Thread) -> Thread {
    if thread.reply != ReplyStatus::Typing {
        return thread.clone();
    }
    Thread {
        reply: reply_for(thread.line_key),
        ..thread.clone()
    }
}

fn applying(thread: &Thread) -> Thread {
    let has_suggestion = thread.reply == ReplyStatus::Suggestion;
    let is_idle = thread.apply == MorphState::Idle;
    let can_apply = has_suggestion && is_idle;
    if !can_apply {
        return thread.clone();
    }
    Thread {
        apply: MorphState::Busy,
        ..thread.clone()
    }
}

fn applied(thread: &Thread) -> Thread {
    if thread.apply != MorphState::Busy {
        return thread.clone();
    }
    Thread {
        apply: MorphState::Done,
        ..thread.clone()
    }
}

fn resolved(thread: &Thread) -> Thread {
    if thread.reply == ReplyStatus::Typing {
        return thread.clone();
    }
    Thread {
        is_resolved: true,
        is_folded: true,
        ..thread.clone()
    }
}

fn folded(thread: &Thread) -> Thread {
    Thread {
        is_folded: !thread.is_folded,
        ..thread.clone()
    }
}

fn opened(state: &ReviewState, line_key: &'static str) -> ReviewState {
    let has_thread = thread_of(state, line_key).is_some();
    if has_thread {
        return state.clone();
    }
    ReviewState {
        open_line: Some(line_key),
        draft: String::new(),
        ..state.clone()
    }
}

pub fn reducer(state: &ReviewState, action: &ReviewAction) -> ReviewState {
    match action {
        ReviewAction::Opened(line_key) => opened(state, line_key),
        ReviewAction::Closed => ReviewState {
            open_line: None,
            draft: String::new(),
            ..state.clone()
        },
        ReviewAction::Typed(text) => ReviewState {
            draft: text.clone(),
            ..state.clone()
        },
        ReviewAction::Posted => posted(state),
        ReviewAction::Replied(line_key) => patched(state, line_key, replied),
        ReviewAction::Applying(line_key) => patched(state, line_key, applying),
        ReviewAction::Applied(line_key) => patched(state, line_key, applied),
        ReviewAction::Resolved(line_key) => patched(state, line_key, resolved),
        ReviewAction::Folded(line_key) => patched(state, line_key, folded),
    }
}

const CHUNK: usize = 2;

fn delay_of_chunk(index: usize) -> f64 {
    if index == 0 {
        return 700.0;
    }
    60.0
}

fn typing_steps() -> Vec<Step> {
    let mut steps = Vec::new();
    let length = DEMO_COMMENT.len();
    let last = length + CHUNK;
    for end in (CHUNK..last).step_by(CHUNK) {
        let cut = end.min(length);
        let text = DEMO_COMMENT[..cut].to_string();
        let after = delay_of_chunk(steps.len());
        let step = SessionStep::new(after, ReviewAction::Typed(text)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn has_posted(state: &ReviewState) -> bool {
    thread_of(state, TARGET_LINE).is_some()
}

fn has_pressed_apply(state: &ReviewState) -> bool {
    let target = thread_of(state, TARGET_LINE);
    target.is_some_and(|thread| thread.apply != MorphState::Idle)
}

pub const REPLY_MS: u64 = 1700;

pub const APPLY_MS: u64 = 900;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

/// The control the demonstration presses to open the target line's field.
pub const PLUS_TARGET: &str = "plus-divide";

pub fn script() -> Vec<Step> {
    let open = SessionStep::new(1200.0, ReviewAction::Opened(TARGET_LINE))
        .by(StepBy::Demo)
        .press(PLUS_TARGET);
    let mut steps = vec![open];
    steps.extend(typing_steps());
    steps.extend([
        SessionStep::new(500.0, ReviewAction::Posted)
            .by(StepBy::Person)
            .press("post")
            .answered_when(has_posted),
        SessionStep::new(REPLY_MS as f64, ReviewAction::Replied(TARGET_LINE)),
        SessionStep::new(DECIDE_AFTER_MS, ReviewAction::Applying(TARGET_LINE))
            .by(StepBy::Person)
            .press("apply")
            .answered_when(has_pressed_apply),
        SessionStep::new(APPLY_MS as f64, ReviewAction::Applied(TARGET_LINE)),
        SessionStep::new(2200.0, ReviewAction::Resolved(TARGET_LINE))
            .by(StepBy::Demo)
            .press("resolve"),
    ]);
    steps
}

/// Under reduced motion the thread rests open, so the applied suggestion can
/// be read.
pub fn resting() -> ReviewState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    reducer(&state, &ReviewAction::Folded(TARGET_LINE))
}

pub const LOOP_AFTER_MS: f64 = 3200.0;
