//! Base UI 1.9.0's Field without a DOM: the state a field shows on its
//! parts as data attributes, when its error shows, what describes its
//! control, and what a validation makes of the control's constraint checks
//! and of the field's own `validate`.
//!
//! A field validates its control on Enter, on blur with
//! `ValidationMode::OnBlur`, and on each change with
//! `ValidationMode::OnChange`. In the default `OnSubmit` mode, which waits
//! for a form's submit, a change only checks again a field that is already
//! invalid, so its error goes as soon as the user fixes the value.

const PRESENT: &str = "";
const TRUE: &str = "true";
const ID_SEPARATOR: &str = " ";
const MESSAGE_SEPARATOR: &str = "\n";

/// A check of the browser's constraint validation, as `ValidityState`
/// names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidityCheck {
    BadInput,
    CustomError,
    PatternMismatch,
    RangeOverflow,
    RangeUnderflow,
    StepMismatch,
    TooLong,
    TooShort,
    TypeMismatch,
    ValueMissing,
}

impl ValidityCheck {
    /// Every check, in the order of Base UI's validity state.
    pub const ALL: [Self; 10] = [
        Self::BadInput,
        Self::CustomError,
        Self::PatternMismatch,
        Self::RangeOverflow,
        Self::RangeUnderflow,
        Self::StepMismatch,
        Self::TooLong,
        Self::TooShort,
        Self::TypeMismatch,
        Self::ValueMissing,
    ];

    /// The check's property on the browser's `ValidityState`.
    pub fn property(self) -> &'static str {
        match self {
            Self::BadInput => "badInput",
            Self::CustomError => "customError",
            Self::PatternMismatch => "patternMismatch",
            Self::RangeOverflow => "rangeOverflow",
            Self::RangeUnderflow => "rangeUnderflow",
            Self::StepMismatch => "stepMismatch",
            Self::TooLong => "tooLong",
            Self::TooShort => "tooShort",
            Self::TypeMismatch => "typeMismatch",
            Self::ValueMissing => "valueMissing",
        }
    }
}

/// A control's validity: the browser's `ValidityState`, whose `valid` is
/// `None` until the field first validates, as Base UI keeps it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Validity {
    pub bad_input: bool,
    pub custom_error: bool,
    pub pattern_mismatch: bool,
    pub range_overflow: bool,
    pub range_underflow: bool,
    pub step_mismatch: bool,
    pub too_long: bool,
    pub too_short: bool,
    pub type_mismatch: bool,
    pub value_missing: bool,
    /// Whether the control passes every check, `None` before the field
    /// validates.
    pub valid: Option<bool>,
}

impl Validity {
    /// Whether the control fails `check`.
    pub fn fails(self, check: ValidityCheck) -> bool {
        match check {
            ValidityCheck::BadInput => self.bad_input,
            ValidityCheck::CustomError => self.custom_error,
            ValidityCheck::PatternMismatch => self.pattern_mismatch,
            ValidityCheck::RangeOverflow => self.range_overflow,
            ValidityCheck::RangeUnderflow => self.range_underflow,
            ValidityCheck::StepMismatch => self.step_mismatch,
            ValidityCheck::TooLong => self.too_long,
            ValidityCheck::TooShort => self.too_short,
            ValidityCheck::TypeMismatch => self.type_mismatch,
            ValidityCheck::ValueMissing => self.value_missing,
        }
    }

    /// The validity once the control fails `check`, or passes it.
    pub fn with_check(self, check: ValidityCheck, fails: bool) -> Self {
        let mut next = self;
        let slot = match check {
            ValidityCheck::BadInput => &mut next.bad_input,
            ValidityCheck::CustomError => &mut next.custom_error,
            ValidityCheck::PatternMismatch => &mut next.pattern_mismatch,
            ValidityCheck::RangeOverflow => &mut next.range_overflow,
            ValidityCheck::RangeUnderflow => &mut next.range_underflow,
            ValidityCheck::StepMismatch => &mut next.step_mismatch,
            ValidityCheck::TooLong => &mut next.too_long,
            ValidityCheck::TooShort => &mut next.too_short,
            ValidityCheck::TypeMismatch => &mut next.type_mismatch,
            ValidityCheck::ValueMissing => &mut next.value_missing,
        };
        *slot = fails;
        next
    }

    /// Base UI's `makeState`: every check passes but the custom one, which
    /// decides whether the control is valid.
    pub fn custom(custom_error: bool) -> Self {
        Self {
            custom_error,
            valid: Some(!custom_error),
            ..Self::default()
        }
    }

    /// The validity a field takes from its control's own checks, as Base
    /// UI's `getState` reads them: a value missing alone counts only once
    /// the user has changed the field, so an empty required control stays
    /// valid until then.
    pub fn of_control(control: Self, is_marked_dirty: bool) -> Self {
        let fails_another = ValidityCheck::ALL
            .into_iter()
            .filter(|check| *check != ValidityCheck::ValueMissing)
            .any(|check| control.fails(check));
        if fails_another {
            return control;
        }
        let misses_value_alone = control.value_missing;
        let forgives = misses_value_alone && !is_marked_dirty;
        if !forgives {
            return control;
        }
        Self {
            value_missing: false,
            valid: Some(true),
            ..control
        }
    }

    /// Whether the control fails a check other than a missing value or a
    /// custom error, which a change alone does not fix.
    fn fails_lasting_check(self) -> bool {
        ValidityCheck::ALL
            .into_iter()
            .filter(|check| *check != ValidityCheck::ValueMissing)
            .filter(|check| *check != ValidityCheck::CustomError)
            .any(|check| self.fails(check))
    }
}

/// What a field's validation found: Base UI's `validityData`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidityData {
    /// The control's validity.
    pub validity: Validity,
    /// The messages of the failed checks, while the control is invalid.
    pub errors: Vec<String>,
    /// The value the field last validated.
    pub value: Option<String>,
    /// The value the control started with.
    pub initial_value: Option<String>,
}

impl ValidityData {
    /// The first message, or none.
    pub fn error(&self) -> &str {
        let first = self.errors.first();
        first.map(String::as_str).unwrap_or(PRESENT)
    }

    /// The data a validation of `value` publishes: its messages count only
    /// while the control is invalid.
    pub fn published(&self, validation: Validation, value: Option<String>) -> Self {
        let is_invalid = validation.validity.valid == Some(false);
        let errors = if is_invalid {
            validation.errors
        } else {
            Vec::new()
        };
        Self {
            validity: validation.validity,
            errors,
            value,
            initial_value: self.initial_value.clone(),
        }
    }

    /// Whether `value` differs from the value the control started with,
    /// which makes the field dirty.
    pub fn is_dirty(&self, value: &str) -> bool {
        let initial = self.initial_value.as_deref();
        let starting = initial.unwrap_or(PRESENT);
        value != starting
    }
}

/// What shows a field's error: Base UI's `match` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ErrorMatch {
    /// No `match`: the error shows while the field's validation failed.
    #[default]
    Failed,
    /// `match`: the error always shows, for a part that knows its field is
    /// invalid.
    Always,
    /// `match="valid"`: the error shows while the control passes every
    /// check.
    Valid,
    /// `match="<check>"`: the error shows while the control fails the
    /// check.
    Check(ValidityCheck),
}

/// Whether a field's error shows: always with `ErrorMatch::Always`, never
/// while the field is disabled, else as its validity says.
pub fn error_shows(matching: ErrorMatch, is_disabled: bool, validity: Validity) -> bool {
    let always = matching == ErrorMatch::Always;
    if always {
        return true;
    }
    if is_disabled {
        return false;
    }
    match matching {
        ErrorMatch::Always => true,
        ErrorMatch::Failed => validity.valid == Some(false),
        ErrorMatch::Valid => validity.valid == Some(true),
        ErrorMatch::Check(check) => validity.fails(check),
    }
}

/// What a field shows on its parts as data attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldState {
    /// Whether the field, or its control, ignores the user.
    pub disabled: bool,
    /// Whether the control has lost the focus once, or met Enter.
    pub touched: bool,
    /// Whether the value differs from the one the control started with.
    pub dirty: bool,
    /// Whether the field is valid, `None` before it validates and while
    /// it is disabled.
    pub valid: Option<bool>,
    /// Whether the control holds a value.
    pub filled: bool,
    /// Whether the control has the focus.
    pub focused: bool,
}

impl FieldState {
    /// Base UI's `valid` of a field: false while the caller marks it
    /// invalid, none while it is disabled, else what its validation found.
    pub fn validity_of(
        is_invalid: bool,
        is_disabled: bool,
        validated: Option<bool>,
    ) -> Option<bool> {
        if is_invalid {
            return Some(false);
        }
        if is_disabled {
            return None;
        }
        validated
    }

    /// `data-disabled`.
    pub fn data_disabled(self) -> Option<&'static str> {
        presence(self.disabled)
    }

    /// `data-touched`.
    pub fn data_touched(self) -> Option<&'static str> {
        presence(self.touched)
    }

    /// `data-dirty`.
    pub fn data_dirty(self) -> Option<&'static str> {
        presence(self.dirty)
    }

    /// `data-valid`, present once the field has validated and passed.
    pub fn data_valid(self) -> Option<&'static str> {
        let is_valid = self.valid == Some(true);
        presence(is_valid)
    }

    /// `data-invalid`, present while the field is invalid.
    pub fn data_invalid(self) -> Option<&'static str> {
        let is_invalid = self.valid == Some(false);
        presence(is_invalid)
    }

    /// `data-filled`.
    pub fn data_filled(self) -> Option<&'static str> {
        presence(self.filled)
    }

    /// `data-focused`.
    pub fn data_focused(self) -> Option<&'static str> {
        presence(self.focused)
    }

    /// The `aria-invalid` of the field's control: `true` while the field is
    /// invalid and neither the field nor the control is disabled.
    pub fn aria_invalid(self, is_control_disabled: bool) -> Option<&'static str> {
        let is_invalid = self.valid == Some(false);
        let is_enabled = !self.disabled && !is_control_disabled;
        let marks = is_invalid && is_enabled;
        marks.then_some(TRUE)
    }
}

/// The `aria-describedby` of a field's control: the caller's ids, then
/// those of the field's descriptions and shown errors, each once, or none.
pub fn described_by(own: Option<&str>, message_ids: &[String]) -> Option<String> {
    let given = own.unwrap_or(PRESENT);
    let has_own = !given.is_empty();
    let mut ids: Vec<&str> = Vec::new();
    if has_own {
        ids.extend(given.split(ID_SEPARATOR));
    }
    ids.extend(message_ids.iter().map(String::as_str));
    let mut unique: Vec<&str> = Vec::new();
    for id in ids {
        let is_known = unique.contains(&id);
        if !is_known {
            unique.push(id);
        }
    }
    let joined = unique.join(ID_SEPARATOR);
    let is_empty = joined.is_empty();
    if is_empty {
        return None;
    }
    Some(joined)
}

/// When a field validates its control, besides Enter: Base UI's
/// `validationMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidationMode {
    /// On a form's submit. A field outside a form validates on Enter, and
    /// a change checks again a field that is already invalid.
    #[default]
    OnSubmit,
    /// When the control loses the focus.
    OnBlur,
    /// On each change.
    OnChange,
}

impl ValidationMode {
    /// Whether a change validates the field.
    pub fn validates_on_change(self) -> bool {
        self == Self::OnChange
    }

    /// Whether leaving the control validates the field.
    pub fn validates_on_blur(self) -> bool {
        self == Self::OnBlur
    }
}

/// What a change does to a field that does not validate on change, as Base
/// UI's `commit(value, true)` decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recheck {
    /// The field keeps its validity: it is not invalid, or the control
    /// fails a check the change does not fix.
    Keep,
    /// The field turns valid at once, keeping only an error set outside
    /// the field: the control has a value again.
    Clear,
    /// The field validates in full: the value is still missing.
    Validate,
}

/// What a change does to a field whose state is `field_valid`, from the
/// control's checks.
pub fn recheck(field_valid: Option<bool>, control: Validity) -> Recheck {
    let is_invalid = field_valid == Some(false);
    if !is_invalid {
        return Recheck::Keep;
    }
    if !control.value_missing {
        return Recheck::Clear;
    }
    let fails_lasting_check = control.fails_lasting_check();
    if fails_lasting_check {
        return Recheck::Keep;
    }
    Recheck::Validate
}

/// The control's checks, read from the page for a validation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ControlChecks {
    /// The browser's checks, with `valid` set.
    pub validity: Validity,
    /// The browser's `validationMessage`.
    pub message: String,
    /// The browser's `willValidate`: whether constraint validation applies
    /// to the control.
    pub will_validate: bool,
}

impl ControlChecks {
    /// The browser's message, as a list.
    fn messages(&self) -> Vec<String> {
        let has_message = !self.message.is_empty();
        if !has_message {
            return Vec::new();
        }
        vec![self.message.clone()]
    }
}

/// What a validation found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Validation {
    /// The control's validity.
    pub validity: Validity,
    /// The messages of the failed checks.
    pub errors: Vec<String>,
    /// The message the control takes as its custom validity, when the
    /// field's own `validate` failed it, so the browser treats it as
    /// invalid too.
    pub custom_validity: Option<String>,
}

/// Base UI's `commit`: validates a control from its checks, then, when
/// they pass or the field validates on each change, with the field's own
/// `validate`, which gives its messages. Without a control, only `validate`
/// counts.
pub fn validate(
    control: Option<&ControlChecks>,
    is_marked_dirty: bool,
    validates_on_change: bool,
    own_validate: impl FnOnce() -> Vec<String>,
) -> Validation {
    let will_validate = control.is_some_and(|checks| checks.will_validate);
    let mut validity = match control {
        Some(checks) if will_validate => Validity::of_control(checks.validity, is_marked_dirty),
        _ => Validity::custom(false),
    };
    let native_errors = control.map(ControlChecks::messages).unwrap_or_default();
    let has_native_errors = !native_errors.is_empty();
    let runs_own = !has_native_errors || validates_on_change;
    if !runs_own {
        return Validation {
            validity,
            errors: native_errors,
            custom_validity: None,
        };
    }
    let found = own_validate();
    let own_errors: Vec<String> = found
        .into_iter()
        .filter(|message| !message.is_empty())
        .collect();
    let fails_own = !own_errors.is_empty();
    if !fails_own {
        return Validation {
            validity,
            errors: native_errors,
            custom_validity: None,
        };
    }
    validity.valid = Some(false);
    validity.custom_error = true;
    let joined = own_errors.join(MESSAGE_SEPARATOR);
    let custom_validity = will_validate.then_some(joined);
    Validation {
        validity,
        errors: own_errors,
        custom_validity,
    }
}

/// What a field publishes when a change clears its error
/// (`Recheck::Clear`), once the field's own custom validity has left the
/// control: valid, unless an error set outside the field stays on it.
pub fn cleared(control: Option<&ControlChecks>) -> Validation {
    let keeps_foreign_error = control.is_some_and(|checks| checks.validity.custom_error);
    let errors = match control {
        Some(checks) if keeps_foreign_error => checks.messages(),
        _ => Vec::new(),
    };
    let has_errors = !errors.is_empty();
    let validity = Validity::custom(has_errors);
    Validation {
        validity,
        errors,
        custom_validity: None,
    }
}

fn presence(is_present: bool) -> Option<&'static str> {
    is_present.then_some(PRESENT)
}
