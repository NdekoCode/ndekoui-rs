use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::run_session::resting_of;
use crate::components::ui::morph_button::MorphState;

use super::data::{FIRST_PROMPT, SECOND_PROMPT};

/// Where the exchange stands, in the order it moves through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// Nothing asked yet.
    Idle,
    /// Writing the first version.
    Writing,
    /// The first version is ready.
    Written,
    /// Revising it.
    Revising,
    /// The second version is ready.
    Revised,
}

/// What the artifact shows: the code, or what the revision changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactView {
    Code,
    Changes,
}

impl ArtifactView {
    pub fn value(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Changes => "changes",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactState {
    pub draft: String,
    pub asks: Vec<String>,
    pub stage: Stage,
    /// The version shown, 1 or 2.
    pub version: u8,
    pub view: ArtifactView,
    pub apply: MorphState,
    pub applied_version: Option<u8>,
    pub is_sheet_open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArtifactAction {
    Typed(String),
    Sent,
    Wrote,
    Version(u8),
    View(ArtifactView),
    Applying,
    Applied,
    Sheet(bool),
}

type Step = SessionStep<ArtifactState, ArtifactAction>;

const LOOP_AFTER_MS: f64 = 2600.0;

/// The typing shows this many characters at a time.
const CHUNK: usize = 3;

/// How long a version takes to write: the panel streams its lines during
/// that time.
const WRITE_MS: f64 = 2600.0;

const REVISE_MS: f64 = 1700.0;

pub const APPLY_MS: u32 = 900;

fn initial() -> ArtifactState {
    ArtifactState {
        draft: String::new(),
        asks: Vec::new(),
        stage: Stage::Idle,
        version: 1,
        view: ArtifactView::Code,
        apply: MorphState::Idle,
        applied_version: None,
        is_sheet_open: false,
    }
}

/// The field sends before the first ask and once the first version is
/// ready.
pub fn can_send_at(stage: Stage) -> bool {
    let is_idle = stage == Stage::Idle;
    let is_written = stage == Stage::Written;
    is_idle || is_written
}

fn fallback_prompt_of(stage: Stage) -> &'static str {
    if stage == Stage::Idle {
        return FIRST_PROMPT;
    }
    SECOND_PROMPT
}

fn ask_of(state: &ArtifactState) -> String {
    let trimmed = state.draft.trim();
    if trimmed.is_empty() {
        return fallback_prompt_of(state.stage).to_string();
    }
    trimmed.to_string()
}

fn sent(state: &ArtifactState) -> ArtifactState {
    if !can_send_at(state.stage) {
        return state.clone();
    }
    let ask = ask_of(state);
    let mut asks = state.asks.clone();
    asks.push(ask);
    if state.stage == Stage::Idle {
        return ArtifactState {
            draft: String::new(),
            asks,
            stage: Stage::Writing,
            ..state.clone()
        };
    }
    ArtifactState {
        draft: String::new(),
        asks,
        stage: Stage::Revising,
        ..state.clone()
    }
}

fn wrote(state: &ArtifactState) -> ArtifactState {
    if state.stage == Stage::Writing {
        return ArtifactState {
            stage: Stage::Written,
            version: 1,
            ..state.clone()
        };
    }
    if state.stage == Stage::Revising {
        return ArtifactState {
            stage: Stage::Revised,
            version: 2,
            apply: MorphState::Idle,
            ..state.clone()
        };
    }
    state.clone()
}

fn applied(state: &ArtifactState) -> ArtifactState {
    if state.apply != MorphState::Busy {
        return state.clone();
    }
    ArtifactState {
        apply: MorphState::Done,
        applied_version: Some(state.version),
        ..state.clone()
    }
}

fn reducer(state: &ArtifactState, action: &ArtifactAction) -> ArtifactState {
    match action {
        ArtifactAction::Typed(text) => ArtifactState {
            draft: text.clone(),
            ..state.clone()
        },
        ArtifactAction::Sent => sent(state),
        ArtifactAction::Wrote => wrote(state),
        ArtifactAction::Version(version) => ArtifactState {
            version: *version,
            apply: MorphState::Idle,
            ..state.clone()
        },
        ArtifactAction::View(view) => ArtifactState {
            view: *view,
            ..state.clone()
        },
        ArtifactAction::Applying => ArtifactState {
            apply: MorphState::Busy,
            ..state.clone()
        },
        ArtifactAction::Applied => applied(state),
        ArtifactAction::Sheet(is_open) => ArtifactState {
            is_sheet_open: *is_open,
            ..state.clone()
        },
    }
}

fn delay_of_chunk(index: usize, start_after: f64) -> f64 {
    if index == 0 {
        return start_after;
    }
    70.0
}

/// The demonstration types `text` a few characters at a time.
fn typing_steps(text: &str, start_after: f64) -> Vec<Step> {
    let mut steps = Vec::new();
    let last = text.len() + CHUNK;
    for end in (CHUNK..last).step_by(CHUNK) {
        let typed_end = end.min(text.len());
        let typed = text[..typed_end].to_string();
        let after = delay_of_chunk(steps.len(), start_after);
        let step = SessionStep::new(after, ArtifactAction::Typed(typed)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn has_asked_once(state: &ArtifactState) -> bool {
    state.stage >= Stage::Writing
}

fn has_asked_twice(state: &ArtifactState) -> bool {
    state.stage >= Stage::Revising
}

fn demo_step(after: f64, action: ArtifactAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

/// Asked for a hero section, the assistant writes it in the artifact;
/// asked for a change, it revises it, then the changes show and the
/// second version is applied.
fn script() -> Vec<Step> {
    let first_send = SessionStep::new(450.0, ArtifactAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_asked_once);
    let second_send = SessionStep::new(450.0, ArtifactAction::Sent)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_asked_twice);
    let apply = demo_step(1900.0, ArtifactAction::Applying).press("apply");
    let mut steps = typing_steps(FIRST_PROMPT, 1000.0);
    steps.extend([
        first_send,
        demo_step(500.0, ArtifactAction::Sheet(true)),
        SessionStep::new(WRITE_MS, ArtifactAction::Wrote),
        demo_step(1500.0, ArtifactAction::Sheet(false)),
    ]);
    steps.extend(typing_steps(SECOND_PROMPT, 500.0));
    steps.extend([
        second_send,
        demo_step(500.0, ArtifactAction::Sheet(true)),
        SessionStep::new(REVISE_MS, ArtifactAction::Wrote),
        demo_step(1700.0, ArtifactAction::View(ArtifactView::Changes)),
        apply,
        SessionStep::new(f64::from(APPLY_MS), ArtifactAction::Applied),
        demo_step(1600.0, ArtifactAction::Sheet(false)),
    ]);
    steps
}

/// The exchange's session. Under reduced motion it rests with the second
/// version applied.
pub fn session() -> SessionConfig<ArtifactState, ArtifactAction> {
    let script = script();
    let resting = resting_of(initial(), &script, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, initial(), resting, script, LOOP_AFTER_MS)
}
