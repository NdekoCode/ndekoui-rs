use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::SHARE;

#[derive(Clone, Copy, PartialEq)]
pub struct ShareState {
    pub is_copied: bool,
    /// How many people have joined the group.
    pub joined: usize,
}

#[derive(Clone, Copy)]
pub enum ShareAction {
    Copied,
    CopyEnded,
    Joined,
}

type Step = SessionStep<ShareState, ShareAction>;

/// The control the demonstration presses to copy the link.
pub const COPY_PRESS_KEY: &str = "copy";

pub const MEMBER_TOTAL: usize = SHARE.members.len() + 1;

const INITIAL: ShareState = ShareState {
    is_copied: false,
    joined: SHARE.members.len(),
};

const RESTING: ShareState = ShareState {
    is_copied: false,
    joined: MEMBER_TOTAL,
};

const LOOP_AFTER_MS: f64 = 2600.0;

fn joined(state: &ShareState) -> ShareState {
    let next = state.joined + 1;
    let joined = next.min(MEMBER_TOTAL);
    ShareState { joined, ..*state }
}

fn reducer(state: &ShareState, action: &ShareAction) -> ShareState {
    match action {
        ShareAction::Copied => ShareState {
            is_copied: true,
            ..*state
        },
        ShareAction::CopyEnded => ShareState {
            is_copied: false,
            ..*state
        },
        ShareAction::Joined => joined(state),
    }
}

/// The link is copied, the invited person joins, and the button reads
/// "Copy link" again.
fn script() -> Vec<Step> {
    let copied = SessionStep::new(2200.0, ShareAction::Copied)
        .by(StepBy::Demo)
        .press(COPY_PRESS_KEY);
    let joined = SessionStep::new(1500.0, ShareAction::Joined).by(StepBy::Demo);
    let copy_ended = SessionStep::new(1800.0, ShareAction::CopyEnded).by(StepBy::Demo);
    vec![copied, joined, copy_ended]
}

pub fn session() -> SessionConfig<ShareState, ShareAction> {
    SessionConfig::new(reducer, INITIAL, RESTING, script(), LOOP_AFTER_MS)
}
