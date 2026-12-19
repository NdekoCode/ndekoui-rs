use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{
    CODE_LENGTH, PREVIEW_CODE, PROVIDERS, Provider, ProviderId, Workspace, workspaces,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AuthStep {
    Start,
    Code,
    Workspace,
    Opening,
    Done,
}

#[derive(Clone, PartialEq)]
pub struct AuthState {
    pub step: AuthStep,
    pub email: String,
    pub email_error: Option<String>,
    pub is_sending: bool,
    /// The provider whose button is waiting for the person to come back.
    pub connecting: Option<ProviderId>,
    /// Who the person is signed in as, once they are.
    pub account: String,
    pub code: String,
    pub code_error: Option<String>,
    pub is_checking: bool,
    pub is_resent: bool,
    pub workspaces: Vec<Workspace>,
    pub picked_id: Option<String>,
    pub is_creating: bool,
    pub new_name: String,
    pub new_name_error: Option<String>,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum AuthAction {
    EmailTyped { value: String },
    CodeRequested,
    CodeSent,
    ProviderPressed { id: ProviderId },
    ProviderReturned { id: ProviderId },
    CodeTyped { value: String },
    CodeSubmitted,
    CodeChecked,
    ResendPressed,
    ResendFaded,
    Restarted,
    WorkspacePicked { id: String },
    Opened,
    CreateToggled,
    NewNameTyped { value: String },
    CreateSubmitted,
    SwitchPressed,
}

type Step = SessionStep<AuthState, AuthAction>;

/// How long the email with the code takes to leave.
pub const SEND_MS: u64 = 900;

/// How long a code takes to be checked.
pub const CHECK_MS: u64 = 800;

/// How long a provider takes to send the person back.
pub const PROVIDER_MS: u64 = 1100;

/// How long a workspace takes to open.
pub const OPEN_MS: u64 = 1400;

/// How long "New code sent" stays on the button.
pub const RESENT_MS: u64 = 1600;

pub const LOOP_AFTER_MS: f64 = 3000.0;

const SIGNED_IN: &str = "Signed in. Pick a workspace";

const MISMATCH: &str = "That code does not match. Check the latest email or send a new one";

pub fn initial() -> AuthState {
    AuthState {
        step: AuthStep::Start,
        email: String::new(),
        email_error: None,
        is_sending: false,
        connecting: None,
        account: String::new(),
        code: String::new(),
        code_error: None,
        is_checking: false,
        is_resent: false,
        workspaces: workspaces(),
        picked_id: None,
        is_creating: false,
        new_name: String::new(),
        new_name_error: None,
        spoken: String::new(),
    }
}

fn workspace_of<'a>(state: &'a AuthState, id: &str) -> Option<&'a Workspace> {
    state.workspaces.iter().find(|workspace| workspace.id == id)
}

/// The workspace the person picked or made, if any.
pub fn picked_of(state: &AuthState) -> Option<&Workspace> {
    let id = state.picked_id.as_deref()?;
    workspace_of(state, id)
}

fn provider_of(id: ProviderId) -> Option<&'static Provider> {
    PROVIDERS.iter().find(|provider| provider.id == id)
}

/// Some text, one `@`, and a domain of two or more parts joined by dots, none of them empty, with
/// no space anywhere.
fn is_email_like(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let has_no_local = local.is_empty();
    let has_second_at = domain.contains('@');
    if has_no_local || has_second_at {
        return false;
    }
    let parts: Vec<&str> = domain.split('.').collect();
    let has_two_parts = parts.len() > 1;
    let has_empty_part = parts.iter().any(|part| part.is_empty());
    has_two_parts && !has_empty_part
}

fn email_problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter your work email".to_string());
    }
    let is_valid = is_email_like(trimmed);
    if !is_valid {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

fn moved(state: AuthState, step: AuthStep, spoken: String) -> AuthState {
    AuthState {
        step,
        spoken,
        ..state
    }
}

fn is_busy(state: &AuthState) -> bool {
    let is_waiting = state.is_sending || state.is_checking;
    let is_connecting = state.connecting.is_some();
    is_waiting || is_connecting
}

fn code_requested(state: &AuthState) -> AuthState {
    let is_on_start = state.step == AuthStep::Start;
    let is_working = is_busy(state);
    if !is_on_start || is_working {
        return state.clone();
    }
    let problem = email_problem_of(&state.email);
    if let Some(problem) = problem {
        return AuthState {
            email_error: Some(problem.clone()),
            spoken: problem,
            ..state.clone()
        };
    }
    AuthState {
        is_sending: true,
        spoken: "Sending the code".to_string(),
        ..state.clone()
    }
}

fn code_sent(state: &AuthState) -> AuthState {
    if !state.is_sending {
        return state.clone();
    }
    let email = state.email.trim();
    let spoken = format!("Code sent to {email}");
    let next = AuthState {
        is_sending: false,
        code: String::new(),
        code_error: None,
        ..state.clone()
    };
    moved(next, AuthStep::Code, spoken)
}

fn provider_pressed(state: &AuthState, id: ProviderId) -> AuthState {
    let is_on_start = state.step == AuthStep::Start;
    let is_working = is_busy(state);
    if !is_on_start || is_working {
        return state.clone();
    }
    let Some(provider) = provider_of(id) else {
        return state.clone();
    };
    let spoken = format!("Waiting for {}", provider.name);
    AuthState {
        connecting: Some(id),
        spoken,
        ..state.clone()
    }
}

fn provider_returned(state: &AuthState, id: ProviderId) -> AuthState {
    let is_waiting = state.connecting == Some(id);
    let Some(provider) = provider_of(id) else {
        return state.clone();
    };
    if !is_waiting {
        return state.clone();
    }
    let next = AuthState {
        connecting: None,
        account: provider.account.to_string(),
        ..state.clone()
    };
    moved(next, AuthStep::Workspace, SIGNED_IN.to_string())
}

fn code_submitted(state: &AuthState) -> AuthState {
    let is_on_code = state.step == AuthStep::Code;
    if !is_on_code || state.is_checking {
        return state.clone();
    }
    let is_complete = state.code.len() == CODE_LENGTH;
    if !is_complete {
        let problem = format!("Enter the {CODE_LENGTH} digits from the email");
        return AuthState {
            code_error: Some(problem.clone()),
            spoken: problem,
            ..state.clone()
        };
    }
    AuthState {
        is_checking: true,
        spoken: "Checking the code".to_string(),
        ..state.clone()
    }
}

fn code_checked(state: &AuthState) -> AuthState {
    if !state.is_checking {
        return state.clone();
    }
    let is_right = state.code == PREVIEW_CODE;
    if !is_right {
        return AuthState {
            is_checking: false,
            code: String::new(),
            code_error: Some(MISMATCH.to_string()),
            spoken: MISMATCH.to_string(),
            ..state.clone()
        };
    }
    let account = state.email.trim().to_string();
    let next = AuthState {
        is_checking: false,
        account,
        ..state.clone()
    };
    moved(next, AuthStep::Workspace, SIGNED_IN.to_string())
}

/// The code being checked stays: clearing it would fail a check of the right code.
fn resend_pressed(state: &AuthState) -> AuthState {
    if state.is_checking {
        return state.clone();
    }
    AuthState {
        is_resent: true,
        code: String::new(),
        code_error: None,
        spoken: "A new code is on its way".to_string(),
        ..state.clone()
    }
}

fn restarted(state: &AuthState) -> AuthState {
    AuthState {
        email: state.email.clone(),
        spoken: "Sign in again".to_string(),
        ..initial()
    }
}

fn workspace_picked(state: &AuthState, id: &str) -> AuthState {
    let is_on_list = state.step == AuthStep::Workspace;
    let Some(workspace) = workspace_of(state, id) else {
        return state.clone();
    };
    if !is_on_list {
        return state.clone();
    }
    let spoken = format!("Opening {}", workspace.name);
    let next = AuthState {
        picked_id: Some(id.to_string()),
        is_creating: false,
        ..state.clone()
    };
    moved(next, AuthStep::Opening, spoken)
}

fn opened(state: &AuthState) -> AuthState {
    let is_opening = state.step == AuthStep::Opening;
    let Some(workspace) = picked_of(state) else {
        return state.clone();
    };
    if !is_opening {
        return state.clone();
    }
    let spoken = format!("You are in {}", workspace.name);
    moved(state.clone(), AuthStep::Done, spoken)
}

/// The name in lower case, each run of other characters than `a-z` and `0-9` made one dash,
/// with no dash at either end.
fn slug_of(name: &str) -> String {
    let lowered = name.to_lowercase();
    let mut slug = String::new();
    let mut has_gap = false;
    for character in lowered.chars() {
        let is_kept = character.is_ascii_alphanumeric();
        if !is_kept {
            has_gap = true;
            continue;
        }
        let needs_dash = has_gap && !slug.is_empty();
        if needs_dash {
            slug.push('-');
        }
        has_gap = false;
        slug.push(character);
    }
    slug
}

fn is_named(workspace: &Workspace, lowered: &str) -> bool {
    let name = workspace.name.to_lowercase();
    name == lowered
}

fn new_name_problem_of(state: &AuthState, name: &str) -> Option<String> {
    if name.is_empty() {
        return Some("Name the workspace, for example after your team".to_string());
    }
    let lowered = name.to_lowercase();
    let is_taken = state
        .workspaces
        .iter()
        .any(|workspace| is_named(workspace, &lowered));
    if is_taken {
        return Some(format!("You are already in {name}. Pick it above"));
    }
    None
}

/// A workspace made here has one member, the person, and opens straight away.
fn create_submitted(state: &AuthState) -> AuthState {
    let name = state.new_name.trim().to_string();
    let problem = new_name_problem_of(state, &name);
    if let Some(problem) = problem {
        return AuthState {
            new_name_error: Some(problem.clone()),
            spoken: problem,
            ..state.clone()
        };
    }
    let slug = slug_of(&name);
    let number = state.workspaces.len() + 1;
    let id = format!("{slug}-{number}");
    let spoken = format!("Creating and opening {name}");
    let workspace = Workspace {
        id: id.clone(),
        name,
        members: 1,
    };
    let mut workspaces = state.workspaces.clone();
    workspaces.push(workspace);
    let next = AuthState {
        workspaces,
        picked_id: Some(id),
        is_creating: false,
        new_name: String::new(),
        ..state.clone()
    };
    moved(next, AuthStep::Opening, spoken)
}

pub fn reducer(state: &AuthState, action: &AuthAction) -> AuthState {
    match action {
        AuthAction::EmailTyped { value } => AuthState {
            email: value.clone(),
            email_error: None,
            ..state.clone()
        },
        AuthAction::CodeRequested => code_requested(state),
        AuthAction::CodeSent => code_sent(state),
        AuthAction::ProviderPressed { id } => provider_pressed(state, *id),
        AuthAction::ProviderReturned { id } => provider_returned(state, *id),
        AuthAction::CodeTyped { value } => AuthState {
            code: value.clone(),
            code_error: None,
            ..state.clone()
        },
        AuthAction::CodeSubmitted => code_submitted(state),
        AuthAction::CodeChecked => code_checked(state),
        AuthAction::ResendPressed => resend_pressed(state),
        AuthAction::ResendFaded => AuthState {
            is_resent: false,
            ..state.clone()
        },
        AuthAction::Restarted => restarted(state),
        AuthAction::WorkspacePicked { id } => workspace_picked(state, id),
        AuthAction::Opened => opened(state),
        AuthAction::CreateToggled => AuthState {
            is_creating: !state.is_creating,
            new_name: String::new(),
            new_name_error: None,
            ..state.clone()
        },
        AuthAction::NewNameTyped { value } => AuthState {
            new_name: value.clone(),
            new_name_error: None,
            ..state.clone()
        },
        AuthAction::CreateSubmitted => create_submitted(state),
        AuthAction::SwitchPressed => moved(
            state.clone(),
            AuthStep::Workspace,
            "Pick a workspace".to_string(),
        ),
    }
}

const KEY_MS: u64 = 45;

const DIGIT_MS: u64 = 130;

const EMAIL: &str = "dana@tidewell.example";

fn email_steps(start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(EMAIL);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            SessionStep::new(after as f64, AuthAction::EmailTyped { value }).by(StepBy::Demo)
        })
        .collect()
}

fn code_steps(start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(PREVIEW_CODE);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, DIGIT_MS);
            SessionStep::new(after as f64, AuthAction::CodeTyped { value }).by(StepBy::Demo)
        })
        .collect()
}

/// The email, the code it brings, then the workspaces. That is where the page rests under reduced
/// motion: signed in, every workspace and the way to make one in sight.
fn to_workspaces() -> Vec<Step> {
    [
        email_steps(1200),
        vec![
            SessionStep::new(450.0, AuthAction::CodeRequested)
                .by(StepBy::Demo)
                .press("send"),
            SessionStep::new(SEND_MS as f64, AuthAction::CodeSent),
        ],
        code_steps(1100),
        vec![
            SessionStep::new(450.0, AuthAction::CodeSubmitted)
                .by(StepBy::Demo)
                .press("sign-in"),
            SessionStep::new(CHECK_MS as f64, AuthAction::CodeChecked),
        ],
    ]
    .concat()
}

/// Signs in by email and code, then opens the first workspace.
pub fn script() -> Vec<Step> {
    let pick = AuthAction::WorkspacePicked {
        id: "brightmoor".to_string(),
    };
    [
        to_workspaces(),
        vec![
            SessionStep::new(1700.0, pick)
                .by(StepBy::Demo)
                .press("workspace-brightmoor"),
            SessionStep::new(OPEN_MS as f64, AuthAction::Opened),
        ],
    ]
    .concat()
}

fn end_of(steps: &[Step]) -> AuthState {
    let mut state = initial();
    for step in steps {
        state = reducer(&state, &step.action);
    }
    state
}

pub fn resting() -> AuthState {
    let steps = to_workspaces();
    let end = end_of(&steps);
    AuthState {
        spoken: String::new(),
        ..end
    }
}
