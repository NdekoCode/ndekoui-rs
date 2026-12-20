use ndekoui_dioxus::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::agent_run::CallStatus;
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::run_session::resting_of;

use super::data::{
    FOLDED_BY_DEMO, MEMO, QUESTION, StepId, answer_tokens, section_words_of, seed_of,
};

/// Where the research stands, in the order it moves through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Idle,
    Researching,
    Answering,
    Answered,
    Asking,
    Sharing,
    Shared,
    Kept,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

/// A step of the research, running or done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActivityRun {
    pub id: StepId,
    pub status: CallStatus,
    pub started_at: f64,
    pub ended_at: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResearchState {
    pub draft: String,
    pub question: Option<String>,
    pub follow_ups: Vec<String>,
    pub stage: Stage,
    pub activity: Vec<ActivityRun>,
    pub sections_started: usize,
    pub sections_done: usize,
    pub folded_sections: Vec<&'static str>,
    pub cost_usd: f64,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
    pub demo_lit_source: Option<usize>,
    pub is_sheet_open: bool,
}

#[derive(Clone, Debug)]
pub enum ResearchAction {
    Typed(String),
    Sent,
    StepStarted(StepId),
    StepDone(StepId),
    SectionStarted,
    SectionDone,
    Answering,
    Answered,
    Asked,
    Decided(Decision),
    Shared,
    Lit(Option<usize>),
    SectionToggled(&'static str),
    Sheet(bool),
    Batch(Vec<ResearchAction>),
}

type Step = SessionStep<ResearchState, ResearchAction>;

fn initial() -> ResearchState {
    ResearchState {
        draft: String::new(),
        question: None,
        follow_ups: Vec::new(),
        stage: Stage::Idle,
        activity: Vec::new(),
        sections_started: 0,
        sections_done: 0,
        folded_sections: Vec::new(),
        cost_usd: 0.0,
        started_at: None,
        ended_at: None,
        demo_lit_source: None,
        is_sheet_open: false,
    }
}

/// Whether the run is over, the memo shared or kept.
pub fn is_over(stage: Stage) -> bool {
    let is_shared = stage == Stage::Shared;
    let is_kept = stage == Stage::Kept;
    is_shared || is_kept
}

/// A person who takes over while the question is being typed sends the
/// whole question, not the half that was typed.
fn question_of(draft: &str) -> String {
    let trimmed = draft.trim();
    let is_unfinished_demo = QUESTION.starts_with(trimmed);
    if is_unfinished_demo {
        return QUESTION.to_string();
    }
    trimmed.to_string()
}

/// What Send would post now: the first question, then follow-ups once the
/// run is over. Nothing while the agent works.
pub fn sendable_text_of(state: &ResearchState) -> Option<String> {
    if state.question.is_none() {
        let question = question_of(&state.draft);
        return Some(question);
    }
    let text = state.draft.trim().to_string();
    let has_text = !text.is_empty();
    let is_finished = is_over(state.stage);
    let can_follow_up = is_finished && has_text;
    if can_follow_up {
        return Some(text);
    }
    None
}

fn sent(state: &ResearchState, now: f64) -> ResearchState {
    let Some(text) = sendable_text_of(state) else {
        return state.clone();
    };
    if state.question.is_none() {
        return ResearchState {
            draft: String::new(),
            question: Some(text),
            stage: Stage::Researching,
            started_at: Some(now),
            ..state.clone()
        };
    }
    let mut next = state.clone();
    next.draft = String::new();
    next.follow_ups.push(text);
    next
}

fn step_started(state: &ResearchState, id: StepId, now: f64) -> ResearchState {
    let is_known = state.activity.iter().any(|run| run.id == id);
    if is_known {
        return state.clone();
    }
    let run = ActivityRun {
        id,
        status: CallStatus::Running,
        started_at: now,
        ended_at: None,
    };
    let mut next = state.clone();
    next.activity.push(run);
    next
}

fn is_running_step(run: &ActivityRun, id: StepId) -> bool {
    let is_step = run.id == id;
    let is_running = run.status == CallStatus::Running;
    is_step && is_running
}

fn ended_run_of(run: &ActivityRun, id: StepId, now: f64) -> ActivityRun {
    if run.id != id {
        return *run;
    }
    ActivityRun {
        status: CallStatus::Done,
        ended_at: Some(now),
        ..*run
    }
}

fn step_done(state: &ResearchState, id: StepId, now: f64) -> ResearchState {
    let was_running = state.activity.iter().any(|run| is_running_step(run, id));
    if !was_running {
        return state.clone();
    }
    let runs = state.activity.iter().map(|run| ended_run_of(run, id, now));
    let activity = runs.collect();
    let seed = seed_of(id);
    let cost_usd = state.cost_usd + seed.usd;
    ResearchState {
        activity,
        cost_usd,
        ..state.clone()
    }
}

fn section_started(state: &ResearchState) -> ResearchState {
    let is_writing = state.sections_started > state.sections_done;
    let is_complete = state.sections_started >= MEMO.len();
    let is_busy = is_writing || is_complete;
    if is_busy {
        return state.clone();
    }
    let sections_started = state.sections_started + 1;
    ResearchState {
        sections_started,
        ..state.clone()
    }
}

fn answering(state: &ResearchState, now: f64) -> ResearchState {
    if state.stage != Stage::Researching {
        return state.clone();
    }
    ResearchState {
        stage: Stage::Answering,
        ended_at: Some(now),
        ..state.clone()
    }
}

fn staged(state: &ResearchState, from: Stage, to: Stage) -> ResearchState {
    if state.stage != from {
        return state.clone();
    }
    ResearchState {
        stage: to,
        ..state.clone()
    }
}

fn decided(state: &ResearchState, decision: Decision) -> ResearchState {
    if decision == Decision::Approved {
        return staged(state, Stage::Asking, Stage::Sharing);
    }
    staged(state, Stage::Asking, Stage::Kept)
}

fn section_toggled(state: &ResearchState, id: &'static str) -> ResearchState {
    let mut next = state.clone();
    let is_folded = state.folded_sections.contains(&id);
    if is_folded {
        next.folded_sections.retain(|folded| *folded != id);
        return next;
    }
    next.folded_sections.push(id);
    next
}

fn applied_all(state: &ResearchState, actions: &[ResearchAction], now: f64) -> ResearchState {
    let mut next = state.clone();
    for inner in actions {
        next = apply_at(&next, inner, now);
    }
    next
}

fn apply_at(state: &ResearchState, action: &ResearchAction, now: f64) -> ResearchState {
    match action {
        ResearchAction::Typed(text) => ResearchState {
            draft: text.clone(),
            ..state.clone()
        },
        ResearchAction::Sent => sent(state, now),
        ResearchAction::StepStarted(id) => step_started(state, *id, now),
        ResearchAction::StepDone(id) => step_done(state, *id, now),
        ResearchAction::SectionStarted => section_started(state),
        ResearchAction::SectionDone => ResearchState {
            sections_done: state.sections_started,
            ..state.clone()
        },
        ResearchAction::Answering => answering(state, now),
        ResearchAction::Answered => staged(state, Stage::Answering, Stage::Answered),
        ResearchAction::Asked => staged(state, Stage::Answered, Stage::Asking),
        ResearchAction::Decided(decision) => decided(state, *decision),
        ResearchAction::Shared => staged(state, Stage::Sharing, Stage::Shared),
        ResearchAction::Lit(source) => ResearchState {
            demo_lit_source: *source,
            ..state.clone()
        },
        ResearchAction::SectionToggled(id) => section_toggled(state, id),
        ResearchAction::Sheet(is_open) => ResearchState {
            is_sheet_open: *is_open,
            ..state.clone()
        },
        ResearchAction::Batch(actions) => applied_all(state, actions, now),
    }
}

fn reducer(state: &ResearchState, action: &ResearchAction) -> ResearchState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn has_asked(state: &ResearchState) -> bool {
    state.question.is_some()
}

fn has_decided(state: &ResearchState) -> bool {
    state.stage >= Stage::Sharing
}

pub const WORD_MS: u32 = 55;

pub const ANSWER_WORD_MS: u32 = 45;

/// A stream is given a little longer than its words need, so its last
/// word lands before the next step.
const STREAM_MARGIN_MS: f64 = 200.0;

const KEY_MS: u64 = 40;

const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

pub const SHARE_MS: u64 = 900;

const LOOP_AFTER_MS: f64 = 3200.0;

/// The press the demonstration shows on the heading of `FOLDED_BY_DEMO`.
const FOLD_PRESS: &str = "section-evidence";

fn section_ms_of(index: usize) -> f64 {
    let words = section_words_of(index) as f64;
    let stream_ms = words * f64::from(WORD_MS);
    stream_ms + STREAM_MARGIN_MS
}

fn answer_ms() -> f64 {
    let tokens = answer_tokens().len() as f64;
    let stream_ms = tokens * f64::from(ANSWER_WORD_MS);
    stream_ms + STREAM_MARGIN_MS
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, typed) in prefixes.into_iter().enumerate() {
        let delay = key_delay_of(index, start_after, KEY_MS);
        let after = delay as f64;
        let step = SessionStep::new(after, ResearchAction::Typed(typed)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn frame(after: f64, actions: Vec<ResearchAction>) -> Step {
    SessionStep::new(after, ResearchAction::Batch(actions))
}

fn started(id: StepId) -> ResearchAction {
    ResearchAction::StepStarted(id)
}

fn done(id: StepId) -> ResearchAction {
    ResearchAction::StepDone(id)
}

fn lit(after: f64, source: Option<usize>) -> Step {
    SessionStep::new(after, ResearchAction::Lit(source)).by(StepBy::Demo)
}

fn sheet(after: f64, is_open: bool) -> Step {
    SessionStep::new(after, ResearchAction::Sheet(is_open)).by(StepBy::Demo)
}

/// Each source is read while the section drawn from the one before it is
/// written.
fn opening() -> Vec<Step> {
    let send = SessionStep::new(500.0, ResearchAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_asked);
    let mut steps = typing_steps(QUESTION, 1000);
    steps.extend([
        send,
        frame(500.0, vec![started(StepId::Plan)]),
        frame(1000.0, vec![done(StepId::Plan), started(StepId::Search)]),
        frame(1100.0, vec![done(StepId::Search), started(StepId::Notes)]),
        frame(
            1300.0,
            vec![
                done(StepId::Notes),
                ResearchAction::SectionStarted,
                started(StepId::Cohort),
            ],
        ),
        sheet(300.0, true),
        frame(section_ms_of(0), vec![ResearchAction::SectionDone]),
        frame(
            250.0,
            vec![
                done(StepId::Cohort),
                ResearchAction::SectionStarted,
                started(StepId::Issue),
            ],
        ),
        frame(section_ms_of(1), vec![ResearchAction::SectionDone]),
        frame(
            250.0,
            vec![
                done(StepId::Issue),
                ResearchAction::SectionStarted,
                started(StepId::Check),
            ],
        ),
        frame(section_ms_of(2), vec![ResearchAction::SectionDone]),
        frame(
            200.0,
            vec![done(StepId::Check), ResearchAction::SectionStarted],
        ),
        frame(section_ms_of(3), vec![ResearchAction::SectionDone]),
        sheet(1000.0, false),
        frame(500.0, vec![ResearchAction::Answering]),
        frame(answer_ms(), vec![ResearchAction::Answered]),
        lit(800.0, Some(1)),
        lit(600.0, Some(2)),
        lit(600.0, Some(3)),
        lit(500.0, None),
        frame(600.0, vec![ResearchAction::Asked]),
    ]);
    steps
}

fn closing() -> Vec<Step> {
    let allow = SessionStep::new(
        DEMO_DECIDES_AFTER_MS,
        ResearchAction::Decided(Decision::Approved),
    )
    .by(StepBy::Person)
    .press("allow")
    .answered_when(has_decided);
    let fold = SessionStep::new(1500.0, ResearchAction::SectionToggled(FOLDED_BY_DEMO))
        .by(StepBy::Demo)
        .press(FOLD_PRESS);
    vec![
        allow,
        SessionStep::new(SHARE_MS as f64, ResearchAction::Shared),
        fold,
    ]
}

/// Under reduced motion the research is over and the request to share
/// waits, with its buttons to read.
fn resting() -> ResearchState {
    let opening = opening();
    let asked = resting_of(initial(), &opening, apply_at);
    ResearchState {
        is_sheet_open: false,
        demo_lit_source: None,
        ..asked
    }
}

/// The research's session: typed and sent, the question runs six steps
/// while the memo is written, streams a cited answer, then asks to share
/// the memo.
pub fn session() -> SessionConfig<ResearchState, ResearchAction> {
    let mut script = opening();
    let closing = closing();
    script.extend(closing);
    SessionConfig::new(reducer, initial(), resting(), script, LOOP_AFTER_MS)
}
