use std::collections::BTreeMap;

use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{
    Card, CardBrand, METERS, MeterId, PLANS, Plan, PlanId, RENEWAL_DATE, starting_card,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadStatus {
    Idle,
    Busy,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardField {
    Number,
    Expiry,
    Cvc,
}

impl CardField {
    /// The field's name in data attributes.
    pub fn value(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Expiry => "expiry",
            Self::Cvc => "cvc",
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct CardDraft {
    pub number: String,
    pub expiry: String,
    pub cvc: String,
}

impl CardDraft {
    fn with(&self, field: CardField, value: String) -> Self {
        let mut next = self.clone();
        match field {
            CardField::Number => next.number = value,
            CardField::Expiry => next.expiry = value,
            CardField::Cvc => next.cvc = value,
        }
        next
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct CardErrors {
    number: Option<String>,
    expiry: Option<String>,
    cvc: Option<String>,
}

impl CardErrors {
    /// The refusal of one field, if it has one.
    pub fn of(&self, field: CardField) -> Option<String> {
        let error = match field {
            CardField::Number => &self.number,
            CardField::Expiry => &self.expiry,
            CardField::Cvc => &self.cvc,
        };
        error.clone()
    }

    fn without(&self, field: CardField) -> Self {
        let mut next = self.clone();
        match field {
            CardField::Number => next.number = None,
            CardField::Expiry => next.expiry = None,
            CardField::Cvc => next.cvc = None,
        }
        next
    }
}

/// What each meter used this month.
#[derive(Clone, Copy, PartialEq)]
pub struct Used {
    pub seats: f64,
    storage: f64,
    runs: f64,
}

impl Used {
    /// What one meter used.
    pub fn of(self, id: MeterId) -> f64 {
        match id {
            MeterId::Seats => self.seats,
            MeterId::Storage => self.storage,
            MeterId::Runs => self.runs,
        }
    }

    fn with(self, id: MeterId, value: f64) -> Self {
        let mut next = self;
        match id {
            MeterId::Seats => next.seats = value,
            MeterId::Storage => next.storage = value,
            MeterId::Runs => next.runs = value,
        }
        next
    }
}

#[derive(Clone, PartialEq)]
pub struct BillingState {
    pub plan_id: PlanId,
    /// The plan ends with its term instead of renewing.
    pub is_cancelling: bool,
    pub is_confirming_cancel: bool,
    pub is_choosing_plan: bool,
    pub picked_plan_id: PlanId,
    pub is_switching_plan: bool,
    pub used: Used,
    pub card: Card,
    pub is_editing_card: bool,
    pub card_draft: CardDraft,
    pub card_errors: CardErrors,
    /// Counts the refused saves, so a message that comes back nudges again.
    pub card_attempts: u32,
    pub is_saving_card: bool,
    pub downloads: BTreeMap<&'static str, DownloadStatus>,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum BillingAction {
    ChooserToggled,
    PlanPicked { plan_id: PlanId },
    SwitchPressed,
    PlanSwitched,
    CancelAsked,
    CancelKept,
    CancelConfirmed,
    Resumed,
    UsageAdded { id: MeterId, amount: f64 },
    CardEditToggled,
    CardTyped { field: CardField, value: String },
    CardSavePressed,
    CardSaved,
    DownloadStarted { id: &'static str },
    DownloadDone { id: &'static str },
    DownloadFaded { id: &'static str },
}

type Step = SessionStep<BillingState, BillingAction>;

/// How long a change of plan takes to apply.
pub const SWITCH_MS: u64 = 900;

/// How long a new card takes to be checked.
pub const SAVE_CARD_MS: u64 = 900;

/// How long an invoice takes to be prepared.
pub const DOWNLOAD_MS: u64 = 700;

/// How long Downloaded stays before the button is ready again.
pub const DOWNLOADED_MS: u64 = 1600;

pub const LOOP_AFTER_MS: f64 = 3000.0;

const FIELD_ORDER: [CardField; 3] = [CardField::Number, CardField::Expiry, CardField::Cvc];

/// The month the sample lives in: a card that ends before it has expired.
const THIS_YEAR: u32 = 26;

const THIS_MONTH: u32 = 11;

const SHOWN_INVOICE: &str = "TW-2611";

fn used_of() -> Used {
    let mut used = Used {
        seats: 0.0,
        storage: 0.0,
        runs: 0.0,
    };
    for meter in METERS {
        used = used.with(meter.id, meter.used);
    }
    used
}

pub fn initial() -> BillingState {
    BillingState {
        plan_id: PlanId::Team,
        is_cancelling: false,
        is_confirming_cancel: false,
        is_choosing_plan: false,
        picked_plan_id: PlanId::Team,
        is_switching_plan: false,
        used: used_of(),
        card: starting_card(),
        is_editing_card: false,
        card_draft: CardDraft::default(),
        card_errors: CardErrors::default(),
        card_attempts: 0,
        is_saving_card: false,
        downloads: BTreeMap::new(),
        spoken: String::new(),
    }
}

pub fn plan_of(plan_id: PlanId) -> Plan {
    let found = PLANS.iter().find(|candidate| candidate.id == plan_id);
    let plan = found.copied();
    plan.unwrap_or(PLANS[0])
}

/// A plan with fewer seats than the people already in the workspace cannot be picked.
pub fn is_too_small(plan_id: PlanId, seats_used: f64) -> bool {
    let seats = plan_of(plan_id).seats;
    f64::from(seats) < seats_used
}

/// Where one invoice's download stands.
pub fn download_status_of(
    downloads: &BTreeMap<&'static str, DownloadStatus>,
    id: &str,
) -> DownloadStatus {
    let found = downloads.get(id);
    let status = found.copied();
    status.unwrap_or(DownloadStatus::Idle)
}

fn chooser_toggled(state: &BillingState) -> BillingState {
    if state.is_switching_plan {
        return state.clone();
    }
    BillingState {
        is_choosing_plan: !state.is_choosing_plan,
        picked_plan_id: state.plan_id,
        is_confirming_cancel: false,
        ..state.clone()
    }
}

fn plan_picked(state: &BillingState, plan_id: PlanId) -> BillingState {
    let is_blocked = is_too_small(plan_id, state.used.seats);
    if is_blocked {
        return state.clone();
    }
    BillingState {
        picked_plan_id: plan_id,
        ..state.clone()
    }
}

fn switch_pressed(state: &BillingState) -> BillingState {
    let is_same_plan = state.picked_plan_id == state.plan_id;
    if is_same_plan {
        return state.clone();
    }
    let name = plan_of(state.picked_plan_id).name;
    BillingState {
        is_switching_plan: true,
        spoken: format!("Switching to the {name} plan"),
        ..state.clone()
    }
}

/// Picking a plan also answers a pending cancellation: the new plan renews.
fn plan_switched(state: &BillingState) -> BillingState {
    if !state.is_switching_plan {
        return state.clone();
    }
    let name = plan_of(state.picked_plan_id).name;
    BillingState {
        plan_id: state.picked_plan_id,
        is_switching_plan: false,
        is_choosing_plan: false,
        is_cancelling: false,
        spoken: format!("You are on the {name} plan from now on"),
        ..state.clone()
    }
}

fn cancel_asked(state: &BillingState) -> BillingState {
    let is_paid = plan_of(state.plan_id).price > 0;
    let can_cancel = is_paid && !state.is_cancelling;
    if !can_cancel {
        return state.clone();
    }
    BillingState {
        is_confirming_cancel: true,
        is_choosing_plan: false,
        spoken: "Confirm below to cancel the subscription".to_string(),
        ..state.clone()
    }
}

fn cancel_confirmed(state: &BillingState) -> BillingState {
    if !state.is_confirming_cancel {
        return state.clone();
    }
    let name = plan_of(state.plan_id).name;
    BillingState {
        is_cancelling: true,
        is_confirming_cancel: false,
        spoken: format!("{name} plan cancelled. It stays active until {RENEWAL_DATE}"),
        ..state.clone()
    }
}

fn resumed(state: &BillingState) -> BillingState {
    if !state.is_cancelling {
        return state.clone();
    }
    let name = plan_of(state.plan_id).name;
    BillingState {
        is_cancelling: false,
        spoken: format!("{name} plan resumed. It renews on {RENEWAL_DATE}"),
        ..state.clone()
    }
}

fn usage_added(state: &BillingState, id: MeterId, amount: f64) -> BillingState {
    let total = state.used.of(id) + amount;
    BillingState {
        used: state.used.with(id, total),
        ..state.clone()
    }
}

fn card_edit_toggled(state: &BillingState) -> BillingState {
    if state.is_saving_card {
        return state.clone();
    }
    BillingState {
        is_editing_card: !state.is_editing_card,
        card_draft: CardDraft::default(),
        card_errors: CardErrors::default(),
        ..state.clone()
    }
}

fn card_typed(state: &BillingState, field: CardField, value: &str) -> BillingState {
    BillingState {
        card_draft: state.card_draft.with(field, value.to_string()),
        card_errors: state.card_errors.without(field),
        ..state.clone()
    }
}

fn digits_of(value: &str) -> String {
    value.chars().filter(char::is_ascii_digit).collect()
}

/// Whether `digits` start with `lead` and a second digit from `low` to `high`.
fn starts_with_pair(digits: &str, lead: u8, low: u8, high: u8) -> bool {
    let bytes = digits.as_bytes();
    let Some((&first, rest)) = bytes.split_first() else {
        return false;
    };
    let Some(&second) = rest.first() else {
        return false;
    };
    let is_lead = first == lead;
    let is_in_range = (low..=high).contains(&second);
    is_lead && is_in_range
}

fn is_mastercard_start(digits: &str) -> bool {
    let is_five_series = starts_with_pair(digits, b'5', b'1', b'5');
    let is_two_series = starts_with_pair(digits, b'2', b'2', b'7');
    is_five_series || is_two_series
}

fn is_amex_start(digits: &str) -> bool {
    let is_thirty_four = digits.starts_with("34");
    let is_thirty_seven = digits.starts_with("37");
    is_thirty_four || is_thirty_seven
}

fn brand_of(digits: &str) -> Option<CardBrand> {
    if digits.starts_with('4') {
        return Some(CardBrand::Visa);
    }
    if is_mastercard_start(digits) {
        return Some(CardBrand::Mastercard);
    }
    if is_amex_start(digits) {
        return Some(CardBrand::AmericanExpress);
    }
    None
}

fn number_length_of(brand: CardBrand) -> usize {
    if brand == CardBrand::AmericanExpress {
        return 15;
    }
    16
}

fn code_length_of(brand: Option<CardBrand>) -> usize {
    if brand == Some(CardBrand::AmericanExpress) {
        return 4;
    }
    3
}

fn number_problem_of(digits: &str, brand: Option<CardBrand>) -> Option<String> {
    if digits.is_empty() {
        return Some("Enter the card number".to_string());
    }
    let Some(brand) = brand else {
        return Some("Use a Visa, Mastercard or American Express card".to_string());
    };
    let length = number_length_of(brand);
    if digits.len() != length {
        return Some(format!(
            "Enter the {length} digits on the front of the card"
        ));
    }
    None
}

fn has_ended(month: u32, year: u32) -> bool {
    let is_past_year = year < THIS_YEAR;
    let is_this_year = year == THIS_YEAR;
    let is_past_month = is_this_year && month < THIS_MONTH;
    is_past_year || is_past_month
}

/// Two digits, as `\d{2}` reads them.
fn two_digits_of(text: &str) -> Option<u32> {
    let is_two = text.len() == 2;
    let is_digits = text.bytes().all(|byte| byte.is_ascii_digit());
    let is_pair = is_two && is_digits;
    if !is_pair {
        return None;
    }
    text.parse().ok()
}

/// The month and year of `MM/YY`, with spaces allowed around the slash.
fn expiry_parts_of(trimmed: &str) -> Option<(u32, u32)> {
    let (month_text, year_text) = trimmed.split_once('/')?;
    let month = two_digits_of(month_text.trim_end())?;
    let year = two_digits_of(year_text.trim_start())?;
    Some((month, year))
}

fn expiry_problem_of(expiry: &str) -> Option<String> {
    let trimmed = expiry.trim();
    let Some((month, year)) = expiry_parts_of(trimmed) else {
        return Some("Enter the date as MM/YY".to_string());
    };
    let is_month = (1..=12).contains(&month);
    if !is_month {
        return Some("Enter a month from 01 to 12".to_string());
    }
    if has_ended(month, year) {
        return Some("This card has expired".to_string());
    }
    None
}

fn code_problem_of(code: &str, brand: Option<CardBrand>) -> Option<String> {
    let length = code_length_of(brand);
    let digits = digits_of(code);
    let trimmed = code.trim();
    let is_only_digits = trimmed == digits;
    let is_right_length = digits.len() == length;
    let is_complete = is_right_length && is_only_digits;
    if is_complete {
        return None;
    }
    Some(format!("Enter the {length} digits of the security code"))
}

fn card_errors_of(draft: &CardDraft) -> CardErrors {
    let digits = digits_of(&draft.number);
    let brand = brand_of(&digits);
    CardErrors {
        number: number_problem_of(&digits, brand),
        expiry: expiry_problem_of(&draft.expiry),
        cvc: code_problem_of(&draft.cvc, brand),
    }
}

pub fn first_card_error_of(errors: &CardErrors) -> Option<CardField> {
    let found = FIELD_ORDER
        .iter()
        .find(|candidate| errors.of(**candidate).is_some());
    found.copied()
}

fn card_save_pressed(state: &BillingState) -> BillingState {
    let is_open = state.is_editing_card && !state.is_saving_card;
    if !is_open {
        return state.clone();
    }
    let errors = card_errors_of(&state.card_draft);
    if let Some(first) = first_card_error_of(&errors) {
        let spoken = errors.of(first).unwrap_or_default();
        return BillingState {
            card_errors: errors,
            card_attempts: state.card_attempts + 1,
            spoken,
            ..state.clone()
        };
    }
    BillingState {
        is_saving_card: true,
        spoken: "Checking the card".to_string(),
        ..state.clone()
    }
}

/// 08 / 28 is kept as 08/28.
fn compact_expiry_of(expiry: &str) -> String {
    let trimmed = expiry.trim();
    trimmed
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect()
}

fn last_four_of(digits: &str) -> String {
    let start = digits.len().saturating_sub(4);
    digits[start..].to_string()
}

fn card_saved(state: &BillingState) -> BillingState {
    if !state.is_saving_card {
        return state.clone();
    }
    let digits = digits_of(&state.card_draft.number);
    let found = brand_of(&digits);
    let brand = found.unwrap_or(CardBrand::Visa);
    let card = Card {
        brand,
        last4: last_four_of(&digits),
        expiry: compact_expiry_of(&state.card_draft.expiry),
    };
    let spoken = format!(
        "{} ending in {} saved. It pays the next invoice",
        brand.name(),
        card.last4
    );
    BillingState {
        card,
        is_saving_card: false,
        is_editing_card: false,
        card_draft: CardDraft::default(),
        spoken,
        ..state.clone()
    }
}

fn with_download(
    state: &BillingState,
    id: &'static str,
    from: DownloadStatus,
    to: DownloadStatus,
) -> BillingState {
    let current = download_status_of(&state.downloads, id);
    if current != from {
        return state.clone();
    }
    let mut downloads = state.downloads.clone();
    downloads.insert(id, to);
    BillingState {
        downloads,
        ..state.clone()
    }
}

pub fn reducer(state: &BillingState, action: &BillingAction) -> BillingState {
    match action {
        BillingAction::ChooserToggled => chooser_toggled(state),
        BillingAction::PlanPicked { plan_id } => plan_picked(state, *plan_id),
        BillingAction::SwitchPressed => switch_pressed(state),
        BillingAction::PlanSwitched => plan_switched(state),
        BillingAction::CancelAsked => cancel_asked(state),
        BillingAction::CancelKept => BillingState {
            is_confirming_cancel: false,
            spoken: String::new(),
            ..state.clone()
        },
        BillingAction::CancelConfirmed => cancel_confirmed(state),
        BillingAction::Resumed => resumed(state),
        BillingAction::UsageAdded { id, amount } => usage_added(state, *id, *amount),
        BillingAction::CardEditToggled => card_edit_toggled(state),
        BillingAction::CardTyped { field, value } => card_typed(state, *field, value),
        BillingAction::CardSavePressed => card_save_pressed(state),
        BillingAction::CardSaved => card_saved(state),
        BillingAction::DownloadStarted { id } => {
            with_download(state, id, DownloadStatus::Idle, DownloadStatus::Busy)
        }
        BillingAction::DownloadDone { id } => {
            with_download(state, id, DownloadStatus::Busy, DownloadStatus::Done)
        }
        BillingAction::DownloadFaded { id } => {
            with_download(state, id, DownloadStatus::Done, DownloadStatus::Idle)
        }
    }
}

/// Automations keep running while the page is open, an invoice is downloaded, then the
/// subscription is cancelled in place. That is where the page rests under reduced motion: the
/// plan reads Cancels on 30 Nov, with Resume beside it, and the runs meter has turned amber.
fn before_resume() -> Vec<Step> {
    vec![
        SessionStep::new(
            1400.0,
            BillingAction::UsageAdded {
                id: MeterId::Runs,
                amount: 90.0,
            },
        ),
        SessionStep::new(1100.0, BillingAction::DownloadStarted { id: SHOWN_INVOICE })
            .by(StepBy::Demo)
            .press("download-TW-2611"),
        SessionStep::new(
            DOWNLOAD_MS as f64,
            BillingAction::DownloadDone { id: SHOWN_INVOICE },
        ),
        SessionStep::new(
            DOWNLOADED_MS as f64,
            BillingAction::DownloadFaded { id: SHOWN_INVOICE },
        ),
        SessionStep::new(
            500.0,
            BillingAction::UsageAdded {
                id: MeterId::Runs,
                amount: 120.0,
            },
        ),
        SessionStep::new(1400.0, BillingAction::CancelAsked)
            .by(StepBy::Demo)
            .press("cancel"),
        SessionStep::new(2000.0, BillingAction::CancelConfirmed)
            .by(StepBy::Demo)
            .press("confirm-cancel"),
    ]
}

pub fn script() -> Vec<Step> {
    let mut steps = before_resume();
    let resume = SessionStep::new(2600.0, BillingAction::Resumed)
        .by(StepBy::Demo)
        .press("resume");
    steps.push(resume);
    steps
}

fn end_of(steps: &[Step]) -> BillingState {
    let mut state = initial();
    for step in steps {
        state = reducer(&state, &step.action);
    }
    state
}

pub fn resting() -> BillingState {
    let steps = before_resume();
    let end = end_of(&steps);
    BillingState {
        spoken: String::new(),
        ..end
    }
}
