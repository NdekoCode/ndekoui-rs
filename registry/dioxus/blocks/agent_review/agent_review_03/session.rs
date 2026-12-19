use std::collections::HashMap;

use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::ui::morph_button::MorphState;

use super::data::{ExtractField, FIELDS, FieldId, is_low_confidence};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtractTab {
    Fields,
    Json,
    Schema,
}

impl ExtractTab {
    pub fn value(self) -> &'static str {
        match self {
            Self::Fields => "fields",
            Self::Json => "json",
            Self::Schema => "schema",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReviewStatus {
    Pending,
    Confirmed,
    Edited,
}

#[derive(Clone, PartialEq)]
pub struct ExtractState {
    pub shown: usize,
    pub page: u8,
    pub tab: ExtractTab,
    /// The field the demonstration points at; a person's own pointer wins
    /// over it.
    pub pointed: Option<FieldId>,
    pub review: HashMap<FieldId, ReviewStatus>,
    pub edits: HashMap<FieldId, String>,
    pub save: MorphState,
}

#[derive(Clone)]
pub enum ExtractAction {
    Read,
    Page(u8),
    Tab(ExtractTab),
    Pointed(Option<FieldId>),
    Confirmed(FieldId),
    Edited(FieldId, String),
    Saving,
    Saved,
}

type Step = SessionStep<ExtractState, ExtractAction>;

pub fn initial() -> ExtractState {
    ExtractState {
        shown: 0,
        page: 1,
        tab: ExtractTab::Fields,
        pointed: None,
        review: HashMap::new(),
        edits: HashMap::new(),
        save: MorphState::Idle,
    }
}

pub fn review_of(state: &ExtractState, id: FieldId) -> ReviewStatus {
    let review = state.review.get(&id);
    let Some(review) = review else {
        return ReviewStatus::Pending;
    };
    *review
}

/// The value a person kept for `field`, or the one read from the page.
pub fn value_of(state: &ExtractState, field: &ExtractField) -> String {
    let edit = state.edits.get(&field.id);
    let Some(edit) = edit else {
        return field.value.to_string();
    };
    edit.clone()
}

fn is_pending(state: &ExtractState, field: &ExtractField) -> bool {
    let is_flagged = is_low_confidence(field);
    let is_unreviewed = review_of(state, field.id) == ReviewStatus::Pending;
    is_flagged && is_unreviewed
}

/// How many values read with low confidence still wait for a person.
pub fn pending_count_of(state: &ExtractState) -> usize {
    FIELDS
        .iter()
        .filter(|field| is_pending(state, field))
        .count()
}

pub fn is_reading_done(state: &ExtractState) -> bool {
    state.shown >= FIELDS.len()
}

/// The viewer follows the page the agent is reading.
fn read(state: &ExtractState) -> ExtractState {
    let field = FIELDS.get(state.shown);
    let Some(field) = field else {
        return state.clone();
    };
    ExtractState {
        shown: state.shown + 1,
        page: field.page,
        ..state.clone()
    }
}

fn saving(state: &ExtractState) -> ExtractState {
    let has_pending = pending_count_of(state) > 0;
    let can_save = is_reading_done(state) && !has_pending;
    let is_idle = state.save == MorphState::Idle;
    let should_save = can_save && is_idle;
    if !should_save {
        return state.clone();
    }
    ExtractState {
        save: MorphState::Busy,
        ..state.clone()
    }
}

fn saved(state: &ExtractState) -> ExtractState {
    if state.save != MorphState::Busy {
        return state.clone();
    }
    ExtractState {
        save: MorphState::Done,
        ..state.clone()
    }
}

fn reviewed(state: &ExtractState, id: FieldId, status: ReviewStatus) -> ExtractState {
    let mut review = state.review.clone();
    review.insert(id, status);
    ExtractState {
        review,
        ..state.clone()
    }
}

fn edited(state: &ExtractState, id: FieldId, value: &str) -> ExtractState {
    let mut next = reviewed(state, id, ReviewStatus::Edited);
    next.edits.insert(id, value.to_string());
    next
}

pub fn reducer(state: &ExtractState, action: &ExtractAction) -> ExtractState {
    match action {
        ExtractAction::Read => read(state),
        ExtractAction::Page(page) => ExtractState {
            page: *page,
            ..state.clone()
        },
        ExtractAction::Tab(tab) => ExtractState {
            tab: *tab,
            ..state.clone()
        },
        ExtractAction::Pointed(id) => ExtractState {
            pointed: *id,
            ..state.clone()
        },
        ExtractAction::Confirmed(id) => reviewed(state, *id, ReviewStatus::Confirmed),
        ExtractAction::Edited(id, value) => edited(state, *id, value),
        ExtractAction::Saving => saving(state),
        ExtractAction::Saved => saved(state),
    }
}

fn delay_of_read(index: usize) -> f64 {
    if index == 0 {
        return 1100.0;
    }
    520.0
}

fn read_step(index: usize) -> Step {
    let after = delay_of_read(index);
    SessionStep::new(after, ExtractAction::Read)
}

fn is_reviewed(id: FieldId) -> impl Fn(&ExtractState) -> bool + Send + Sync + 'static {
    move |state: &ExtractState| review_of(state, id) != ReviewStatus::Pending
}

fn pointing(after: f64, id: Option<FieldId>) -> Step {
    SessionStep::new(after, ExtractAction::Pointed(id)).by(StepBy::Demo)
}

fn confirming(id: FieldId, press: &'static str) -> Step {
    SessionStep::new(DECIDE_AFTER_MS, ExtractAction::Confirmed(id))
        .by(StepBy::Person)
        .press(press)
        .answered_when(is_reviewed(id))
}

pub const SAVE_MS: u64 = 900;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

pub fn script() -> Vec<Step> {
    let mut steps: Vec<Step> = (0..FIELDS.len()).map(read_step).collect();
    steps.extend([
        pointing(900.0, Some(FieldId::Total)),
        pointing(1700.0, Some(FieldId::PaymentTerms)),
        confirming(FieldId::PaymentTerms, "confirm-payment_terms"),
        pointing(500.0, Some(FieldId::DeliveryDate)),
        confirming(FieldId::DeliveryDate, "confirm-delivery_date"),
        pointing(500.0, None),
        SessionStep::new(1300.0, ExtractAction::Saving)
            .by(StepBy::Demo)
            .press("accept"),
        SessionStep::new(SAVE_MS as f64, ExtractAction::Saved),
    ]);
    steps
}

pub fn resting() -> ExtractState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    state
}

pub const LOOP_AFTER_MS: f64 = 3200.0;
