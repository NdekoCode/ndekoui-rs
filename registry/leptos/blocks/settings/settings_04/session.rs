use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{Access, ApiKey, Environment, SAMPLE_SECRETS, TODAY, YOU, keys};

/// Closed, the form, the key being made, then the secret shown once.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateStatus {
    Closed,
    Editing,
    Creating,
    Revealed,
}

#[derive(Clone, PartialEq)]
pub struct Draft {
    pub name: String,
    pub environment: Environment,
    pub access: Access,
}

#[derive(Clone, PartialEq)]
pub struct Secret {
    pub key_id: String,
    pub name: String,
    pub value: String,
    pub is_copied: bool,
}

#[derive(Clone, PartialEq)]
pub struct KeysState {
    pub keys: Vec<ApiKey>,
    pub status: CreateStatus,
    pub draft: Draft,
    pub name_error: Option<String>,
    /// Counts the refused entries, so a message that comes back nudges again.
    pub attempts: u32,
    pub secret: Option<Secret>,
    pub open_id: Option<String>,
    /// The key whose Revoke the demonstration is holding down.
    pub holding_id: Option<String>,
    /// Keys made since the page loaded: the next one takes the next sample secret.
    pub made: usize,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum KeysAction {
    CreateOpened,
    CreateClosed,
    Named { value: String },
    EnvironmentPicked { environment: Environment },
    AccessPicked { access: Access },
    CreateSubmitted,
    KeyCreated,
    SecretCopied,
    CopyFailed,
    SecretHidden,
    RowToggled { id: String },
    HoldStarted { id: String },
    Revoked { id: String },
    Used { id: &'static str, cents: u32 },
}

type Step = SessionStep<KeysState, KeysAction>;

/// How long the server takes to make a key.
pub const CREATE_MS: u64 = 900;

/// The two seconds the Hold pattern asks for.
pub const HOLD_MS: u64 = 2000;

pub const LOOP_AFTER_MS: f64 = 3200.0;

fn empty_draft() -> Draft {
    Draft {
        name: String::new(),
        environment: Environment::Live,
        access: Access::Full,
    }
}

pub fn initial() -> KeysState {
    KeysState {
        keys: keys(),
        status: CreateStatus::Closed,
        draft: empty_draft(),
        name_error: None,
        attempts: 0,
        secret: None,
        open_id: None,
        holding_id: None,
        made: 0,
        spoken: String::new(),
    }
}

pub fn masked_key_of(environment: Environment, tail: &str) -> String {
    let word = environment.value();
    format!("tw_{word}_…{tail}")
}

fn key_by_id<'a>(state: &'a KeysState, id: &str) -> Option<&'a ApiKey> {
    state.keys.iter().find(|key| key.id == id)
}

fn is_name_taken(state: &KeysState, name: &str) -> bool {
    let lowered = name.to_lowercase();
    state
        .keys
        .iter()
        .any(|key| key.name.to_lowercase() == lowered)
}

fn name_problem_of(state: &KeysState, name: &str) -> Option<String> {
    if name.is_empty() {
        return Some("Name the key so you can tell where it is used".to_string());
    }
    if is_name_taken(state, name) {
        return Some(format!("A key named {name} already exists"));
    }
    None
}

fn create_opened(state: &KeysState) -> KeysState {
    if state.status != CreateStatus::Closed {
        return state.clone();
    }
    KeysState {
        status: CreateStatus::Editing,
        draft: empty_draft(),
        name_error: None,
        spoken: "New key form opened".to_string(),
        ..state.clone()
    }
}

fn create_closed(state: &KeysState) -> KeysState {
    if state.status != CreateStatus::Editing {
        return state.clone();
    }
    KeysState {
        status: CreateStatus::Closed,
        name_error: None,
        spoken: String::new(),
        ..state.clone()
    }
}

fn with_draft(state: &KeysState, change: impl FnOnce(&mut Draft)) -> KeysState {
    let mut next = state.clone();
    if state.status != CreateStatus::Editing {
        return next;
    }
    change(&mut next.draft);
    next
}

fn named(state: &KeysState, value: &str) -> KeysState {
    let next = with_draft(state, |draft| draft.name = value.to_string());
    KeysState {
        name_error: None,
        ..next
    }
}

fn create_submitted(state: &KeysState) -> KeysState {
    if state.status != CreateStatus::Editing {
        return state.clone();
    }
    let name = state.draft.name.trim();
    let problem = name_problem_of(state, name);
    if let Some(problem) = problem {
        return KeysState {
            name_error: Some(problem.clone()),
            attempts: state.attempts + 1,
            spoken: problem,
            ..state.clone()
        };
    }
    KeysState {
        status: CreateStatus::Creating,
        spoken: "Creating the key".to_string(),
        ..state.clone()
    }
}

fn secret_suffix_of(made: usize) -> &'static str {
    let index = made % SAMPLE_SECRETS.len();
    SAMPLE_SECRETS[index]
}

/// The last four characters of a sample secret, which are plain ASCII.
fn tail_of(suffix: &'static str) -> &'static str {
    let start = suffix.len() - 4;
    &suffix[start..]
}

fn key_created(state: &KeysState) -> KeysState {
    if state.status != CreateStatus::Creating {
        return state.clone();
    }
    let draft = &state.draft;
    let made = state.made + 1;
    let suffix = secret_suffix_of(state.made);
    let name = draft.name.trim().to_string();
    let word = draft.environment.value();
    let key = ApiKey {
        id: format!("made-{made}"),
        name: name.clone(),
        environment: draft.environment,
        tail: tail_of(suffix),
        created_on: TODAY,
        created_by: YOU,
        last_used: "never",
        idle_days: None,
        spend_cents: 0,
        access: draft.access,
        requests: [0; 14],
    };
    let secret = Secret {
        key_id: key.id.clone(),
        name: name.clone(),
        value: format!("tw_{word}_{suffix}"),
        is_copied: false,
    };
    let mut next_keys = vec![key];
    next_keys.extend(state.keys.iter().cloned());
    KeysState {
        keys: next_keys,
        status: CreateStatus::Revealed,
        secret: Some(secret),
        made,
        spoken: format!("{name} created. Copy the key now: it is shown once"),
        ..state.clone()
    }
}

fn secret_copied(state: &KeysState) -> KeysState {
    let Some(secret) = &state.secret else {
        return state.clone();
    };
    let copied = Secret {
        is_copied: true,
        ..secret.clone()
    };
    KeysState {
        secret: Some(copied),
        spoken: "Key copied".to_string(),
        ..state.clone()
    }
}

fn secret_hidden(state: &KeysState) -> KeysState {
    if state.status != CreateStatus::Revealed {
        return state.clone();
    }
    KeysState {
        status: CreateStatus::Closed,
        secret: None,
        spoken: "Key hidden. Only its last four characters stay visible".to_string(),
        ..state.clone()
    }
}

fn toggled_id(open_id: &Option<String>, id: &str) -> Option<String> {
    let is_open = open_id.as_deref() == Some(id);
    if is_open {
        return None;
    }
    Some(id.to_string())
}

/// Revoking a key whose secret is still on screen takes the secret away with it.
fn secret_after_revoke_of(state: &KeysState, id: &str) -> (CreateStatus, Option<Secret>) {
    let is_showing_it = state
        .secret
        .as_ref()
        .is_some_and(|secret| secret.key_id == id);
    if is_showing_it {
        return (CreateStatus::Closed, None);
    }
    (state.status, state.secret.clone())
}

fn open_id_after_revoke_of(open_id: &Option<String>, id: &str) -> Option<String> {
    let is_open = open_id.as_deref() == Some(id);
    if is_open {
        return None;
    }
    open_id.clone()
}

fn revoked(state: &KeysState, id: &str) -> KeysState {
    let Some(key) = key_by_id(state, id) else {
        return state.clone();
    };
    let spoken = format!(
        "{} revoked. Apps that use it can no longer call the API",
        key.name
    );
    let kept_keys: Vec<ApiKey> = state
        .keys
        .iter()
        .filter(|candidate| candidate.id != id)
        .cloned()
        .collect();
    let (status, secret) = secret_after_revoke_of(state, id);
    KeysState {
        keys: kept_keys,
        status,
        secret,
        open_id: open_id_after_revoke_of(&state.open_id, id),
        holding_id: None,
        spoken,
        ..state.clone()
    }
}

fn used_key_of(key: &ApiKey, id: &str, cents: u32) -> ApiKey {
    let is_match = key.id == id;
    let is_live = key.environment == Environment::Live;
    let is_live_match = is_match && is_live;
    if !is_live_match {
        return key.clone();
    }
    ApiKey {
        spend_cents: key.spend_cents + cents,
        last_used: "just now",
        ..key.clone()
    }
}

/// Test keys call a sandbox that costs nothing.
fn used(state: &KeysState, id: &str, cents: u32) -> KeysState {
    let next_keys: Vec<ApiKey> = state
        .keys
        .iter()
        .map(|key| used_key_of(key, id, cents))
        .collect();
    KeysState {
        keys: next_keys,
        ..state.clone()
    }
}

pub fn reducer(state: &KeysState, action: &KeysAction) -> KeysState {
    match action {
        KeysAction::CreateOpened => create_opened(state),
        KeysAction::CreateClosed => create_closed(state),
        KeysAction::Named { value } => named(state, value),
        KeysAction::EnvironmentPicked { environment } => {
            with_draft(state, |draft| draft.environment = *environment)
        }
        KeysAction::AccessPicked { access } => with_draft(state, |draft| draft.access = *access),
        KeysAction::CreateSubmitted => create_submitted(state),
        KeysAction::KeyCreated => key_created(state),
        KeysAction::SecretCopied => secret_copied(state),
        KeysAction::CopyFailed => KeysState {
            spoken: "Copy did not work. Select the key and copy it".to_string(),
            ..state.clone()
        },
        KeysAction::SecretHidden => secret_hidden(state),
        KeysAction::RowToggled { id } => KeysState {
            open_id: toggled_id(&state.open_id, id),
            ..state.clone()
        },
        KeysAction::HoldStarted { id } => KeysState {
            holding_id: Some(id.clone()),
            ..state.clone()
        },
        KeysAction::Revoked { id } => revoked(state, id),
        KeysAction::Used { id, cents } => used(state, id, *cents),
    }
}

const KEY_MS: u64 = 55;

const TYPED_NAME: &str = "Analytics export";

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            SessionStep::new(after as f64, KeysAction::Named { value }).by(StepBy::Demo)
        })
        .collect()
}

fn toggled(id: &str) -> KeysAction {
    KeysAction::RowToggled { id: id.to_string() }
}

/// A key is made, copied and hidden, then the idle one is opened. That is where the page rests
/// under reduced motion: the idle marker and the Revoke a person would hold.
fn before_revoke() -> Vec<Step> {
    let read_only = KeysAction::AccessPicked {
        access: Access::Read,
    };
    [
        vec![
            SessionStep::new(1200.0, KeysAction::CreateOpened)
                .by(StepBy::Demo)
                .press("create"),
        ],
        typing_steps(TYPED_NAME, 500),
        vec![
            SessionStep::new(650.0, read_only).by(StepBy::Demo),
            SessionStep::new(700.0, KeysAction::CreateSubmitted)
                .by(StepBy::Demo)
                .press("submit"),
            SessionStep::new(CREATE_MS as f64, KeysAction::KeyCreated),
            SessionStep::new(1500.0, KeysAction::SecretCopied)
                .by(StepBy::Demo)
                .press("copy"),
            SessionStep::new(
                900.0,
                KeysAction::Used {
                    id: "production",
                    cents: 42,
                },
            ),
            SessionStep::new(1100.0, KeysAction::SecretHidden)
                .by(StepBy::Demo)
                .press("hide"),
            SessionStep::new(1100.0, toggled("old-import"))
                .by(StepBy::Demo)
                .press("row-old-import"),
        ],
    ]
    .concat()
}

pub fn script() -> Vec<Step> {
    let hold = KeysAction::HoldStarted {
        id: "old-import".to_string(),
    };
    let revoke = KeysAction::Revoked {
        id: "old-import".to_string(),
    };
    [
        before_revoke(),
        vec![
            SessionStep::new(1600.0, hold).by(StepBy::Demo),
            SessionStep::new(HOLD_MS as f64, revoke).by(StepBy::Demo),
            SessionStep::new(
                1300.0,
                KeysAction::Used {
                    id: "production",
                    cents: 31,
                },
            ),
        ],
    ]
    .concat()
}

fn end_of(steps: &[Step]) -> KeysState {
    let mut state = initial();
    for step in steps {
        state = reducer(&state, &step.action);
    }
    state
}

pub fn resting() -> KeysState {
    let steps = before_revoke();
    let end = end_of(&steps);
    KeysState {
        spoken: String::new(),
        ..end
    }
}
