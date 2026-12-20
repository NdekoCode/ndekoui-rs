use std::sync::OnceLock;

use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::words_of;

use super::data::{
    AgentId, Attachment, DEMO_SUGGESTION, Day, EMPTY_PROMPT_HINT, FULL_HINT, MAX_ATTACHMENTS,
    ModeId, ModelId, PastSession, RUNS, RUNS_SHOWN, RunSeed, RunStatus, STARTING_AGENT,
    TITLE_WORDS, WAITING_RUN, demo_attachment, sessions,
};

/// A place in the field of glyphs, as a share of its width and of its
/// height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    None,
    Empty,
    Full,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub id: String,
    pub agent_id: AgentId,
    pub title: String,
    pub status: RunStatus,
    pub started_at: f64,
    pub ended_at: Option<f64>,
    pub cost_usd: f64,
    pub request: Option<String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartState {
    pub draft: String,
    pub attachments: Vec<Attachment>,
    pub model: ModelId,
    pub mode: ModeId,
    pub runs: Vec<Run>,
    pub sessions: Vec<PastSession>,
    pub sent_count: u32,
    pub hint: Hint,
    pub refusals: u32,
    pub spoken: String,
    pub demo_lens: Option<Point>,
    pub demo_ripples: u32,
    pub is_sidebar_open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StartAction {
    Typed(String),
    Picked(String),
    Attached(Vec<Attachment>),
    Detached(String),
    ModelSet(ModelId),
    ModeSet(ModeId),
    Sent,
    RunStarted(String),
    RunFinished(String),
    Decided(String, Decision),
    Lens(Option<Point>),
    Rippled,
    Sidebar(bool),
}

type Step = SessionStep<StartState, StartAction>;

const MINUTE_MS: f64 = 60_000.0;

/// When the page loaded: the runs' clocks are set from it.
fn loaded_at() -> f64 {
    static LOADED_AT: OnceLock<f64> = OnceLock::new();
    *LOADED_AT.get_or_init(now_ms)
}

fn since(minutes: f64) -> f64 {
    let elapsed = minutes * MINUTE_MS;
    loaded_at() - elapsed
}

fn run_of(seed: &RunSeed) -> Run {
    let ended_at = seed.ended_minutes_ago.map(since);
    Run {
        id: seed.id.to_string(),
        agent_id: seed.agent_id,
        title: seed.title.to_string(),
        status: seed.status,
        started_at: since(seed.started_minutes_ago),
        ended_at,
        cost_usd: seed.cost_usd,
        request: seed.request.map(String::from),
        note: seed.failure.map(String::from),
    }
}

fn initial() -> StartState {
    let runs = RUNS.iter().map(run_of);
    StartState {
        draft: String::new(),
        attachments: Vec::new(),
        model: ModelId::ClaudeSonnet,
        mode: ModeId::Ask,
        runs: runs.collect(),
        sessions: sessions(),
        sent_count: 0,
        hint: Hint::None,
        refusals: 0,
        spoken: String::new(),
        demo_lens: None,
        demo_ripples: 0,
        is_sidebar_open: false,
    }
}

pub fn sent_run_id_of(count: u32) -> String {
    format!("sent-{count}")
}

fn refused(state: &StartState, hint: Hint, spoken: &str) -> StartState {
    let refusals = state.refusals + 1;
    StartState {
        hint,
        refusals,
        spoken: spoken.to_string(),
        ..state.clone()
    }
}

fn attached(state: &StartState, added: &[Attachment]) -> StartState {
    let room = MAX_ATTACHMENTS.saturating_sub(state.attachments.len());
    let accepted = added.iter().take(room).cloned();
    let mut attachments = state.attachments.clone();
    attachments.extend(accepted);
    let has_overflow = added.len() > room;
    if has_overflow {
        let with_files = StartState {
            attachments,
            ..state.clone()
        };
        return refused(&with_files, Hint::Full, FULL_HINT);
    }
    StartState {
        attachments,
        hint: Hint::None,
        ..state.clone()
    }
}

fn detached(state: &StartState, id: &str) -> StartState {
    let kept = state.attachments.iter().filter(|file| file.id != id);
    let attachments = kept.cloned().collect();
    StartState {
        attachments,
        hint: Hint::None,
        ..state.clone()
    }
}

fn short_title_of(text: &str) -> String {
    let words = words_of(text);
    let kept: Vec<String> = words.into_iter().take(TITLE_WORDS).collect();
    kept.join(" ")
}

/// A sent prompt becomes the newest run and the newest session. The list
/// of runs keeps to the latest ones.
fn sent(state: &StartState, now: f64) -> StartState {
    let text = state.draft.trim();
    if text.is_empty() {
        return refused(state, Hint::Empty, EMPTY_PROMPT_HINT);
    }
    let sent_count = state.sent_count + 1;
    let id = sent_run_id_of(sent_count);
    let title = short_title_of(text);
    let run = Run {
        id: id.clone(),
        agent_id: STARTING_AGENT,
        title: text.to_string(),
        status: RunStatus::Queued,
        started_at: now,
        ended_at: None,
        cost_usd: 0.0,
        request: None,
        note: None,
    };
    let session = PastSession {
        id,
        day: Day::Today,
        title: title.clone(),
        prompt: text.to_string(),
    };
    let older_runs = state.runs.iter().cloned();
    let runs = std::iter::once(run).chain(older_runs);
    let latest_runs = runs.take(RUNS_SHOWN).collect();
    let older_sessions = state.sessions.iter().cloned();
    let all_sessions = std::iter::once(session).chain(older_sessions);
    let spoken = format!("Session started: {title}");
    StartState {
        draft: String::new(),
        attachments: Vec::new(),
        runs: latest_runs,
        sessions: all_sessions.collect(),
        sent_count,
        hint: Hint::None,
        spoken,
        ..state.clone()
    }
}

fn is_target(run: &Run, id: &str, from: RunStatus) -> bool {
    let is_run = run.id == id;
    let is_from = run.status == from;
    is_run && is_from
}

fn patched_run(
    state: &StartState,
    id: &str,
    from: RunStatus,
    change: impl Fn(&Run) -> Run,
) -> StartState {
    let mut runs = state.runs.clone();
    for run in &mut runs {
        if is_target(run, id, from) {
            *run = change(run);
        }
    }
    StartState {
        runs,
        ..state.clone()
    }
}

/// A run that starts again forgets when it stopped, so its clock counts on
/// from its first start.
fn run_started(state: &StartState, id: &str) -> StartState {
    patched_run(state, id, RunStatus::Queued, |run| Run {
        status: RunStatus::Running,
        ended_at: None,
        ..run.clone()
    })
}

const DEMO_RUN_USD: f64 = 0.094;

fn finished_run(run: &Run, now: f64) -> Run {
    let cost_usd = run.cost_usd + DEMO_RUN_USD;
    Run {
        status: RunStatus::Done,
        ended_at: Some(now),
        cost_usd,
        ..run.clone()
    }
}

fn run_finished(state: &StartState, id: &str, now: f64) -> StartState {
    patched_run(state, id, RunStatus::Running, |run| finished_run(run, now))
}

fn decided(state: &StartState, id: &str, decision: Decision, now: f64) -> StartState {
    if decision == Decision::Approved {
        let allowed = patched_run(state, id, RunStatus::Waiting, |run| Run {
            status: RunStatus::Queued,
            note: Some("Allowed by you".to_string()),
            ..run.clone()
        });
        return StartState {
            spoken: "Allowed. The run starts again".to_string(),
            ..allowed
        };
    }
    let stopped = patched_run(state, id, RunStatus::Waiting, |run| Run {
        status: RunStatus::Done,
        ended_at: Some(now),
        note: Some("Denied by you, nothing was run".to_string()),
        ..run.clone()
    });
    StartState {
        spoken: "Denied. Nothing was run".to_string(),
        ..stopped
    }
}

fn rippled(state: &StartState) -> StartState {
    let demo_ripples = state.demo_ripples + 1;
    StartState {
        demo_ripples,
        ..state.clone()
    }
}

fn apply_at(state: &StartState, action: &StartAction, now: f64) -> StartState {
    match action {
        StartAction::Typed(text) => StartState {
            draft: text.clone(),
            hint: Hint::None,
            ..state.clone()
        },
        StartAction::Picked(prompt) => StartState {
            draft: prompt.clone(),
            hint: Hint::None,
            ..state.clone()
        },
        StartAction::Attached(attachments) => attached(state, attachments),
        StartAction::Detached(id) => detached(state, id),
        StartAction::ModelSet(model) => StartState {
            model: *model,
            ..state.clone()
        },
        StartAction::ModeSet(mode) => StartState {
            mode: *mode,
            ..state.clone()
        },
        StartAction::Sent => sent(state, now),
        StartAction::RunStarted(id) => run_started(state, id),
        StartAction::RunFinished(id) => run_finished(state, id, now),
        StartAction::Decided(id, decision) => decided(state, id, *decision, now),
        StartAction::Lens(point) => StartState {
            demo_lens: *point,
            ..state.clone()
        },
        StartAction::Rippled => rippled(state),
        StartAction::Sidebar(is_open) => StartState {
            is_sidebar_open: *is_open,
            ..state.clone()
        },
    }
}

fn reducer(state: &StartState, action: &StartAction) -> StartState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn has_sent(state: &StartState) -> bool {
    state.sent_count > 0
}

fn has_decided(state: &StartState) -> bool {
    let run = state
        .runs
        .iter()
        .find(|candidate| candidate.id == WAITING_RUN);
    let Some(run) = run else {
        return true;
    };
    run.status != RunStatus::Waiting
}

pub const START_MS: u64 = 800;

pub const RUN_MS: u64 = 3000;

const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3200.0;

fn lens(after: f64, point: Option<Point>) -> Step {
    let action = StartAction::Lens(point);
    SessionStep::new(after, action).by(StepBy::Demo)
}

fn ripple(after: f64) -> Step {
    SessionStep::new(after, StartAction::Rippled).by(StepBy::Demo)
}

/// The press of `DEMO_SUGGESTION`'s card: `suggestion-` and its id.
const DEMO_SUGGESTION_PRESS: &str = "suggestion-invoices";

fn point(x: f64, y: f64) -> Option<Point> {
    Some(Point { x, y })
}

/// The lens glides the way a pointer would before a person touches
/// anything, then the prompt is filled in.
fn opening() -> Vec<Step> {
    let picked = StartAction::Picked(DEMO_SUGGESTION.prompt.to_string());
    let attached = StartAction::Attached(vec![demo_attachment()]);
    vec![
        lens(900.0, point(0.18, 0.1)),
        lens(1200.0, point(0.84, 0.13)),
        lens(1300.0, point(0.9, 0.56)),
        ripple(800.0),
        lens(1100.0, point(0.5, 0.5)),
        SessionStep::new(900.0, picked)
            .by(StepBy::Demo)
            .press(DEMO_SUGGESTION_PRESS),
        SessionStep::new(1000.0, attached)
            .by(StepBy::Demo)
            .press("attach"),
        SessionStep::new(1000.0, StartAction::ModeSet(ModeId::Plan)).by(StepBy::Demo),
        SessionStep::new(900.0, StartAction::ModelSet(ModelId::ClaudeOpus)).by(StepBy::Demo),
        lens(800.0, point(0.1, 0.74)),
    ]
}

fn closing() -> Vec<Step> {
    let first_sent_run = sent_run_id_of(1);
    let start_ms = START_MS as f64;
    let decision = StartAction::Decided(WAITING_RUN.to_string(), Decision::Approved);
    vec![
        SessionStep::new(1500.0, StartAction::Sent)
            .by(StepBy::Person)
            .press("send")
            .answered_when(has_sent),
        SessionStep::new(start_ms, StartAction::RunStarted(first_sent_run.clone())),
        SessionStep::new(DEMO_DECIDES_AFTER_MS, decision)
            .by(StepBy::Person)
            .press("allow")
            .answered_when(has_decided),
        SessionStep::new(start_ms, StartAction::RunStarted(WAITING_RUN.to_string())),
        ripple(700.0),
        SessionStep::new(2200.0, StartAction::RunFinished(first_sent_run)),
        lens(900.0, None),
    ]
}

/// Where the lens rests when nothing plays: high on the right, in the
/// margin beside the title on a wide page.
const RESTING_LENS: Point = Point { x: 0.82, y: 0.12 };

/// Under reduced motion the prompt is filled in and ready to send, and one
/// run waits for an answer.
fn resting() -> StartState {
    let filled = resting_of(initial(), &opening(), apply_at);
    StartState {
        demo_lens: Some(RESTING_LENS),
        ..filled
    }
}

pub fn session() -> SessionConfig<StartState, StartAction> {
    let mut script = opening();
    script.extend(closing());
    SessionConfig::new(reducer, initial(), resting(), script, LOOP_AFTER_MS)
}
