const PRESENT: &str = "";
const TRUE: &str = "true";
const ID_SEPARATOR: &str = " ";
const MESSAGE_SEPARATOR: &str = "\n";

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
    pub valid: Option<bool>,
}

impl Validity {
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

    pub fn custom(custom_error: bool) -> Self {
        Self {
            custom_error,
            valid: Some(!custom_error),
            ..Self::default()
        }
    }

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

    fn fails_lasting_check(self) -> bool {
        ValidityCheck::ALL
            .into_iter()
            .filter(|check| *check != ValidityCheck::ValueMissing)
            .filter(|check| *check != ValidityCheck::CustomError)
            .any(|check| self.fails(check))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidityData {
    pub validity: Validity,
    pub errors: Vec<String>,
    pub value: Option<String>,
    pub initial_value: Option<String>,
}

impl ValidityData {
    pub fn error(&self) -> &str {
        let first = self.errors.first();
        first.map(String::as_str).unwrap_or(PRESENT)
    }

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

    pub fn is_dirty(&self, value: &str) -> bool {
        let initial = self.initial_value.as_deref();
        let starting = initial.unwrap_or(PRESENT);
        value != starting
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ErrorMatch {
    #[default]
    Failed,
    Always,
    Valid,
    Check(ValidityCheck),
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldState {
    pub disabled: bool,
    pub touched: bool,
    pub dirty: bool,
    pub valid: Option<bool>,
    pub filled: bool,
    pub focused: bool,
}

impl FieldState {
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

    pub fn data_disabled(self) -> Option<&'static str> {
        presence(self.disabled)
    }

    pub fn data_touched(self) -> Option<&'static str> {
        presence(self.touched)
    }

    pub fn data_dirty(self) -> Option<&'static str> {
        presence(self.dirty)
    }

    pub fn data_valid(self) -> Option<&'static str> {
        let is_valid = self.valid == Some(true);
        presence(is_valid)
    }

    pub fn data_invalid(self) -> Option<&'static str> {
        let is_invalid = self.valid == Some(false);
        presence(is_invalid)
    }

    pub fn data_filled(self) -> Option<&'static str> {
        presence(self.filled)
    }

    pub fn data_focused(self) -> Option<&'static str> {
        presence(self.focused)
    }

    pub fn aria_invalid(self, is_control_disabled: bool) -> Option<&'static str> {
        let is_invalid = self.valid == Some(false);
        let is_enabled = !self.disabled && !is_control_disabled;
        let marks = is_invalid && is_enabled;
        marks.then_some(TRUE)
    }
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidationMode {
    #[default]
    OnSubmit,
    OnBlur,
    OnChange,
}

impl ValidationMode {
    pub fn validates_on_change(self) -> bool {
        self == Self::OnChange
    }

    pub fn validates_on_blur(self) -> bool {
        self == Self::OnBlur
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recheck {
    Keep,
    Clear,
    Validate,
}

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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ControlChecks {
    pub validity: Validity,
    pub message: String,
    pub will_validate: bool,
}

impl ControlChecks {
    fn messages(&self) -> Vec<String> {
        let has_message = !self.message.is_empty();
        if !has_message {
            return Vec::new();
        }
        vec![self.message.clone()]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Validation {
    pub validity: Validity,
    pub errors: Vec<String>,
    pub custom_validity: Option<String>,
}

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
