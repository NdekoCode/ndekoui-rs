use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{Fields, RoleId, STEPS, SourceId, StepId, empty_fields, index_of_step, step_of};
use super::validate::{Errors, FieldName, committed_invites, errors_of, first_error_of, slug_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FinishStatus {
    Idle,
    Creating,
    Created,
}

#[derive(Clone, PartialEq)]
pub struct WizardState {
    pub step: StepId,
    /// The furthest step reached: the stepper lets a person go back to any
    /// step up to it.
    pub furthest: usize,
    pub fields: Fields,
    pub errors: Errors,
    /// Counts the refused entries, so a message that comes back arrives
    /// again.
    pub attempts: u32,
    /// Counts the changes of step. The first step is there when the page
    /// loads; the next ones fade in.
    pub moves: u32,
    pub skipped: Vec<StepId>,
    /// True after Edit on the review: the step then leads straight back to
    /// the review.
    pub is_returning: bool,
    pub finish: FinishStatus,
    pub spoken: String,
}

/// The fields a person types into.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextField {
    Name,
    Slug,
    Connection,
    InviteDraft,
}

#[derive(Clone, PartialEq)]
pub enum WizardAction {
    Typed(TextField, String),
    SourcePicked(SourceId),
    RolePicked(RoleId),
    InviteCommitted,
    InviteRemoved(String),
    NextPressed,
    SkipPressed,
    BackPressed,
    Jumped(StepId),
    FinishPressed,
    Created,
    Restarted,
}

type Step = SessionStep<WizardState, WizardAction>;

pub const TOTAL: usize = STEPS.len();

pub fn initial() -> WizardState {
    WizardState {
        step: "workspace",
        furthest: 0,
        fields: empty_fields(),
        errors: Errors::new(),
        attempts: 0,
        moves: 0,
        skipped: Vec::new(),
        is_returning: false,
        finish: FinishStatus::Idle,
        spoken: String::new(),
    }
}

fn without_error(errors: &Errors, field: FieldName) -> Errors {
    let mut next = errors.clone();
    next.remove(&field);
    next
}

/// The address follows the name until a person writes it themselves.
fn name_typed(state: &WizardState, value: &str) -> WizardState {
    let errors = without_error(&state.errors, FieldName::Name);
    if state.fields.is_slug_edited {
        let fields = Fields {
            name: value.to_string(),
            ..state.fields.clone()
        };
        return WizardState {
            errors,
            fields,
            ..state.clone()
        };
    }
    let fields = Fields {
        name: value.to_string(),
        slug: slug_of(value),
        ..state.fields.clone()
    };
    let errors = without_error(&errors, FieldName::Slug);
    WizardState {
        fields,
        errors,
        ..state.clone()
    }
}

fn slug_typed(state: &WizardState, value: &str) -> WizardState {
    let fields = Fields {
        slug: value.to_string(),
        is_slug_edited: true,
        ..state.fields.clone()
    };
    let errors = without_error(&state.errors, FieldName::Slug);
    WizardState {
        fields,
        errors,
        ..state.clone()
    }
}

fn connection_typed(state: &WizardState, value: &str) -> WizardState {
    let fields = Fields {
        connection: value.to_string(),
        ..state.fields.clone()
    };
    let errors = without_error(&state.errors, FieldName::Connection);
    WizardState {
        fields,
        errors,
        ..state.clone()
    }
}

fn invite_draft_typed(state: &WizardState, value: &str) -> WizardState {
    let fields = Fields {
        invite_draft: value.to_string(),
        ..state.fields.clone()
    };
    let errors = without_error(&state.errors, FieldName::Invites);
    WizardState {
        fields,
        errors,
        ..state.clone()
    }
}

fn typed(state: &WizardState, field: TextField, value: &str) -> WizardState {
    match field {
        TextField::Name => name_typed(state, value),
        TextField::Slug => slug_typed(state, value),
        TextField::Connection => connection_typed(state, value),
        TextField::InviteDraft => invite_draft_typed(state, value),
    }
}

/// What is said of a refusal: the message of the first field at fault.
fn message_of(errors: &Errors) -> String {
    let Some((_, message)) = first_error_of(errors) else {
        return String::new();
    };
    message
}

fn refused(state: WizardState, errors: Errors) -> WizardState {
    let spoken = message_of(&errors);
    let attempts = state.attempts + 1;
    WizardState {
        errors,
        attempts,
        spoken,
        ..state
    }
}

/// What the address box holds becomes addresses. What cannot be one stays
/// in the box, with the reason.
fn invite_committed(state: &WizardState) -> WizardState {
    let committed = committed_invites(&state.fields);
    let fields = Fields {
        invites: committed.invites,
        invite_draft: committed.invite_draft,
        ..state.fields.clone()
    };
    let next = WizardState {
        fields,
        ..state.clone()
    };
    if let Some(error) = committed.error {
        let mut errors = Errors::new();
        errors.insert(FieldName::Invites, error);
        return refused(next, errors);
    }
    let errors = without_error(&state.errors, FieldName::Invites);
    WizardState { errors, ..next }
}

fn invite_removed(state: &WizardState, address: &str) -> WizardState {
    let mut next = state.clone();
    next.fields.invites.retain(|candidate| candidate != address);
    next
}

fn entered(state: WizardState, step: StepId) -> WizardState {
    let index = index_of_step(step);
    let title = step_of(step).title;
    let number = index + 1;
    let furthest = state.furthest.max(index);
    let moves = state.moves + 1;
    WizardState {
        step,
        furthest,
        errors: Errors::new(),
        moves,
        spoken: format!("Step {number} of {TOTAL}: {title}"),
        ..state
    }
}

/// Next leads to the step after this one, or straight back to the review a
/// person came from.
fn advanced(state: WizardState) -> WizardState {
    if state.is_returning {
        let state = WizardState {
            is_returning: false,
            ..state
        };
        return entered(state, "review");
    }
    let index = index_of_step(state.step);
    let Some(next) = STEPS.get(index + 1) else {
        return state;
    };
    entered(state, next.id)
}

struct Check {
    state: WizardState,
    /// The first field that keeps the step from being left, if any.
    refused_field: Option<FieldName>,
}

/// What Next finds when it looks at the step: an address still in the box
/// is read first, then the fields of the step are checked.
fn check_of(state: &WizardState) -> Check {
    let mut checked = state.clone();
    if state.step == "team" {
        checked = invite_committed(state);
        let has_bad_address = checked.errors.contains_key(&FieldName::Invites);
        if has_bad_address {
            return Check {
                state: checked,
                refused_field: Some(FieldName::Invites),
            };
        }
    }
    let errors = errors_of(checked.step, &checked.fields);
    let Some((field, _)) = first_error_of(&errors) else {
        return Check {
            state: checked,
            refused_field: None,
        };
    };
    Check {
        state: refused(checked, errors),
        refused_field: Some(field),
    }
}

fn is_editable(state: &WizardState) -> bool {
    state.finish == FinishStatus::Idle
}

fn next_pressed(state: &WizardState) -> WizardState {
    let is_on_review = state.step == "review";
    if is_on_review || !is_editable(state) {
        return state.clone();
    }
    let check = check_of(state);
    if check.refused_field.is_some() {
        return check.state;
    }
    let mut next = check.state;
    next.skipped.retain(|step| *step != state.step);
    advanced(next)
}

fn skip_pressed(state: &WizardState) -> WizardState {
    let is_optional = step_of(state.step).is_optional;
    let can_skip = is_optional && is_editable(state);
    if !can_skip {
        return state.clone();
    }
    let mut next = state.clone();
    next.skipped.retain(|step| *step != state.step);
    next.skipped.push(state.step);
    advanced(next)
}

fn back_pressed(state: &WizardState) -> WizardState {
    let index = index_of_step(state.step);
    let Some(previous_index) = index.checked_sub(1) else {
        return state.clone();
    };
    let Some(previous) = STEPS.get(previous_index) else {
        return state.clone();
    };
    if !is_editable(state) {
        return state.clone();
    }
    entered(state.clone(), previous.id)
}

/// The stepper and the Edit links of the review go to a step that was
/// already reached. Going back is free; going forward checks the step that
/// is left, as Next does. A step opened from the review leads back to it.
fn jumped(state: &WizardState, step: StepId) -> WizardState {
    let target = index_of_step(step);
    let current = index_of_step(state.step);
    let is_reached = target <= state.furthest;
    let is_elsewhere = target != current;
    let is_locked = !is_editable(state);
    if is_locked || !is_reached || !is_elsewhere {
        return state.clone();
    }
    if target < current {
        let is_from_review = state.step == "review";
        let is_returning = is_from_review || state.is_returning;
        let next = WizardState {
            is_returning,
            ..state.clone()
        };
        return entered(next, step);
    }
    let check = check_of(state);
    if check.refused_field.is_some() {
        return check.state;
    }
    let review_index = index_of_step("review");
    let is_returning = check.state.is_returning && target != review_index;
    let next = WizardState {
        is_returning,
        ..check.state
    };
    entered(next, step)
}

fn finish_pressed(state: &WizardState) -> WizardState {
    let is_on_review = state.step == "review";
    if !is_on_review || !is_editable(state) {
        return state.clone();
    }
    WizardState {
        finish: FinishStatus::Creating,
        spoken: String::from("Creating the workspace"),
        ..state.clone()
    }
}

fn created(state: &WizardState) -> WizardState {
    if state.finish != FinishStatus::Creating {
        return state.clone();
    }
    let name = state.fields.name.trim();
    let spoken = format!("{name} is ready");
    WizardState {
        finish: FinishStatus::Created,
        spoken,
        ..state.clone()
    }
}

fn source_picked(state: &WizardState, source: SourceId) -> WizardState {
    let mut next = state.clone();
    next.fields.source = Some(source);
    next.errors.remove(&FieldName::Source);
    next
}

fn role_picked(state: &WizardState, role: RoleId) -> WizardState {
    let mut next = state.clone();
    next.fields.role = role;
    next
}

fn restarted() -> WizardState {
    WizardState {
        spoken: String::from("A new setup starts"),
        ..initial()
    }
}

pub fn reducer(state: &WizardState, action: &WizardAction) -> WizardState {
    match action {
        WizardAction::Typed(field, value) => typed(state, *field, value),
        WizardAction::SourcePicked(source) => source_picked(state, source),
        WizardAction::RolePicked(role) => role_picked(state, role),
        WizardAction::InviteCommitted => invite_committed(state),
        WizardAction::InviteRemoved(address) => invite_removed(state, address),
        WizardAction::NextPressed => next_pressed(state),
        WizardAction::SkipPressed => skip_pressed(state),
        WizardAction::BackPressed => back_pressed(state),
        WizardAction::Jumped(step) => jumped(state, step),
        WizardAction::FinishPressed => finish_pressed(state),
        WizardAction::Created => created(state),
        WizardAction::Restarted => restarted(),
    }
}

/// How long the workspace takes to be created.
pub const CREATE_MS: u64 = 1300;

const KEY_MS: u64 = 45;

const NAME: &str = "Solway Books";

const ADDRESS: &str = "ines@solwaybooks.example";

fn typing_steps(field: TextField, text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, value) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, start_after, KEY_MS);
        let action = WizardAction::Typed(field, value);
        let step = SessionStep::new(after as f64, action).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

fn demo(after: f64, action: WizardAction, press: &'static str) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(press)
}

fn next(after: f64) -> Step {
    demo(after, WizardAction::NextPressed, "next")
}

/// A person does everything in a wizard, so every step is the
/// demonstration's: it names the workspace, is refused once on the data
/// source and picks one, skips the team, comes back to it from the review
/// with Edit and adds an address. The review that follows is where the
/// wizard rests.
fn filling() -> Vec<Step> {
    let mut steps = typing_steps(TextField::Name, NAME, 1200);
    steps.extend([
        next(700.0),
        next(1500.0),
        demo(
            1500.0,
            WizardAction::SourcePicked("postgresql"),
            "source-postgresql",
        ),
        next(1100.0),
        demo(1600.0, WizardAction::SkipPressed, "skip"),
        demo(1900.0, WizardAction::Jumped("team"), "edit-team"),
    ]);
    steps.extend(typing_steps(TextField::InviteDraft, ADDRESS, 900));
    steps.extend([
        demo(500.0, WizardAction::InviteCommitted, "add-invite"),
        next(1000.0),
    ]);
    steps
}

/// The workspace is created on its own once the button is pressed, whoever
/// pressed it.
pub fn script() -> Vec<Step> {
    let mut steps = filling();
    let creation = SessionStep::new(CREATE_MS as f64, WizardAction::Created);
    steps.extend([
        demo(2000.0, WizardAction::FinishPressed, "finish"),
        creation,
    ]);
    steps
}

/// Under reduced motion the review lists the three things the wizard will
/// create.
pub fn resting() -> WizardState {
    let mut state = initial();
    for step in filling() {
        state = reducer(&state, &step.action);
    }
    WizardState {
        spoken: String::new(),
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 3600.0;
