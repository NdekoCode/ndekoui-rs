use ndekoui_dioxus::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::words_of;

use super::data::{
    ANSWER_USAGE, CallId, DEMO_MODEL, LIVE_ID, ModelId, NEW_ID, PLAN, PlanSeed, QUESTION,
    STARTING_MODEL, StepId, THOUGHT, THOUGHT_USAGE, Tokens, answer_tokens, call_seed_of, model_of,
    plan_seed_of,
};

/// Where the run stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Idle,
    Thinking,
    Working,
    Asking,
    Answering,
    Done,
    Declined,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

/// Where a step of the plan stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Upcoming,
    Running,
    Waiting,
    Done,
    Skipped,
}

/// Where a tool call of the run stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallRunStatus {
    Running,
    Waiting,
    Done,
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanRun {
    pub id: StepId,
    pub status: StepStatus,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallRun {
    pub id: CallId,
    pub status: CallRunStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatState {
    pub active_id: &'static str,
    pub draft: String,
    pub model: ModelId,
    pub run_model: ModelId,
    pub question: Option<String>,
    pub follow_ups: Vec<String>,
    pub new_lines: Vec<String>,
    pub stage: Stage,
    pub stopped_from: Option<Stage>,
    pub decision: Option<Decision>,
    pub plan: Vec<PlanRun>,
    pub calls: Vec<CallRun>,
    pub tokens: Tokens,
    pub cost_usd: f64,
    pub started_at: Option<f64>,
    pub thought_ended_at: Option<f64>,
    pub ended_at: Option<f64>,
    pub demo_lit_source: Option<usize>,
    pub is_panel_open: bool,
    pub is_details_sheet_open: bool,
    pub is_sidebar_collapsed: bool,
    pub is_sidebar_sheet_open: bool,
    pub search: String,
}

#[derive(Clone, Debug)]
pub enum ChatAction {
    Typed(String),
    Sent,
    ModelSet(ModelId),
    ThoughtDone,
    StepStarted(StepId),
    StepDone(StepId),
    Asked,
    Decided(Decision),
    Answering,
    Answered,
    Stopped,
    Lit(Option<usize>),
    Panel(bool),
    DetailsSheet(bool),
    SidebarCollapsed(bool),
    SidebarSheet(bool),
    Searched(String),
    ChatOpened(&'static str),
    NewChat,
    Batch(Vec<ChatAction>),
}

type Step = SessionStep<ChatState, ChatAction>;

fn initial() -> ChatState {
    ChatState {
        active_id: LIVE_ID,
        draft: String::new(),
        model: STARTING_MODEL,
        run_model: STARTING_MODEL,
        question: None,
        follow_ups: Vec::new(),
        new_lines: Vec::new(),
        stage: Stage::Idle,
        stopped_from: None,
        decision: None,
        plan: Vec::new(),
        calls: Vec::new(),
        tokens: Tokens::default(),
        cost_usd: 0.0,
        started_at: None,
        thought_ended_at: None,
        ended_at: None,
        demo_lit_source: None,
        is_panel_open: true,
        is_details_sheet_open: false,
        is_sidebar_collapsed: false,
        is_sidebar_sheet_open: false,
        search: String::new(),
    }
}

const BUSY_STAGES: [Stage; 4] = [
    Stage::Thinking,
    Stage::Working,
    Stage::Asking,
    Stage::Answering,
];

const OVER_STAGES: [Stage; 3] = [Stage::Done, Stage::Declined, Stage::Stopped];

const WORKING_STAGES: [Stage; 2] = [Stage::Working, Stage::Answering];

pub fn is_busy(stage: Stage) -> bool {
    BUSY_STAGES.contains(&stage)
}

pub fn is_over(stage: Stage) -> bool {
    OVER_STAGES.contains(&stage)
}

const WRITABLE_CHATS: [&str; 2] = [LIVE_ID, NEW_ID];

pub fn is_read_only(state: &ChatState) -> bool {
    !WRITABLE_CHATS.contains(&state.active_id)
}

/// The answer shows from its first word, and stays when the run was
/// stopped halfway through it.
pub fn shows_answer_of(state: &ChatState) -> bool {
    if state.stage == Stage::Stopped {
        return state.stopped_from == Some(Stage::Answering);
    }
    let answer_stages = [Stage::Answering, Stage::Done];
    answer_stages.contains(&state.stage)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestView {
    None,
    Asking,
    Reading,
    Read,
    Denied,
    Unanswered,
}

impl RequestView {
    /// The view's key, for the swap between the request and its result.
    pub const fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Asking => "asking",
            Self::Reading => "reading",
            Self::Read => "read",
            Self::Denied => "denied",
            Self::Unanswered => "unanswered",
        }
    }
}

pub fn request_view_of(state: &ChatState) -> RequestView {
    if state.stage == Stage::Asking {
        return RequestView::Asking;
    }
    if state.decision == Some(Decision::Denied) {
        return RequestView::Denied;
    }
    if state.decision == Some(Decision::Approved) {
        let call = state
            .calls
            .iter()
            .find(|candidate| candidate.id == CallId::Rates);
        let status = call.map(|call| call.status);
        if status == Some(CallRunStatus::Done) {
            return RequestView::Read;
        }
        return RequestView::Reading;
    }
    if state.stopped_from == Some(Stage::Asking) {
        return RequestView::Unanswered;
    }
    RequestView::None
}

fn trimmed_question_of(draft: &str) -> Option<String> {
    let trimmed = draft.trim();
    if trimmed.is_empty() {
        return None;
    }
    let is_unfinished_demo = QUESTION.starts_with(trimmed);
    if is_unfinished_demo {
        return Some(QUESTION.to_string());
    }
    Some(trimmed.to_string())
}

/// What Send would post now: the first question of the live chat (a person
/// who takes over halfway through the demonstration question sends the
/// whole of it), a follow-up once the run is over, a line in a new chat.
/// None while the agent works or when there is nothing to send.
pub fn sendable_text_of(state: &ChatState) -> Option<String> {
    if is_read_only(state) {
        return None;
    }
    if state.active_id == NEW_ID {
        let line = state.draft.trim();
        if line.is_empty() {
            return None;
        }
        return Some(line.to_string());
    }
    if state.question.is_none() {
        return trimmed_question_of(&state.draft);
    }
    let text = state.draft.trim();
    let has_text = !text.is_empty();
    let can_follow_up = is_over(state.stage) && has_text;
    if can_follow_up {
        return Some(text.to_string());
    }
    None
}

fn sent(state: &ChatState, now: f64) -> ChatState {
    let text = sendable_text_of(state);
    let Some(text) = text else {
        return state.clone();
    };
    if state.active_id == NEW_ID {
        let mut new_lines = state.new_lines.clone();
        new_lines.push(text);
        return ChatState {
            draft: String::new(),
            new_lines,
            ..state.clone()
        };
    }
    if state.question.is_none() {
        return ChatState {
            draft: String::new(),
            question: Some(text),
            run_model: state.model,
            stage: Stage::Thinking,
            started_at: Some(now),
            ..state.clone()
        };
    }
    let mut follow_ups = state.follow_ups.clone();
    follow_ups.push(text);
    ChatState {
        draft: String::new(),
        follow_ups,
        ..state.clone()
    }
}

fn cost_of(model: ModelId, tokens: Tokens) -> f64 {
    let total = tokens.input + tokens.output;
    let thousands = f64::from(total) / 1000.0;
    thousands * model_of(model).usd_per_thousand_tokens
}

fn with_usage(state: ChatState, usage: Tokens) -> ChatState {
    let tokens = Tokens {
        input: state.tokens.input + usage.input,
        output: state.tokens.output + usage.output,
    };
    let cost_usd = state.cost_usd + cost_of(state.run_model, usage);
    ChatState {
        tokens,
        cost_usd,
        ..state
    }
}

fn upcoming_of(seed: &PlanSeed) -> PlanRun {
    PlanRun {
        id: seed.id,
        status: StepStatus::Upcoming,
        started_at: None,
        ended_at: None,
    }
}

fn thought_done(state: &ChatState, now: f64) -> ChatState {
    if state.stage != Stage::Thinking {
        return state.clone();
    }
    let plan = PLAN.iter().map(upcoming_of).collect();
    let thought = ChatState {
        plan,
        stage: Stage::Working,
        thought_ended_at: Some(now),
        ..state.clone()
    };
    with_usage(thought, THOUGHT_USAGE)
}

fn plan_status_of(state: &ChatState, id: StepId) -> Option<StepStatus> {
    let run = state.plan.iter().find(|run| run.id == id);
    run.map(|run| run.status)
}

fn has_call(state: &ChatState, id: CallId) -> bool {
    state.calls.iter().any(|call| call.id == id)
}

fn patched_plan(
    state: &ChatState,
    id: StepId,
    change: impl Fn(PlanRun) -> PlanRun,
) -> Vec<PlanRun> {
    let mut plan = state.plan.clone();
    for run in plan.iter_mut() {
        if run.id != id {
            continue;
        }
        *run = change(*run);
    }
    plan
}

fn patched_calls(
    state: &ChatState,
    id: CallId,
    change: impl Fn(CallRun) -> CallRun,
) -> Vec<CallRun> {
    let mut calls = state.calls.clone();
    for call in calls.iter_mut() {
        if call.id != id {
            continue;
        }
        *call = change(*call);
    }
    calls
}

fn is_working_in(state: &ChatState) -> bool {
    WORKING_STAGES.contains(&state.stage)
}

fn step_started(state: &ChatState, id: StepId, now: f64) -> ChatState {
    let is_working = is_working_in(state);
    let is_upcoming = plan_status_of(state, id) == Some(StepStatus::Upcoming);
    let can_start = is_working && is_upcoming;
    if !can_start {
        return state.clone();
    }
    let plan = patched_plan(state, id, |current| PlanRun {
        status: StepStatus::Running,
        started_at: Some(now),
        ..current
    });
    let call_id = plan_seed_of(id).call_id;
    let Some(call_id) = call_id else {
        return ChatState {
            plan,
            ..state.clone()
        };
    };
    if has_call(state, call_id) {
        return ChatState {
            plan,
            ..state.clone()
        };
    }
    let call = CallRun {
        id: call_id,
        status: CallRunStatus::Running,
    };
    let mut calls = state.calls.clone();
    calls.push(call);
    ChatState {
        plan,
        calls,
        ..state.clone()
    }
}

fn step_done(state: &ChatState, id: StepId, now: f64) -> ChatState {
    let is_working = is_working_in(state);
    let is_running = plan_status_of(state, id) == Some(StepStatus::Running);
    let can_finish = is_working && is_running;
    if !can_finish {
        return state.clone();
    }
    let plan = patched_plan(state, id, |current| PlanRun {
        status: StepStatus::Done,
        ended_at: Some(now),
        ..current
    });
    let call_id = plan_seed_of(id).call_id;
    let Some(call_id) = call_id else {
        return ChatState {
            plan,
            ..state.clone()
        };
    };
    let calls = patched_calls(state, call_id, |current| CallRun {
        status: CallRunStatus::Done,
        ..current
    });
    let seed = call_seed_of(call_id);
    let usage = Tokens {
        input: seed.input_tokens,
        output: seed.output_tokens,
    };
    let finished = ChatState {
        plan,
        calls,
        ..state.clone()
    };
    with_usage(finished, usage)
}

fn asked(state: &ChatState) -> ChatState {
    if state.stage != Stage::Working {
        return state.clone();
    }
    let plan = patched_plan(state, StepId::Rates, |run| PlanRun {
        status: StepStatus::Waiting,
        ..run
    });
    let calls = patched_calls(state, CallId::Rates, |call| CallRun {
        status: CallRunStatus::Waiting,
        ..call
    });
    ChatState {
        stage: Stage::Asking,
        plan,
        calls,
        ..state.clone()
    }
}

fn skipped_step_of(run: &PlanRun, now: f64) -> PlanRun {
    if run.status == StepStatus::Done {
        return *run;
    }
    PlanRun {
        status: StepStatus::Skipped,
        ended_at: Some(now),
        ..*run
    }
}

fn skipped_call_of(call: &CallRun) -> CallRun {
    if call.status == CallRunStatus::Done {
        return *call;
    }
    CallRun {
        status: CallRunStatus::Skipped,
        ..*call
    }
}

fn skipped_rest(state: ChatState, now: f64) -> ChatState {
    let plan = state
        .plan
        .iter()
        .map(|run| skipped_step_of(run, now))
        .collect();
    let calls = state.calls.iter().map(skipped_call_of).collect();
    ChatState {
        plan,
        calls,
        ended_at: Some(now),
        ..state
    }
}

fn decided(state: &ChatState, decision: Decision, now: f64) -> ChatState {
    if state.stage != Stage::Asking {
        return state.clone();
    }
    if decision == Decision::Denied {
        let declined = ChatState {
            stage: Stage::Declined,
            decision: Some(decision),
            ..state.clone()
        };
        return skipped_rest(declined, now);
    }
    let plan = patched_plan(state, StepId::Rates, |run| PlanRun {
        status: StepStatus::Running,
        ..run
    });
    let calls = patched_calls(state, CallId::Rates, |call| CallRun {
        status: CallRunStatus::Running,
        ..call
    });
    ChatState {
        stage: Stage::Working,
        decision: Some(decision),
        plan,
        calls,
        ..state.clone()
    }
}

fn answering(state: &ChatState) -> ChatState {
    if state.stage != Stage::Working {
        return state.clone();
    }
    ChatState {
        stage: Stage::Answering,
        ..state.clone()
    }
}

fn answered(state: &ChatState, now: f64) -> ChatState {
    if state.stage != Stage::Answering {
        return state.clone();
    }
    let finished = ChatState {
        stage: Stage::Done,
        ended_at: Some(now),
        ..state.clone()
    };
    with_usage(finished, ANSWER_USAGE)
}

fn stopped(state: &ChatState, now: f64) -> ChatState {
    if !is_busy(state.stage) {
        return state.clone();
    }
    let halted = skipped_rest(state.clone(), now);
    let thought_ended_at = state.thought_ended_at.unwrap_or(now);
    ChatState {
        stage: Stage::Stopped,
        stopped_from: Some(state.stage),
        thought_ended_at: Some(thought_ended_at),
        ..halted
    }
}

fn new_chat_target(state: &ChatState) -> &'static str {
    if state.question.is_none() {
        return LIVE_ID;
    }
    NEW_ID
}

fn chat_opened(state: &ChatState, id: &'static str) -> ChatState {
    ChatState {
        active_id: id,
        is_sidebar_sheet_open: false,
        ..state.clone()
    }
}

fn apply_at(state: &ChatState, action: &ChatAction, now: f64) -> ChatState {
    match action {
        ChatAction::Typed(text) => ChatState {
            draft: text.clone(),
            ..state.clone()
        },
        ChatAction::Sent => sent(state, now),
        ChatAction::ModelSet(model) => ChatState {
            model: *model,
            ..state.clone()
        },
        ChatAction::ThoughtDone => thought_done(state, now),
        ChatAction::StepStarted(id) => step_started(state, *id, now),
        ChatAction::StepDone(id) => step_done(state, *id, now),
        ChatAction::Asked => asked(state),
        ChatAction::Decided(decision) => decided(state, *decision, now),
        ChatAction::Answering => answering(state),
        ChatAction::Answered => answered(state, now),
        ChatAction::Stopped => stopped(state, now),
        ChatAction::Lit(source) => ChatState {
            demo_lit_source: *source,
            ..state.clone()
        },
        ChatAction::Panel(is_open) => ChatState {
            is_panel_open: *is_open,
            ..state.clone()
        },
        ChatAction::DetailsSheet(is_open) => ChatState {
            is_details_sheet_open: *is_open,
            ..state.clone()
        },
        ChatAction::SidebarCollapsed(is_collapsed) => ChatState {
            is_sidebar_collapsed: *is_collapsed,
            ..state.clone()
        },
        ChatAction::SidebarSheet(is_open) => ChatState {
            is_sidebar_sheet_open: *is_open,
            ..state.clone()
        },
        ChatAction::Searched(text) => ChatState {
            search: text.clone(),
            ..state.clone()
        },
        ChatAction::ChatOpened(id) => chat_opened(state, id),
        ChatAction::NewChat => {
            let target = new_chat_target(state);
            chat_opened(state, target)
        }
        ChatAction::Batch(actions) => {
            let mut next = state.clone();
            for inner in actions {
                next = apply_at(&next, inner, now);
            }
            next
        }
    }
}

fn reducer(state: &ChatState, action: &ChatAction) -> ChatState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn has_asked(state: &ChatState) -> bool {
    state.question.is_some()
}

/// Whoever answers the request, or a run that ended before it, leaves the
/// stage `Asking`.
fn has_decided(state: &ChatState) -> bool {
    state.stage != Stage::Asking
}

pub const WORD_MS: u32 = 55;

pub const ANSWER_WORD_MS: u32 = 45;

/// A stream is given a little longer than its words need, so its last
/// word lands before the next step.
const STREAM_MARGIN_MS: f64 = 200.0;

const KEY_MS: u64 = 40;

const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

const LOOP_AFTER_MS: f64 = 3600.0;

fn stream_ms_of(word_count: usize, word_ms: u32) -> f64 {
    let words = word_count as f64;
    let stream_ms = words * f64::from(word_ms);
    stream_ms + STREAM_MARGIN_MS
}

fn thought_ms() -> f64 {
    let word_count = words_of(THOUGHT).len();
    stream_ms_of(word_count, WORD_MS)
}

fn answer_ms() -> f64 {
    let token_count = answer_tokens().len();
    stream_ms_of(token_count, ANSWER_WORD_MS)
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, typed) in prefixes.into_iter().enumerate() {
        let delay = key_delay_of(index, start_after, KEY_MS);
        let after = delay as f64;
        let step = SessionStep::new(after, ChatAction::Typed(typed)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn frame(after: f64, actions: Vec<ChatAction>) -> Step {
    SessionStep::new(after, ChatAction::Batch(actions))
}

fn started(id: StepId) -> ChatAction {
    ChatAction::StepStarted(id)
}

fn done(id: StepId) -> ChatAction {
    ChatAction::StepDone(id)
}

fn lit(after: f64, source: Option<usize>) -> Step {
    SessionStep::new(after, ChatAction::Lit(source)).by(StepBy::Demo)
}

fn details_sheet(after: f64, is_open: bool) -> Step {
    SessionStep::new(after, ChatAction::DetailsSheet(is_open)).by(StepBy::Demo)
}

/// On a narrow page the run details live in a sheet, which the
/// demonstration opens and closes as a person would.
fn opening() -> Vec<Step> {
    let pick_model = SessionStep::new(900.0, ChatAction::ModelSet(DEMO_MODEL)).by(StepBy::Demo);
    let send = SessionStep::new(500.0, ChatAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_asked);
    let mut steps = vec![pick_model];
    steps.extend(typing_steps(QUESTION, 900));
    steps.extend([
        send,
        frame(
            thought_ms(),
            vec![ChatAction::ThoughtDone, started(StepId::Booking)],
        ),
        details_sheet(700.0, true),
        frame(
            1200.0,
            vec![done(StepId::Booking), started(StepId::Sailings)],
        ),
        frame(1200.0, vec![done(StepId::Sailings), started(StepId::Rates)]),
        details_sheet(500.0, false),
        frame(700.0, vec![ChatAction::Asked]),
    ]);
    steps
}

fn closing() -> Vec<Step> {
    let allow = SessionStep::new(
        DEMO_DECIDES_AFTER_MS,
        ChatAction::Decided(Decision::Approved),
    )
    .by(StepBy::Person)
    .press("allow")
    .answered_when(has_decided);
    vec![
        allow,
        frame(1400.0, vec![done(StepId::Rates), started(StepId::Customs)]),
        frame(
            1200.0,
            vec![
                done(StepId::Customs),
                started(StepId::Answer),
                ChatAction::Answering,
            ],
        ),
        frame(
            answer_ms(),
            vec![done(StepId::Answer), ChatAction::Answered],
        ),
        lit(800.0, Some(1)),
        lit(600.0, Some(2)),
        lit(600.0, Some(3)),
        lit(600.0, Some(4)),
        lit(500.0, None),
    ]
}

/// Under reduced motion the run waits on its request: the steps before it
/// are done and the request to read the rates shows.
fn resting() -> ChatState {
    let opening = opening();
    let asked = resting_of(initial(), &opening, apply_at);
    ChatState {
        is_details_sheet_open: false,
        demo_lit_source: None,
        ..asked
    }
}

/// The chat's session: the model is picked, the question typed and sent,
/// the run plans and reads three tools, asks to read the forwarder's rate
/// sheet, then answers with its sources.
pub fn session() -> SessionConfig<ChatState, ChatAction> {
    let mut script = opening();
    let closing = closing();
    script.extend(closing);
    SessionConfig::new(reducer, initial(), resting(), script, LOOP_AFTER_MS)
}
