use ndekoui_dioxus::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::words_of;

use super::data::{
    ANSWER_USD, Attachment, DEMO_EFFORT, DEMO_SKILL, DEMO_TOOLS, Effort, FOLLOW_UP, LIVE_ID,
    MAX_ATTACHMENTS, MAX_QUEUED, NEW_ID, QUESTION, STARTING_EFFORT, SeedId, SkillId, StepId,
    THOUGHT, THOUGHT_USD, ToolId, demo_file, demo_photo, effort_rate_of, seed_of, step_seed_of,
};

/// Where a turn of the agent stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnStage {
    Thinking,
    Working,
    Asking,
    Answering,
    Done,
    Declined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Running,
    Waiting,
    Done,
    Skipped,
}

/// A step of a turn, running, waiting or over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepRun {
    pub id: StepId,
    pub status: StepStatus,
    pub started_at: f64,
    pub ended_at: Option<f64>,
}

/// A message a person sent and what the agent did with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub id: usize,
    pub seed_id: SeedId,
    pub text: String,
    pub attachments: Vec<Attachment>,
    pub tool_ids: Vec<ToolId>,
    pub skill_ids: Vec<SkillId>,
    pub effort: Effort,
    pub stage: TurnStage,
    pub steps: Vec<StepRun>,
    pub decision: Option<Decision>,
    pub started_at: f64,
    pub thought_ended_at: Option<f64>,
}

/// What a message carries when it leaves the composer: settings change
/// after it, so it keeps its own copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Outgoing {
    pub id: usize,
    pub text: String,
    pub attachments: Vec<Attachment>,
    pub tool_ids: Vec<ToolId>,
    pub skill_ids: Vec<SkillId>,
    pub effort: Effort,
}

/// Why the composer refused what was asked of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    None,
    Attachments,
    Queue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceState {
    pub active_id: &'static str,
    pub draft: String,
    pub attachments: Vec<Attachment>,
    pub tool_ids: Vec<ToolId>,
    pub skill_ids: Vec<SkillId>,
    pub effort: Effort,
    pub queue: Vec<Outgoing>,
    pub turns: Vec<Turn>,
    pub new_lines: Vec<String>,
    pub sent_count: usize,
    pub hint: Hint,
    pub refusals: u32,
    pub cost_usd: f64,
    pub is_sidebar_open: bool,
    pub search: String,
}

#[derive(Clone, Debug)]
pub enum WorkspaceAction {
    Typed(String),
    Attached(Vec<Attachment>),
    Detached(String),
    ToolToggled(ToolId),
    SkillToggled(SkillId),
    EffortSet(Effort),
    Sent,
    QueueRemoved(usize),
    ThoughtDone(usize),
    StepStarted(usize, StepId),
    StepDone(usize, StepId),
    Asked(usize),
    Decided(Decision),
    Answering(usize),
    Answered(usize),
    Sidebar(bool),
    Searched(String),
    SessionOpened(&'static str),
    NewSession,
    Batch(Vec<WorkspaceAction>),
}

type Step = SessionStep<WorkspaceState, WorkspaceAction>;

fn initial() -> WorkspaceState {
    WorkspaceState {
        active_id: LIVE_ID,
        draft: String::new(),
        attachments: Vec::new(),
        tool_ids: Vec::new(),
        skill_ids: Vec::new(),
        effort: STARTING_EFFORT,
        queue: Vec::new(),
        turns: Vec::new(),
        new_lines: Vec::new(),
        sent_count: 0,
        hint: Hint::None,
        refusals: 0,
        cost_usd: 0.0,
        is_sidebar_open: false,
        search: String::new(),
    }
}

/// Whether the agent still works on a turn.
pub fn is_turn_busy(turn: Option<&Turn>) -> bool {
    let Some(turn) = turn else {
        return false;
    };
    matches!(
        turn.stage,
        TurnStage::Thinking | TurnStage::Working | TurnStage::Asking | TurnStage::Answering
    )
}

pub fn is_busy(state: &WorkspaceState) -> bool {
    let last = state.turns.last();
    is_turn_busy(last)
}

/// Only the live session and a new one take messages.
pub fn is_read_only(state: &WorkspaceState) -> bool {
    let is_live = state.active_id == LIVE_ID;
    let is_new = state.active_id == NEW_ID;
    let is_writable = is_live || is_new;
    !is_writable
}

/// What Send would post now. A person who takes over halfway through the
/// first question sends the whole question, not the half that was typed.
/// None when there is nothing to send.
pub fn sendable_text_of(state: &WorkspaceState) -> Option<String> {
    if is_read_only(state) {
        return None;
    }
    let trimmed = state.draft.trim();
    if trimmed.is_empty() {
        return None;
    }
    let is_first = state.turns.is_empty();
    let is_live = state.active_id == LIVE_ID;
    let is_first_live = is_first && is_live;
    let is_unfinished_demo = QUESTION.starts_with(trimmed);
    if is_first_live && is_unfinished_demo {
        return Some(QUESTION.to_string());
    }
    Some(trimmed.to_string())
}

fn seed_id_for(turns: &[Turn], text: &str) -> SeedId {
    if turns.is_empty() {
        return SeedId::Unpaid;
    }
    let trimmed = text.trim();
    let typed = trimmed.to_lowercase();
    let follow_up = FOLLOW_UP.to_lowercase();
    let is_follow_up = typed == follow_up;
    let has_shared = turns.iter().any(|turn| turn.seed_id == SeedId::Share);
    if is_follow_up && !has_shared {
        return SeedId::Share;
    }
    SeedId::Canned
}

fn opening_stage_of(seed_id: SeedId) -> TurnStage {
    let seed = seed_of(seed_id);
    if seed.thought.is_some() {
        return TurnStage::Thinking;
    }
    if !seed.steps.is_empty() {
        return TurnStage::Working;
    }
    TurnStage::Done
}

fn start_turn(state: WorkspaceState, outgoing: Outgoing, now: f64) -> WorkspaceState {
    let seed_id = seed_id_for(&state.turns, &outgoing.text);
    let stage = opening_stage_of(seed_id);
    let turn = Turn {
        id: state.turns.len() + 1,
        seed_id,
        text: outgoing.text,
        attachments: outgoing.attachments,
        tool_ids: outgoing.tool_ids,
        skill_ids: outgoing.skill_ids,
        effort: outgoing.effort,
        stage,
        steps: Vec::new(),
        decision: None,
        started_at: now,
        thought_ended_at: None,
    };
    let mut next = state;
    next.turns.push(turn);
    next
}

/// A turn that ends hands the floor to the first message that waited for
/// it.
fn drain_queue(state: WorkspaceState, now: f64) -> WorkspaceState {
    let mut next = state;
    loop {
        let has_waiting = !next.queue.is_empty();
        let is_free = !is_busy(&next);
        let can_start = has_waiting && is_free;
        if !can_start {
            return next;
        }
        let head = next.queue.remove(0);
        next = start_turn(next, head, now);
    }
}

fn refused(state: &WorkspaceState, hint: Hint) -> WorkspaceState {
    WorkspaceState {
        hint,
        refusals: state.refusals + 1,
        ..state.clone()
    }
}

fn outgoing_of(state: &WorkspaceState, text: String) -> Outgoing {
    Outgoing {
        id: state.sent_count + 1,
        text,
        attachments: state.attachments.clone(),
        tool_ids: state.tool_ids.clone(),
        skill_ids: state.skill_ids.clone(),
        effort: state.effort,
    }
}

fn cleared(state: &WorkspaceState) -> WorkspaceState {
    WorkspaceState {
        draft: String::new(),
        attachments: Vec::new(),
        hint: Hint::None,
        sent_count: state.sent_count + 1,
        ..state.clone()
    }
}

fn sent(state: &WorkspaceState, now: f64) -> WorkspaceState {
    let Some(text) = sendable_text_of(state) else {
        return state.clone();
    };
    if state.active_id == NEW_ID {
        let mut next = cleared(state);
        next.new_lines.push(text);
        return next;
    }
    let outgoing = outgoing_of(state, text);
    if !is_busy(state) {
        let next = cleared(state);
        return start_turn(next, outgoing, now);
    }
    if state.queue.len() >= MAX_QUEUED {
        return refused(state, Hint::Queue);
    }
    let mut next = cleared(state);
    next.queue.push(outgoing);
    next
}

fn attached(state: &WorkspaceState, added: &[Attachment]) -> WorkspaceState {
    let room = MAX_ATTACHMENTS.saturating_sub(state.attachments.len());
    let kept = added.len().min(room);
    let accepted = &added[..kept];
    let mut next = state.clone();
    next.attachments.extend_from_slice(accepted);
    let has_overflow = added.len() > room;
    if has_overflow {
        return refused(&next, Hint::Attachments);
    }
    next.hint = Hint::None;
    next
}

fn detached(state: &WorkspaceState, id: &str) -> WorkspaceState {
    let mut next = state.clone();
    next.attachments.retain(|file| file.id != id);
    next.hint = Hint::None;
    next
}

fn queue_removed(state: &WorkspaceState, id: usize) -> WorkspaceState {
    let mut next = state.clone();
    next.queue.retain(|item| item.id != id);
    next.hint = Hint::None;
    next
}

fn toggled<T: Copy + PartialEq>(ids: &[T], id: T) -> Vec<T> {
    let is_on = ids.contains(&id);
    if is_on {
        let mut kept = ids.to_vec();
        kept.retain(|candidate| *candidate != id);
        return kept;
    }
    let mut next = ids.to_vec();
    next.push(id);
    next
}

fn patched_turn(
    state: &WorkspaceState,
    index: usize,
    change: impl FnOnce(&Turn) -> Turn,
) -> WorkspaceState {
    let Some(turn) = state.turns.get(index) else {
        return state.clone();
    };
    let changed = change(turn);
    let mut next = state.clone();
    next.turns[index] = changed;
    next
}

fn patched_steps(turn: &Turn, id: StepId, change: impl Fn(&StepRun) -> StepRun) -> Vec<StepRun> {
    let mut steps = turn.steps.clone();
    for run in &mut steps {
        if run.id == id {
            *run = change(run);
        }
    }
    steps
}

fn step_of(turn: &Turn, id: StepId) -> Option<&StepRun> {
    turn.steps.iter().find(|run| run.id == id)
}

fn is_step_running(turn: &Turn, id: StepId) -> bool {
    let run = step_of(turn, id);
    run.is_some_and(|run| run.status == StepStatus::Running)
}

/// The turn at `index` when it is at `stage`.
fn turn_in(state: &WorkspaceState, index: usize, stage: TurnStage) -> Option<&Turn> {
    let turn = state.turns.get(index)?;
    let is_at_stage = turn.stage == stage;
    is_at_stage.then_some(turn)
}

fn cost_of(usd: f64, effort: Effort) -> f64 {
    usd * effort_rate_of(effort)
}

fn with_cost(state: WorkspaceState, usd: f64) -> WorkspaceState {
    let cost_usd = state.cost_usd + usd;
    WorkspaceState { cost_usd, ..state }
}

fn staged(turn: &Turn, stage: TurnStage) -> Turn {
    Turn {
        stage,
        ..turn.clone()
    }
}

fn thought_done(state: &WorkspaceState, index: usize, now: f64) -> WorkspaceState {
    let Some(turn) = turn_in(state, index, TurnStage::Thinking) else {
        return state.clone();
    };
    let cost = cost_of(THOUGHT_USD, turn.effort);
    let moved = patched_turn(state, index, |current| Turn {
        stage: TurnStage::Working,
        thought_ended_at: Some(now),
        ..current.clone()
    });
    with_cost(moved, cost)
}

fn step_started(state: &WorkspaceState, index: usize, id: StepId, now: f64) -> WorkspaceState {
    let Some(turn) = turn_in(state, index, TurnStage::Working) else {
        return state.clone();
    };
    let seed = seed_of(turn.seed_id);
    let belongs = seed.steps.iter().any(|step| step.id == id);
    let is_known = step_of(turn, id).is_some();
    let is_new_step = belongs && !is_known;
    if !is_new_step {
        return state.clone();
    }
    let run = StepRun {
        id,
        status: StepStatus::Running,
        started_at: now,
        ended_at: None,
    };
    patched_turn(state, index, |current| {
        let mut next = current.clone();
        next.steps.push(run);
        next
    })
}

fn step_done(state: &WorkspaceState, index: usize, id: StepId, now: f64) -> WorkspaceState {
    let Some(turn) = state.turns.get(index) else {
        return state.clone();
    };
    let is_working = turn.stage == TurnStage::Working;
    let is_answering = turn.stage == TurnStage::Answering;
    let is_live = is_working || is_answering;
    let is_running = is_step_running(turn, id);
    let can_finish = is_live && is_running;
    if !can_finish {
        return state.clone();
    }
    let seed = step_seed_of(id);
    let cost = cost_of(seed.usd, turn.effort);
    let moved = patched_turn(state, index, |current| {
        let steps = patched_steps(current, id, |run| StepRun {
            status: StepStatus::Done,
            ended_at: Some(now),
            ..*run
        });
        Turn {
            steps,
            ..current.clone()
        }
    });
    with_cost(moved, cost)
}

fn asked(state: &WorkspaceState, index: usize) -> WorkspaceState {
    let Some(turn) = turn_in(state, index, TurnStage::Working) else {
        return state.clone();
    };
    if !is_step_running(turn, StepId::Reminders) {
        return state.clone();
    }
    patched_turn(state, index, |current| {
        let steps = patched_steps(current, StepId::Reminders, |run| StepRun {
            status: StepStatus::Waiting,
            ..*run
        });
        Turn {
            stage: TurnStage::Asking,
            steps,
            ..current.clone()
        }
    })
}

fn asking_index_of(state: &WorkspaceState) -> Option<usize> {
    let mut turns = state.turns.iter();
    turns.position(|turn| turn.stage == TurnStage::Asking)
}

fn decided(state: &WorkspaceState, decision: Decision, now: f64) -> WorkspaceState {
    let Some(index) = asking_index_of(state) else {
        return state.clone();
    };
    if decision == Decision::Approved {
        return patched_turn(state, index, |current| {
            let steps = patched_steps(current, StepId::Reminders, |run| StepRun {
                status: StepStatus::Running,
                ..*run
            });
            Turn {
                stage: TurnStage::Working,
                decision: Some(decision),
                steps,
                ..current.clone()
            }
        });
    }
    let declined = patched_turn(state, index, |current| {
        let steps = patched_steps(current, StepId::Reminders, |run| StepRun {
            status: StepStatus::Skipped,
            ended_at: Some(now),
            ..*run
        });
        Turn {
            stage: TurnStage::Declined,
            decision: Some(decision),
            steps,
            ..current.clone()
        }
    });
    drain_queue(declined, now)
}

fn answering(state: &WorkspaceState, index: usize) -> WorkspaceState {
    if turn_in(state, index, TurnStage::Working).is_none() {
        return state.clone();
    }
    patched_turn(state, index, |current| {
        staged(current, TurnStage::Answering)
    })
}

fn answered(state: &WorkspaceState, index: usize, now: f64) -> WorkspaceState {
    let Some(turn) = turn_in(state, index, TurnStage::Answering) else {
        return state.clone();
    };
    let cost = cost_of(ANSWER_USD, turn.effort);
    let moved = patched_turn(state, index, |current| staged(current, TurnStage::Done));
    let paid = with_cost(moved, cost);
    drain_queue(paid, now)
}

/// A new session reuses the live one while nothing was sent in it.
fn new_session_target(state: &WorkspaceState) -> &'static str {
    if state.turns.is_empty() {
        return LIVE_ID;
    }
    NEW_ID
}

fn session_opened(state: &WorkspaceState, id: &'static str) -> WorkspaceState {
    WorkspaceState {
        active_id: id,
        is_sidebar_open: false,
        ..state.clone()
    }
}

fn applied_all(state: &WorkspaceState, actions: &[WorkspaceAction], now: f64) -> WorkspaceState {
    let mut next = state.clone();
    for inner in actions {
        next = apply_at(&next, inner, now);
    }
    next
}

fn apply_at(state: &WorkspaceState, action: &WorkspaceAction, now: f64) -> WorkspaceState {
    match action {
        WorkspaceAction::Typed(text) => WorkspaceState {
            draft: text.clone(),
            hint: Hint::None,
            ..state.clone()
        },
        WorkspaceAction::Attached(added) => attached(state, added),
        WorkspaceAction::Detached(id) => detached(state, id),
        WorkspaceAction::ToolToggled(id) => WorkspaceState {
            tool_ids: toggled(&state.tool_ids, *id),
            ..state.clone()
        },
        WorkspaceAction::SkillToggled(id) => WorkspaceState {
            skill_ids: toggled(&state.skill_ids, *id),
            ..state.clone()
        },
        WorkspaceAction::EffortSet(effort) => WorkspaceState {
            effort: *effort,
            ..state.clone()
        },
        WorkspaceAction::Sent => sent(state, now),
        WorkspaceAction::QueueRemoved(id) => queue_removed(state, *id),
        WorkspaceAction::ThoughtDone(index) => thought_done(state, *index, now),
        WorkspaceAction::StepStarted(index, id) => step_started(state, *index, *id, now),
        WorkspaceAction::StepDone(index, id) => step_done(state, *index, *id, now),
        WorkspaceAction::Asked(index) => asked(state, *index),
        WorkspaceAction::Decided(decision) => decided(state, *decision, now),
        WorkspaceAction::Answering(index) => answering(state, *index),
        WorkspaceAction::Answered(index) => answered(state, *index, now),
        WorkspaceAction::Sidebar(is_open) => WorkspaceState {
            is_sidebar_open: *is_open,
            ..state.clone()
        },
        WorkspaceAction::Searched(text) => WorkspaceState {
            search: text.clone(),
            ..state.clone()
        },
        WorkspaceAction::SessionOpened(id) => session_opened(state, id),
        WorkspaceAction::NewSession => {
            let target = new_session_target(state);
            session_opened(state, target)
        }
        WorkspaceAction::Batch(actions) => applied_all(state, actions, now),
    }
}

fn reducer(state: &WorkspaceState, action: &WorkspaceAction) -> WorkspaceState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn has_started(state: &WorkspaceState) -> bool {
    !state.turns.is_empty()
}

fn has_decided(state: &WorkspaceState) -> bool {
    asking_index_of(state).is_none()
}

pub const WORD_MS: u32 = 55;

pub const ANSWER_WORD_MS: u32 = 45;

/// A stream is given a little longer than its words need, so its last
/// word lands before the next step.
const STREAM_MARGIN_MS: f64 = 200.0;

const KEY_MS: u64 = 40;

const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3600.0;

fn stream_ms_of(text: &str, word_ms: u32) -> f64 {
    let words = words_of(text);
    let count = words.len() as f64;
    let stream_ms = count * f64::from(word_ms);
    stream_ms + STREAM_MARGIN_MS
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, typed) in prefixes.into_iter().enumerate() {
        let delay = key_delay_of(index, start_after, KEY_MS);
        let after = delay as f64;
        let step = SessionStep::new(after, WorkspaceAction::Typed(typed)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn frame(after: f64, actions: Vec<WorkspaceAction>) -> Step {
    SessionStep::new(after, WorkspaceAction::Batch(actions))
}

fn started(turn: usize, id: StepId) -> WorkspaceAction {
    WorkspaceAction::StepStarted(turn, id)
}

fn done(turn: usize, id: StepId) -> WorkspaceAction {
    WorkspaceAction::StepDone(turn, id)
}

fn demo_step(after: f64, action: WorkspaceAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

/// The demonstration switches the tools on one after the other; the menu
/// shows pressed for the first.
fn tool_steps() -> Vec<Step> {
    let mut steps = Vec::new();
    for (index, id) in DEMO_TOOLS.into_iter().enumerate() {
        let delay = key_delay_of(index, 800, 450);
        let after = delay as f64;
        let step = demo_step(after, WorkspaceAction::ToolToggled(id));
        if index == 0 {
            steps.push(step.press("tools"));
            continue;
        }
        steps.push(step);
    }
    steps
}

fn effort_drag() -> Vec<Step> {
    vec![
        demo_step(800.0, WorkspaceAction::EffortSet(4)).press("effort"),
        demo_step(260.0, WorkspaceAction::EffortSet(5)),
        demo_step(700.0, WorkspaceAction::EffortSet(DEMO_EFFORT)),
    ]
}

fn opening() -> Vec<Step> {
    let photo = WorkspaceAction::Attached(vec![demo_photo()]);
    let file = WorkspaceAction::Attached(vec![demo_file()]);
    let send = SessionStep::new(900.0, WorkspaceAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_started);
    let thought_ms = stream_ms_of(THOUGHT, WORD_MS);
    let mut steps = typing_steps(QUESTION, 900);
    steps.push(demo_step(700.0, photo).press("attach"));
    steps.push(demo_step(900.0, file).press("attach"));
    steps.extend(tool_steps());
    steps.push(demo_step(500.0, WorkspaceAction::SkillToggled(DEMO_SKILL)));
    steps.extend(effort_drag());
    steps.push(send);
    steps.push(frame(
        thought_ms,
        vec![
            WorkspaceAction::ThoughtDone(0),
            started(0, StepId::Invoices),
        ],
    ));
    steps.push(frame(
        1100.0,
        vec![done(0, StepId::Invoices), started(0, StepId::Match)],
    ));
    steps.extend(typing_steps(FOLLOW_UP, 500));
    steps.push(demo_step(600.0, WorkspaceAction::Sent).press("send"));
    steps.push(frame(
        500.0,
        vec![done(0, StepId::Match), started(0, StepId::Contacts)],
    ));
    steps.push(frame(
        1000.0,
        vec![
            done(0, StepId::Contacts),
            started(0, StepId::Reminders),
            WorkspaceAction::Asked(0),
        ],
    ));
    steps
}

fn closing() -> Vec<Step> {
    let allow = SessionStep::new(
        DEMO_DECIDES_AFTER_MS,
        WorkspaceAction::Decided(Decision::Approved),
    )
    .by(StepBy::Person)
    .press("allow")
    .answered_when(has_decided);
    let unpaid_answer = seed_of(SeedId::Unpaid).answer;
    let share_answer = seed_of(SeedId::Share).answer;
    let unpaid_answer_ms = stream_ms_of(unpaid_answer, ANSWER_WORD_MS);
    let share_answer_ms = stream_ms_of(share_answer, ANSWER_WORD_MS);
    vec![
        allow,
        frame(
            1400.0,
            vec![done(0, StepId::Reminders), WorkspaceAction::Answering(0)],
        ),
        frame(unpaid_answer_ms, vec![WorkspaceAction::Answered(0)]),
        frame(700.0, vec![started(1, StepId::Share)]),
        frame(
            1200.0,
            vec![done(1, StepId::Share), WorkspaceAction::Answering(1)],
        ),
        frame(share_answer_ms, vec![WorkspaceAction::Answered(1)]),
    ]
}

/// Under reduced motion the agent waits on its request, with the composer
/// filled in and a follow-up in the queue.
fn resting() -> WorkspaceState {
    let opening = opening();
    let asked = resting_of(initial(), &opening, apply_at);
    WorkspaceState {
        is_sidebar_open: false,
        ..asked
    }
}

/// The workspace's session: the question is typed with its files, tools,
/// skill and effort, the agent thinks and works, a follow-up waits in the
/// queue, the agent asks before it sends the reminders, then answers both.
pub fn session() -> SessionConfig<WorkspaceState, WorkspaceAction> {
    let mut script = opening();
    let closing = closing();
    script.extend(closing);
    SessionConfig::new(reducer, initial(), resting(), script, LOOP_AFTER_MS)
}
