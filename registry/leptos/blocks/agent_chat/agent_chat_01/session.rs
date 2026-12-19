use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::agent_run::{
    AddedUsage, ApprovalDecision, CallStatus, PlanStepPatch, RunEvent, RunOutcome, RunSnapshot,
    StepStatus, ToolCall, ToolCallPatch, reduce_run,
};
use crate::components::lib::run_session::resting_of;

use super::data::{PROMPT, SEND_APPROVAL_ID, plan, send_approval};

/// Where the conversation stands, in the order it moves through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Idle,
    Thinking,
    Reading,
    Streaming,
    Waiting,
    Sending,
    Done,
    Stopped,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatState {
    pub draft: String,
    pub question: Option<String>,
    pub phase: Phase,
    pub sources_shown: usize,
    pub run: RunSnapshot,
    pub decision: Option<ApprovalDecision>,
    pub follow_ups: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum ChatAction {
    Typed(String),
    Sent,
    Phase(Phase),
    Source,
    Run(Box<RunEvent>),
    Decided(ApprovalDecision),
    AfterDecision,
    Finished,
    Batch(Vec<ChatAction>),
}

type Step = SessionStep<ChatState, ChatAction>;

const LOOP_AFTER_MS: f64 = 3600.0;

/// The typing shows this many characters at a time.
const CHUNK: usize = 3;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

fn initial() -> ChatState {
    let run = RunSnapshot {
        id: "renewals".to_string(),
        title: "Renewals at risk".to_string(),
        ..RunSnapshot::default()
    };
    ChatState {
        draft: String::new(),
        question: None,
        phase: Phase::Idle,
        sources_shown: 0,
        run,
        decision: None,
        follow_ups: Vec::new(),
    }
}

/// Whether the run has ended, the email sent or refused.
pub fn is_over(phase: Phase) -> bool {
    let is_done = phase == Phase::Done;
    let is_stopped = phase == Phase::Stopped;
    is_done || is_stopped
}

fn question_of(draft: &str) -> String {
    let trimmed = draft.trim();
    if trimmed.is_empty() {
        return PROMPT.to_string();
    }
    trimmed.to_string()
}

/// The first send asks the question; once the run is over, a send adds a
/// follow-up.
fn sent(state: &ChatState) -> ChatState {
    let is_first = state.question.is_none();
    if is_first {
        let question = question_of(&state.draft);
        return ChatState {
            draft: String::new(),
            question: Some(question),
            phase: Phase::Thinking,
            ..state.clone()
        };
    }
    let text = state.draft.trim().to_string();
    let has_text = !text.is_empty();
    let is_finished = is_over(state.phase);
    let can_follow_up = is_finished && has_text;
    if !can_follow_up {
        return state.clone();
    }
    let mut next = state.clone();
    next.draft = String::new();
    next.follow_ups.push(text);
    next
}

fn step_event(id: &str, status: StepStatus) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    };
    let id = id.to_string();
    RunEvent::StepUpdated { id, patch }
}

fn call_event(id: &str, tool: &str, label: &str) -> RunEvent {
    let call = ToolCall {
        id: id.to_string(),
        tool: tool.to_string(),
        label: label.to_string(),
        status: CallStatus::Running,
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn call_done_event(id: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    let id = id.to_string();
    RunEvent::CallUpdated { id, patch }
}

fn usage_event(cost_usd: f64) -> RunEvent {
    let added = AddedUsage {
        cost_usd: Some(cost_usd),
        ..AddedUsage::default()
    };
    RunEvent::UsageAdded(added)
}

fn decided(state: &ChatState, decision: ApprovalDecision, now: f64) -> ChatState {
    if state.phase != Phase::Waiting {
        return state.clone();
    }
    let resolution = RunEvent::ApprovalResolved {
        id: SEND_APPROVAL_ID.to_string(),
        decision,
        scope: None,
    };
    let resolved = reduce_run(state.run.clone(), resolution, now);
    let answered = ChatState {
        decision: Some(decision),
        ..state.clone()
    };
    if decision == ApprovalDecision::Approved {
        return ChatState {
            run: resolved,
            phase: Phase::Sending,
            ..answered
        };
    }
    let skip = step_event("send", StepStatus::Skipped);
    let skipped = reduce_run(resolved, skip, now);
    let cancel = RunEvent::RunFinished(RunOutcome::Cancelled);
    let cancelled = reduce_run(skipped, cancel, now);
    ChatState {
        run: cancelled,
        phase: Phase::Stopped,
        ..answered
    }
}

fn after_decision(state: &ChatState, now: f64) -> ChatState {
    if state.phase != Phase::Sending {
        return state.clone();
    }
    let start = step_event("send", StepStatus::Running);
    let running = reduce_run(state.run.clone(), start, now);
    let call = call_event("c4", "send_email", "Send to Ines Okafor");
    let run = reduce_run(running, call, now);
    ChatState {
        run,
        ..state.clone()
    }
}

fn finished(state: &ChatState, now: f64) -> ChatState {
    if state.phase != Phase::Sending {
        return state.clone();
    }
    let events = vec![
        call_done_event("c4"),
        step_event("send", StepStatus::Done),
        usage_event(0.004),
        RunEvent::RunFinished(RunOutcome::Done),
    ];
    let mut run = state.run.clone();
    for event in events {
        run = reduce_run(run, event, now);
    }
    ChatState {
        run,
        phase: Phase::Done,
        ..state.clone()
    }
}

fn applied_all(state: &ChatState, actions: &[ChatAction], now: f64) -> ChatState {
    let mut next = state.clone();
    for inner in actions {
        next = apply_at(&next, inner, now);
    }
    next
}

fn apply_at(state: &ChatState, action: &ChatAction, now: f64) -> ChatState {
    match action {
        ChatAction::Typed(text) => ChatState {
            draft: text.clone(),
            ..state.clone()
        },
        ChatAction::Sent => sent(state),
        ChatAction::Phase(phase) => ChatState {
            phase: *phase,
            ..state.clone()
        },
        ChatAction::Source => {
            let sources_shown = state.sources_shown + 1;
            ChatState {
                sources_shown,
                ..state.clone()
            }
        }
        ChatAction::Run(event) => {
            let event = RunEvent::clone(event);
            let run = reduce_run(state.run.clone(), event, now);
            ChatState {
                run,
                ..state.clone()
            }
        }
        ChatAction::Decided(decision) => decided(state, *decision, now),
        ChatAction::AfterDecision => after_decision(state, now),
        ChatAction::Finished => finished(state, now),
        ChatAction::Batch(actions) => applied_all(state, actions, now),
    }
}

fn reducer(state: &ChatState, action: &ChatAction) -> ChatState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn ran(event: RunEvent) -> ChatAction {
    ChatAction::Run(Box::new(event))
}

fn frame(after: f64, actions: Vec<ChatAction>) -> Step {
    SessionStep::new(after, ChatAction::Batch(actions))
}

fn step_status(id: &str, status: StepStatus) -> ChatAction {
    let event = step_event(id, status);
    ran(event)
}

fn call_started(id: &str, tool: &str, label: &str) -> ChatAction {
    let event = call_event(id, tool, label);
    ran(event)
}

fn call_done(id: &str, cost_usd: f64) -> Vec<ChatAction> {
    vec![
        ran(call_done_event(id)),
        ran(usage_event(cost_usd)),
        ChatAction::Source,
    ]
}

fn delay_of_chunk(index: usize) -> f64 {
    if index == 0 {
        return 1100.0;
    }
    70.0
}

/// The demonstration types the prompt a few characters at a time.
fn typing_steps() -> Vec<Step> {
    let mut steps = Vec::new();
    let last = PROMPT.len() + CHUNK;
    for end in (CHUNK..last).step_by(CHUNK) {
        let typed_end = end.min(PROMPT.len());
        let text = PROMPT[..typed_end].to_string();
        let after = delay_of_chunk(steps.len());
        let step = SessionStep::new(after, ChatAction::Typed(text)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn has_sent(state: &ChatState) -> bool {
    state.question.is_some()
}

fn has_decided(state: &ChatState) -> bool {
    state.decision.is_some()
}

/// Typed and sent, the question runs three tool calls, streams the answer,
/// then asks to send the email and sends it once allowed.
fn script() -> Vec<Step> {
    let send = SessionStep::new(500.0, ChatAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_sent);
    let read_done = [
        call_done("c1", 0.006),
        vec![
            step_status("read", StepStatus::Done),
            step_status("find", StepStatus::Running),
            call_started("c2", "search_pages", "Search the renewal playbook"),
        ],
    ]
    .concat();
    let playbook_done = [
        call_done("c2", 0.004),
        vec![call_started("c3", "get_account", "Open Meridian Foods")],
    ]
    .concat();
    let account_done = [
        call_done("c3", 0.005),
        vec![
            step_status("find", StepStatus::Done),
            step_status("draft", StepStatus::Running),
        ],
    ]
    .concat();
    let allow = SessionStep::new(
        DECIDE_AFTER_MS,
        ChatAction::Decided(ApprovalDecision::Approved),
    )
    .by(StepBy::Person)
    .press("allow")
    .answered_when(has_decided);
    let mut steps = typing_steps();
    steps.extend([
        send,
        frame(
            400.0,
            vec![
                ran(RunEvent::RunStarted { title: None }),
                ran(RunEvent::PlanSet(plan())),
                step_status("read", StepStatus::Running),
            ],
        ),
        frame(
            500.0,
            vec![
                ChatAction::Phase(Phase::Reading),
                call_started("c1", "read_sheet", "Read Renewals Q3"),
            ],
        ),
        frame(1000.0, read_done),
        frame(900.0, playbook_done),
        frame(1000.0, account_done),
        frame(300.0, vec![ChatAction::Phase(Phase::Streaming)]),
        frame(
            2600.0,
            vec![
                step_status("draft", StepStatus::Done),
                ran(usage_event(0.018)),
                ran(RunEvent::ApprovalRequested(send_approval())),
                ChatAction::Phase(Phase::Waiting),
            ],
        ),
        allow,
        SessionStep::new(250.0, ChatAction::AfterDecision),
        SessionStep::new(1300.0, ChatAction::Finished),
    ]);
    steps
}

/// The conversation's session. Under reduced motion it rests with the
/// email sent.
pub fn session() -> SessionConfig<ChatState, ChatAction> {
    let script = script();
    let resting = resting_of(initial(), &script, apply_at);
    SessionConfig::new(reducer, initial(), resting, script, LOOP_AFTER_MS)
}
