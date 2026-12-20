use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::words::words_of;

use super::data::{DEMO_EXCHANGE_ID, ExchangeId, exchange_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Thinking,
    Reading,
    Streaming,
    Done,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub id: u32,
    pub exchange_id: ExchangeId,
    pub question: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatState {
    pub draft: String,
    pub turns: Vec<Turn>,
    pub phase: Phase,
    pub tools_shown: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatAction {
    Typed(String),
    Sent,
    Asked {
        exchange_id: ExchangeId,
        question: String,
    },
    Tick,
    Wait,
}

type Step = SessionStep<ChatState, ChatAction>;

const MAX_TURNS: usize = 3;

const THINK_MS: u64 = 800;

const TOOL_MS: u64 = 700;

const STREAM_LEAD_MS: u64 = 450;

pub const WORD_MS: u32 = 48;

const STREAM_SETTLE_MS: u64 = 500;

const LINGER_MS: u64 = 3600;

const FIRST_KEY_MS: f64 = 1300.0;

const KEY_MS: f64 = 64.0;

const KEYS_PER_STEP: usize = 3;

const SEND_AFTER_MS: f64 = 650.0;

pub fn initial() -> ChatState {
    ChatState {
        draft: String::new(),
        turns: Vec::new(),
        phase: Phase::Idle,
        tools_shown: 0,
    }
}

pub fn last_turn_of(state: &ChatState) -> Option<&Turn> {
    state.turns.last()
}

pub fn is_answering(phase: Phase) -> bool {
    let is_idle = phase == Phase::Idle;
    let is_done = phase == Phase::Done;
    !is_idle && !is_done
}

fn exchange_of_text(text: &str) -> ExchangeId {
    let lowered = text.to_lowercase();
    if lowered.contains("move") {
        return ExchangeId::Move;
    }
    if lowered.contains("promise") {
        return ExchangeId::Promises;
    }
    if lowered.contains("friday") || lowered.contains("plate") {
        return ExchangeId::Friday;
    }
    ExchangeId::Fallback
}

fn last_id_of(state: &ChatState) -> u32 {
    let Some(turn) = last_turn_of(state) else {
        return 0;
    };
    turn.id
}

fn asked(state: &ChatState, exchange_id: ExchangeId, question: String) -> ChatState {
    if is_answering(state.phase) {
        return state.clone();
    }
    let last_id = last_id_of(state);
    let turn = Turn {
        id: last_id + 1,
        exchange_id,
        question,
    };
    let mut turns = state.turns.clone();
    turns.push(turn);
    let excess = turns.len().saturating_sub(MAX_TURNS);
    turns.drain(..excess);
    ChatState {
        draft: String::new(),
        turns,
        phase: Phase::Thinking,
        tools_shown: 0,
    }
}

fn sent(state: &ChatState) -> ChatState {
    let question = state.draft.trim();
    if question.is_empty() {
        return state.clone();
    }
    let exchange_id = exchange_of_text(question);
    asked(state, exchange_id, question.to_string())
}

fn ticked(state: &ChatState) -> ChatState {
    let Some(turn) = last_turn_of(state) else {
        return state.clone();
    };
    let tool_count = exchange_of(turn.exchange_id).tools.len();
    if state.phase == Phase::Thinking {
        return ChatState {
            phase: Phase::Reading,
            ..state.clone()
        };
    }
    if state.phase == Phase::Reading {
        let has_more_tools = state.tools_shown < tool_count;
        if has_more_tools {
            return ChatState {
                tools_shown: state.tools_shown + 1,
                ..state.clone()
            };
        }
        return ChatState {
            phase: Phase::Streaming,
            ..state.clone()
        };
    }
    if state.phase == Phase::Streaming {
        return ChatState {
            phase: Phase::Done,
            ..state.clone()
        };
    }
    state.clone()
}

pub fn reducer(state: &ChatState, action: &ChatAction) -> ChatState {
    match action {
        ChatAction::Typed(text) => ChatState {
            draft: text.clone(),
            ..state.clone()
        },
        ChatAction::Sent => sent(state),
        ChatAction::Asked {
            exchange_id,
            question,
        } => asked(state, *exchange_id, question.clone()),
        ChatAction::Tick => ticked(state),
        ChatAction::Wait => state.clone(),
    }
}

fn stream_ms_of(answer: &str) -> u64 {
    let word_count = words_of(answer).len() as u64;
    let words_ms = word_count * u64::from(WORD_MS);
    words_ms + STREAM_SETTLE_MS
}

/// How long the answer waits before its next tick, or none once it rests.
pub fn tick_delay_of(state: &ChatState) -> Option<u64> {
    let turn = last_turn_of(state)?;
    let exchange = exchange_of(turn.exchange_id);
    if state.phase == Phase::Thinking {
        return Some(THINK_MS);
    }
    if state.phase == Phase::Reading {
        let has_more_tools = state.tools_shown < exchange.tools.len();
        if has_more_tools {
            return Some(TOOL_MS);
        }
        return Some(STREAM_LEAD_MS);
    }
    if state.phase == Phase::Streaming {
        let stream_ms = stream_ms_of(exchange.answer);
        return Some(stream_ms);
    }
    None
}

fn answer_ms_of(exchange_id: ExchangeId) -> u64 {
    let exchange = exchange_of(exchange_id);
    let tool_count = exchange.tools.len() as u64;
    let tools_ms = tool_count * TOOL_MS;
    let stream_ms = stream_ms_of(exchange.answer);
    THINK_MS + tools_ms + STREAM_LEAD_MS + stream_ms
}

/// The first `count` characters of `text`, as JavaScript's `slice` counts
/// them for this prompt.
fn prefix_of(text: &str, count: usize) -> String {
    let characters = text.chars().take(count);
    characters.collect()
}

fn key_wait_of(is_first: bool) -> f64 {
    if is_first {
        return FIRST_KEY_MS;
    }
    KEY_MS
}

fn typing_steps() -> Vec<Step> {
    let prompt = exchange_of(DEMO_EXCHANGE_ID).prompt;
    let mut steps: Vec<Step> = Vec::new();
    let length = prompt.chars().count();
    let last = length + KEYS_PER_STEP;
    let mut end = KEYS_PER_STEP;
    while end < last {
        let text = prefix_of(prompt, end);
        let after = key_wait_of(steps.is_empty());
        let step = SessionStep::new(after, ChatAction::Typed(text)).by(StepBy::Demo);
        steps.push(step);
        end += KEYS_PER_STEP;
    }
    steps
}

fn has_asked(state: &ChatState) -> bool {
    !state.turns.is_empty()
}

pub fn script() -> Vec<Step> {
    let mut steps = typing_steps();
    let send = SessionStep::new(SEND_AFTER_MS, ChatAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_asked);
    steps.push(send);
    let answer_ms = answer_ms_of(DEMO_EXCHANGE_ID);
    let linger = answer_ms + LINGER_MS;
    let wait = SessionStep::new(linger as f64, ChatAction::Wait);
    steps.push(wait);
    steps
}

pub fn resting() -> ChatState {
    let exchange = exchange_of(DEMO_EXCHANGE_ID);
    let turn = Turn {
        id: 1,
        exchange_id: DEMO_EXCHANGE_ID,
        question: exchange.prompt.to_string(),
    };
    ChatState {
        draft: String::new(),
        turns: vec![turn],
        phase: Phase::Done,
        tools_shown: exchange.tools.len(),
    }
}

pub const LOOP_AFTER_MS: f64 = 1800.0;
