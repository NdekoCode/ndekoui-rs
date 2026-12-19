use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::run_session::resting_of;
use crate::components::ui::morph_button::MorphState;

use super::data::{CARD_ORDER, FieldId, PROMPT, card_fields_of, field_text_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckStatus {
    Upcoming,
    Running,
    Done,
}

/// The text of each field, in the order of the cards.
pub type Fields = Vec<(FieldId, String)>;

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasState {
    pub draft: String,
    pub ask: Option<String>,
    pub checks: [CheckStatus; 3],
    pub cards_shown: usize,
    pub cards_ready: usize,
    pub fields: Fields,
    /// Whether the rule is idle, going live or live.
    pub live: MorphState,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasAction {
    Typed(String),
    Sent,
    Check(usize, CheckStatus),
    Card,
    Ready,
    Edited(FieldId, String),
    Run,
    Live,
    Batch(Vec<CanvasAction>),
}

type Step = SessionStep<CanvasState, CanvasAction>;

const LOOP_AFTER_MS: f64 = 3200.0;

/// The typing shows this many characters at a time.
const CHUNK: usize = 3;

/// Two characters every tick: a card of ninety characters writes itself in
/// under two seconds.
pub const TYPE_TICK_MS: u32 = 40;

pub const GO_LIVE_MS: u32 = 900;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

fn initial_fields() -> Fields {
    let fields = CARD_ORDER.iter().flat_map(|card| card_fields_of(*card));
    let texts = fields.map(|field| (field.id, field_text_of(field.id).to_string()));
    texts.collect()
}

fn initial() -> CanvasState {
    CanvasState {
        draft: String::new(),
        ask: None,
        checks: [CheckStatus::Upcoming; 3],
        cards_shown: 0,
        cards_ready: 0,
        fields: initial_fields(),
        live: MorphState::Idle,
    }
}

/// The text of the field `id`.
pub fn field_of(fields: &Fields, id: FieldId) -> String {
    let found = fields.iter().find(|(field, _)| *field == id);
    let text = found.map(|(_, text)| text.clone());
    text.unwrap_or_default()
}

fn edited(fields: &Fields, id: FieldId, text: &str) -> Fields {
    let mut fields = fields.clone();
    for (field, current) in fields.iter_mut() {
        if *field == id {
            *current = text.to_string();
        }
    }
    fields
}

fn ask_of(draft: &str) -> String {
    let trimmed = draft.trim();
    if trimmed.is_empty() {
        return PROMPT.to_string();
    }
    trimmed.to_string()
}

fn sent(state: &CanvasState) -> CanvasState {
    if state.ask.is_some() {
        return state.clone();
    }
    CanvasState {
        draft: String::new(),
        ask: Some(ask_of(&state.draft)),
        ..state.clone()
    }
}

fn checked(state: &CanvasState, index: usize, status: CheckStatus) -> CanvasState {
    let mut checks = state.checks;
    checks[index] = status;
    CanvasState {
        checks,
        ..state.clone()
    }
}

fn ran(state: &CanvasState) -> CanvasState {
    let is_ready = state.cards_ready == 3;
    let is_idle = state.live == MorphState::Idle;
    let can_run = is_ready && is_idle;
    if !can_run {
        return state.clone();
    }
    CanvasState {
        live: MorphState::Busy,
        ..state.clone()
    }
}

fn went_live(state: &CanvasState) -> CanvasState {
    if state.live != MorphState::Busy {
        return state.clone();
    }
    CanvasState {
        live: MorphState::Done,
        ..state.clone()
    }
}

fn batched(state: &CanvasState, actions: &[CanvasAction]) -> CanvasState {
    let mut next = state.clone();
    for inner in actions {
        next = reducer(&next, inner);
    }
    next
}

fn reducer(state: &CanvasState, action: &CanvasAction) -> CanvasState {
    match action {
        CanvasAction::Typed(text) => CanvasState {
            draft: text.clone(),
            ..state.clone()
        },
        CanvasAction::Sent => sent(state),
        CanvasAction::Check(index, status) => checked(state, *index, *status),
        CanvasAction::Card => CanvasState {
            cards_shown: state.cards_shown + 1,
            ..state.clone()
        },
        CanvasAction::Ready => CanvasState {
            cards_ready: state.cards_ready + 1,
            ..state.clone()
        },
        CanvasAction::Edited(id, text) => CanvasState {
            fields: edited(&state.fields, *id, text),
            ..state.clone()
        },
        CanvasAction::Run => ran(state),
        CanvasAction::Live => went_live(state),
        CanvasAction::Batch(actions) => batched(state, actions),
    }
}

fn delay_of_chunk(index: usize) -> f64 {
    if index == 0 {
        return 1000.0;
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
        let step = SessionStep::new(after, CanvasAction::Typed(text)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn frame(after: f64, actions: Vec<CanvasAction>) -> Step {
    SessionStep::new(after, CanvasAction::Batch(actions))
}

fn has_asked(state: &CanvasState) -> bool {
    state.ask.is_some()
}

fn has_run(state: &CanvasState) -> bool {
    state.live != MorphState::Idle
}

/// Asked for a rule, the assistant checks what it needs, drafts three cards
/// on the canvas, then the rule is run and goes live.
fn script() -> Vec<Step> {
    let send = SessionStep::new(450.0, CanvasAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_asked);
    let run = SessionStep::new(DECIDE_AFTER_MS, CanvasAction::Run)
        .by(StepBy::Person)
        .press("run")
        .answered_when(has_run);
    let mut steps = typing_steps();
    steps.extend([
        send,
        frame(400.0, vec![CanvasAction::Check(0, CheckStatus::Running)]),
        frame(
            900.0,
            vec![
                CanvasAction::Check(0, CheckStatus::Done),
                CanvasAction::Check(1, CheckStatus::Running),
            ],
        ),
        frame(
            1000.0,
            vec![
                CanvasAction::Check(1, CheckStatus::Done),
                CanvasAction::Check(2, CheckStatus::Running),
                CanvasAction::Card,
            ],
        ),
        frame(2300.0, vec![CanvasAction::Ready, CanvasAction::Card]),
        frame(1200.0, vec![CanvasAction::Ready, CanvasAction::Card]),
        frame(
            1500.0,
            vec![
                CanvasAction::Ready,
                CanvasAction::Check(2, CheckStatus::Done),
            ],
        ),
        run,
        SessionStep::new(f64::from(GO_LIVE_MS), CanvasAction::Live),
    ]);
    steps
}

/// The canvas's session. Under reduced motion it rests with the rule live.
pub fn session() -> SessionConfig<CanvasState, CanvasAction> {
    let script = script();
    let resting = resting_of(initial(), &script, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, initial(), resting, script, LOOP_AFTER_MS)
}
