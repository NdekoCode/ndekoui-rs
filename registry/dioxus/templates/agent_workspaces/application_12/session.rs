use ndekoui_dioxus::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::agent_run::{CallStatus, Timespan};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::words_of;

use super::data::{
    ANSWER, FAILING_RUN, FILES, HUNKS, PASSING_RUN, PanelTab, StepId, TASK, step_of,
};

/// Where the session stands, in the order it moves through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Idle,
    Working,
    Answering,
    Asking,
    Opening,
    Opened,
    Declined,
}

/// `Failing` and `Passing` are the two runs while their output still
/// streams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestRun {
    NoRun,
    Failing,
    Failed,
    Passing,
    Passed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageVersion {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepRun {
    pub id: StepId,
    /// Running or done.
    pub status: CallStatus,
    pub timespan: Timespan,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodingState {
    pub draft: String,
    pub task: Option<String>,
    pub follow_ups: Vec<String>,
    pub stage: Stage,
    pub steps: Vec<StepRun>,
    pub files_read: usize,
    pub hunks_started: usize,
    pub hunks_done: usize,
    pub test_run: TestRun,
    pub preview: PageVersion,
    pub tab: PanelTab,
    is_following_agent: bool,
    pub tokens: f64,
    pub cost_usd: f64,
    pub is_sheet_open: bool,
}

#[derive(Clone, Debug)]
pub enum CodingAction {
    Typed(String),
    Sent,
    StepStarted(StepId),
    StepDone(StepId),
    FileRead,
    HunkStarted,
    HunkDone,
    TestRun(TestRun),
    Previewed(PageVersion),
    Focused(PanelTab),
    TabPicked(PanelTab),
    Answering,
    Asked,
    Decided(Decision),
    Opened,
    Sheet(bool),
    Batch(Vec<CodingAction>),
}

type Step = SessionStep<CodingState, CodingAction>;

fn initial() -> CodingState {
    CodingState {
        draft: String::new(),
        task: None,
        follow_ups: Vec::new(),
        stage: Stage::Idle,
        steps: Vec::new(),
        files_read: 0,
        hunks_started: 0,
        hunks_done: 0,
        test_run: TestRun::NoRun,
        preview: PageVersion::Before,
        tab: PanelTab::Diff,
        is_following_agent: true,
        tokens: 0.0,
        cost_usd: 0.0,
        is_sheet_open: false,
    }
}

pub fn has_reached(stage: Stage, target: Stage) -> bool {
    stage >= target
}

pub fn is_over(stage: Stage) -> bool {
    let is_opened = stage == Stage::Opened;
    let is_declined = stage == Stage::Declined;
    is_opened || is_declined
}

/// A person who takes over while the task is being typed sends the whole
/// task, not the half that was typed.
fn task_of(draft: &str) -> String {
    let trimmed = draft.trim();
    let is_unfinished_demo = TASK.starts_with(trimmed);
    if is_unfinished_demo {
        return TASK.to_string();
    }
    trimmed.to_string()
}

/// What Send would post now: the task, then follow-ups once the run is
/// over. `None` while the agent works.
pub fn sendable_text_of(state: &CodingState) -> Option<String> {
    if state.task.is_none() {
        let task = task_of(&state.draft);
        return Some(task);
    }
    let text = state.draft.trim();
    let has_text = !text.is_empty();
    let is_finished = is_over(state.stage);
    let can_follow_up = is_finished && has_text;
    if can_follow_up {
        return Some(text.to_string());
    }
    None
}

fn sent(state: &CodingState) -> CodingState {
    let Some(text) = sendable_text_of(state) else {
        return state.clone();
    };
    let mut next = state.clone();
    next.draft = String::new();
    if state.task.is_none() {
        next.task = Some(text);
        next.stage = Stage::Working;
        return next;
    }
    next.follow_ups.push(text);
    next
}

fn step_started(state: &CodingState, id: StepId, now: f64) -> CodingState {
    let is_known = state.steps.iter().any(|run| run.id == id);
    if is_known {
        return state.clone();
    }
    let timespan = Timespan {
        started_at: Some(now),
        ended_at: None,
    };
    let run = StepRun {
        id,
        status: CallStatus::Running,
        timespan,
    };
    let mut next = state.clone();
    next.steps.push(run);
    next
}

fn is_running_step(run: &StepRun, id: StepId) -> bool {
    let is_same = run.id == id;
    let is_running = run.status == CallStatus::Running;
    is_same && is_running
}

fn ended(run: &StepRun, now: f64) -> StepRun {
    let timespan = Timespan {
        ended_at: Some(now),
        ..run.timespan
    };
    StepRun {
        status: CallStatus::Done,
        timespan,
        ..*run
    }
}

fn step_done(state: &CodingState, id: StepId, now: f64) -> CodingState {
    let was_running = state.steps.iter().any(|run| is_running_step(run, id));
    if !was_running {
        return state.clone();
    }
    let mut next = state.clone();
    for run in &mut next.steps {
        if run.id == id {
            *run = ended(run, now);
        }
    }
    let step = step_of(id);
    next.tokens += step.tokens;
    next.cost_usd += step.usd;
    next
}

fn file_read(state: &CodingState) -> CodingState {
    let read = state.files_read + 1;
    let files_read = read.min(FILES.len());
    CodingState {
        files_read,
        ..state.clone()
    }
}

fn hunk_started(state: &CodingState) -> CodingState {
    let is_writing = state.hunks_started > state.hunks_done;
    let is_complete = state.hunks_started >= HUNKS.len();
    if is_writing || is_complete {
        return state.clone();
    }
    let hunks_started = state.hunks_started + 1;
    CodingState {
        hunks_started,
        ..state.clone()
    }
}

/// The page after the fix exists once the tests pass, never before.
fn previewed(state: &CodingState, view: PageVersion) -> CodingState {
    let is_after = view == PageVersion::After;
    let has_passed = state.test_run == TestRun::Passed;
    let is_too_early = is_after && !has_passed;
    if is_too_early {
        return state.clone();
    }
    CodingState {
        preview: view,
        ..state.clone()
    }
}

/// The panel follows the agent from tab to tab until a person picks one
/// themselves.
fn focused(state: &CodingState, tab: PanelTab) -> CodingState {
    if !state.is_following_agent {
        return state.clone();
    }
    CodingState {
        tab,
        ..state.clone()
    }
}

fn staged(state: &CodingState, from: Stage, to: Stage) -> CodingState {
    if state.stage != from {
        return state.clone();
    }
    CodingState {
        stage: to,
        ..state.clone()
    }
}

fn decided(state: &CodingState, decision: Decision) -> CodingState {
    if decision == Decision::Approved {
        return staged(state, Stage::Asking, Stage::Opening);
    }
    staged(state, Stage::Asking, Stage::Declined)
}

fn applied_all(state: &CodingState, actions: &[CodingAction], now: f64) -> CodingState {
    let mut next = state.clone();
    for inner in actions {
        next = apply_at(&next, inner, now);
    }
    next
}

fn apply_at(state: &CodingState, action: &CodingAction, now: f64) -> CodingState {
    match action {
        CodingAction::Typed(text) => CodingState {
            draft: text.clone(),
            ..state.clone()
        },
        CodingAction::Sent => sent(state),
        CodingAction::StepStarted(id) => step_started(state, *id, now),
        CodingAction::StepDone(id) => step_done(state, *id, now),
        CodingAction::FileRead => file_read(state),
        CodingAction::HunkStarted => hunk_started(state),
        CodingAction::HunkDone => CodingState {
            hunks_done: state.hunks_started,
            ..state.clone()
        },
        CodingAction::TestRun(run) => CodingState {
            test_run: *run,
            ..state.clone()
        },
        CodingAction::Previewed(view) => previewed(state, *view),
        CodingAction::Focused(tab) => focused(state, *tab),
        CodingAction::TabPicked(tab) => CodingState {
            tab: *tab,
            is_following_agent: false,
            ..state.clone()
        },
        CodingAction::Answering => staged(state, Stage::Working, Stage::Answering),
        CodingAction::Asked => staged(state, Stage::Answering, Stage::Asking),
        CodingAction::Decided(decision) => decided(state, *decision),
        CodingAction::Opened => staged(state, Stage::Opening, Stage::Opened),
        CodingAction::Sheet(is_open) => CodingState {
            is_sheet_open: *is_open,
            ..state.clone()
        },
        CodingAction::Batch(actions) => applied_all(state, actions, now),
    }
}

fn reducer(state: &CodingState, action: &CodingAction) -> CodingState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn has_task(state: &CodingState) -> bool {
    state.task.is_some()
}

fn has_decided(state: &CodingState) -> bool {
    has_reached(state.stage, Stage::Opening)
}

pub const LINE_MS: u32 = 90;

pub const LOG_MS: u32 = 110;

pub const ANSWER_WORD_MS: u32 = 45;

/// A stream is given a little longer than its lines need, so its last line
/// lands before the next step.
const STREAM_MARGIN_MS: f64 = 200.0;

const KEY_MS: u64 = 34;

const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

pub const OPEN_MS: u64 = 1000;

const LOOP_AFTER_MS: f64 = 3400.0;

fn stream_ms_of(count: usize, step_ms: u32) -> f64 {
    let lines = count as f64;
    let stream_ms = lines * f64::from(step_ms);
    stream_ms + STREAM_MARGIN_MS
}

fn hunk_ms_of(index: usize) -> f64 {
    let line_count = HUNKS[index].lines.len();
    stream_ms_of(line_count, LINE_MS)
}

fn run_ms_of(line_count: usize) -> f64 {
    stream_ms_of(line_count, LOG_MS)
}

fn answer_ms() -> f64 {
    let words = words_of(ANSWER);
    stream_ms_of(words.len(), ANSWER_WORD_MS)
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, typed) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, start_after, KEY_MS);
        let action = CodingAction::Typed(typed);
        let step = SessionStep::new(after as f64, action).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn frame(after: f64, actions: Vec<CodingAction>) -> Step {
    SessionStep::new(after, CodingAction::Batch(actions))
}

fn started(id: StepId) -> CodingAction {
    CodingAction::StepStarted(id)
}

fn done(id: StepId) -> CodingAction {
    CodingAction::StepDone(id)
}

fn focus(tab: PanelTab) -> CodingAction {
    CodingAction::Focused(tab)
}

fn run(result: TestRun) -> CodingAction {
    CodingAction::TestRun(result)
}

fn sheet(after: f64, is_open: bool) -> Step {
    SessionStep::new(after, CodingAction::Sheet(is_open)).by(StepBy::Demo)
}

/// The test is written and seen to fail before a line of the fix: that is
/// what a reviewer wants to see first.
fn opening() -> Vec<Step> {
    let send = SessionStep::new(500.0, CodingAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_task);
    let failing_ms = run_ms_of(FAILING_RUN.len());
    let passing_ms = run_ms_of(PASSING_RUN.len());
    let mut steps = typing_steps(TASK, 1000);
    steps.extend([
        send,
        frame(500.0, vec![started(StepId::Read)]),
        frame(450.0, vec![CodingAction::FileRead]),
        frame(400.0, vec![CodingAction::FileRead]),
        frame(400.0, vec![CodingAction::FileRead]),
        frame(400.0, vec![CodingAction::FileRead]),
        frame(
            600.0,
            vec![
                done(StepId::Read),
                started(StepId::Reproduce),
                focus(PanelTab::Diff),
                CodingAction::HunkStarted,
            ],
        ),
        sheet(300.0, true),
        frame(hunk_ms_of(0), vec![CodingAction::HunkDone]),
        frame(400.0, vec![focus(PanelTab::Tests), run(TestRun::Failing)]),
        frame(
            failing_ms,
            vec![
                run(TestRun::Failed),
                done(StepId::Reproduce),
                started(StepId::Edit),
            ],
        ),
        frame(
            1100.0,
            vec![focus(PanelTab::Diff), CodingAction::HunkStarted],
        ),
        frame(
            hunk_ms_of(1),
            vec![CodingAction::HunkDone, CodingAction::HunkStarted],
        ),
        frame(
            hunk_ms_of(2),
            vec![
                CodingAction::HunkDone,
                done(StepId::Edit),
                started(StepId::Verify),
            ],
        ),
        frame(800.0, vec![focus(PanelTab::Tests), run(TestRun::Passing)]),
        frame(
            passing_ms,
            vec![
                run(TestRun::Passed),
                done(StepId::Verify),
                started(StepId::Preview),
            ],
        ),
        frame(1600.0, vec![focus(PanelTab::Preview)]),
        frame(1100.0, vec![CodingAction::Previewed(PageVersion::After)]),
        frame(1300.0, vec![done(StepId::Preview)]),
        sheet(600.0, false),
        frame(400.0, vec![CodingAction::Answering]),
        frame(answer_ms(), vec![CodingAction::Asked]),
    ]);
    steps
}

fn closing() -> Vec<Step> {
    let allow = SessionStep::new(
        DEMO_DECIDES_AFTER_MS,
        CodingAction::Decided(Decision::Approved),
    )
    .by(StepBy::Person)
    .press("allow")
    .answered_when(has_decided);
    let open_after = OPEN_MS as f64;
    vec![allow, SessionStep::new(open_after, CodingAction::Opened)]
}

/// Under reduced motion the work is done, the tests show green and the
/// pull request waits for an answer.
fn resting() -> CodingState {
    let asked = resting_of(initial(), &opening(), apply_at);
    CodingState {
        tab: PanelTab::Tests,
        is_sheet_open: false,
        ..asked
    }
}

/// The coding session: a bug is described, the agent reads, proves it with
/// a failing test, fixes it, then asks before it opens a pull request.
pub fn session() -> SessionConfig<CodingState, CodingAction> {
    let mut script = opening();
    script.extend(closing());
    SessionConfig::new(reducer, initial(), resting(), script, LOOP_AFTER_MS)
}
