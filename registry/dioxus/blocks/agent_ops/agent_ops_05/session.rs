use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{EditorId, Scope, Transport};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    Idle,
    Waiting,
    Connected,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InstallState {
    pub editor_id: EditorId,
    pub transport: Transport,
    pub scope: Scope,
    pub connection: Connection,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InstallAction {
    Editor(EditorId),
    Transport(Transport),
    Scope(Scope),
    Copied,
    Connected,
}

type Step = SessionStep<InstallState, InstallAction>;

/// How long the editor takes to start the server and list its tools.
pub const CONNECT_MS: u32 = 3200;

const LOOP_AFTER_MS: f64 = 3800.0;

const INITIAL: InstallState = InstallState {
    editor_id: EditorId::ClaudeCode,
    transport: Transport::Remote,
    scope: Scope::Project,
    connection: Connection::Idle,
};

/// Under reduced motion the card rests connected, on the config the
/// demonstration ends with.
const RESTING: InstallState = InstallState {
    editor_id: EditorId::Cursor,
    transport: Transport::Local,
    scope: Scope::Everywhere,
    connection: Connection::Connected,
};

/// A new config has not been copied yet, so the card stops waiting for
/// the old one.
fn changed(next: InstallState) -> InstallState {
    InstallState {
        connection: Connection::Idle,
        ..next
    }
}

fn connected(state: &InstallState) -> InstallState {
    if state.connection != Connection::Waiting {
        return *state;
    }
    InstallState {
        connection: Connection::Connected,
        ..*state
    }
}

fn reducer(state: &InstallState, action: &InstallAction) -> InstallState {
    match action {
        InstallAction::Editor(id) => changed(InstallState {
            editor_id: *id,
            ..*state
        }),
        InstallAction::Transport(transport) => changed(InstallState {
            transport: *transport,
            ..*state
        }),
        InstallAction::Scope(scope) => changed(InstallState {
            scope: *scope,
            ..*state
        }),
        InstallAction::Copied => InstallState {
            connection: Connection::Waiting,
            ..*state
        },
        InstallAction::Connected => connected(state),
    }
}

fn has_copied(state: &InstallState) -> bool {
    state.connection != Connection::Idle
}

/// The demonstration picks Cursor, a local server for every project, then
/// copies the config and the editor connects.
fn script() -> Vec<Step> {
    let copy = SessionStep::new(2200.0, InstallAction::Copied)
        .by(StepBy::Person)
        .press("copy")
        .answered_when(has_copied);
    vec![
        SessionStep::new(1400.0, InstallAction::Editor(EditorId::Cursor)).by(StepBy::Demo),
        SessionStep::new(1700.0, InstallAction::Transport(Transport::Local)).by(StepBy::Demo),
        SessionStep::new(1700.0, InstallAction::Scope(Scope::Everywhere)).by(StepBy::Demo),
        copy,
        SessionStep::new(f64::from(CONNECT_MS), InstallAction::Connected),
    ]
}

/// The install card's session.
pub fn session() -> SessionConfig<InstallState, InstallAction> {
    SessionConfig::new(reducer, INITIAL, RESTING, script(), LOOP_AFTER_MS)
}
