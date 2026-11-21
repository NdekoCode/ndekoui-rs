use ndekoui_core::field::{
    ControlChecks, ErrorMatch, FieldState, Recheck, Validation, ValidationMode, Validity,
    ValidityCheck, ValidityData, cleared, described_by, error_shows, recheck, validate,
};

const MISSING: &str = "Please fill out this field.";
const BAD_EMAIL: &str = "Please include an '@' in the email address.";
const TAKEN: &str = "This name is taken.";

fn passing() -> Validity {
    Validity {
        valid: Some(true),
        ..Validity::default()
    }
}

fn failing(check: ValidityCheck) -> Validity {
    let failed = passing().with_check(check, true);
    Validity {
        valid: Some(false),
        ..failed
    }
}

fn checks(validity: Validity, message: &str) -> ControlChecks {
    ControlChecks {
        validity,
        message: message.to_string(),
        will_validate: true,
    }
}

fn no_errors() -> Vec<String> {
    Vec::new()
}

fn taken() -> Vec<String> {
    vec![TAKEN.to_string()]
}

#[test]
fn every_check_reads_back_as_set() {
    for check in ValidityCheck::ALL {
        let failed = Validity::default().with_check(check, true);
        assert!(failed.fails(check), "{}", check.property());
        let others = ValidityCheck::ALL
            .into_iter()
            .filter(|other| *other != check);
        for other in others {
            assert!(
                !failed.fails(other),
                "{} with {}",
                other.property(),
                check.property()
            );
        }
    }
}

#[test]
fn a_custom_state_is_valid_without_a_custom_error() {
    assert_eq!(Validity::custom(false), passing());
    let invalid = Validity::custom(true);
    assert_eq!(invalid.valid, Some(false));
    assert!(invalid.custom_error);
}

#[test]
fn a_missing_value_counts_once_the_field_is_dirty() {
    let missing = failing(ValidityCheck::ValueMissing);
    let forgiven = Validity::of_control(missing, false);
    assert_eq!(forgiven, passing());
    let counted = Validity::of_control(missing, true);
    assert_eq!(counted, missing);
}

#[test]
fn another_failed_check_always_counts() {
    let bad_email = failing(ValidityCheck::TypeMismatch);
    let read = Validity::of_control(bad_email, false);
    assert_eq!(read, bad_email);
    let missing_and_short = bad_email.with_check(ValidityCheck::ValueMissing, true);
    let read_both = Validity::of_control(missing_and_short, false);
    assert_eq!(read_both, missing_and_short);
}

#[test]
fn the_error_follows_its_match() {
    let unvalidated = Validity::default();
    let missing = failing(ValidityCheck::ValueMissing);
    assert!(!error_shows(ErrorMatch::Failed, false, unvalidated));
    assert!(error_shows(ErrorMatch::Failed, false, missing));
    assert!(error_shows(ErrorMatch::Always, false, unvalidated));
    assert!(error_shows(ErrorMatch::Always, true, unvalidated));
    assert!(error_shows(ErrorMatch::Valid, false, passing()));
    assert!(!error_shows(ErrorMatch::Valid, false, unvalidated));
    let value_missing = ErrorMatch::Check(ValidityCheck::ValueMissing);
    assert!(error_shows(value_missing, false, missing));
    let too_short = ErrorMatch::Check(ValidityCheck::TooShort);
    assert!(!error_shows(too_short, false, missing));
}

#[test]
fn a_disabled_field_hides_its_error_unless_it_always_shows() {
    let missing = failing(ValidityCheck::ValueMissing);
    assert!(!error_shows(ErrorMatch::Failed, true, missing));
    let value_missing = ErrorMatch::Check(ValidityCheck::ValueMissing);
    assert!(!error_shows(value_missing, true, missing));
}

#[test]
fn the_caller_marks_a_field_invalid_over_its_validation() {
    assert_eq!(
        FieldState::validity_of(true, false, Some(true)),
        Some(false)
    );
    assert_eq!(FieldState::validity_of(true, true, None), Some(false));
    assert_eq!(FieldState::validity_of(false, true, Some(false)), None);
    assert_eq!(FieldState::validity_of(false, false, None), None);
    assert_eq!(
        FieldState::validity_of(false, false, Some(true)),
        Some(true)
    );
}

#[test]
fn a_field_at_rest_draws_no_attribute() {
    let state = FieldState::default();
    assert_eq!(state.data_disabled(), None);
    assert_eq!(state.data_touched(), None);
    assert_eq!(state.data_dirty(), None);
    assert_eq!(state.data_valid(), None);
    assert_eq!(state.data_invalid(), None);
    assert_eq!(state.data_filled(), None);
    assert_eq!(state.data_focused(), None);
    assert_eq!(state.aria_invalid(false), None);
}

#[test]
fn a_field_draws_each_state_it_has() {
    let state = FieldState {
        disabled: true,
        touched: true,
        dirty: true,
        valid: Some(true),
        filled: true,
        focused: true,
    };
    assert_eq!(state.data_disabled(), Some(""));
    assert_eq!(state.data_touched(), Some(""));
    assert_eq!(state.data_dirty(), Some(""));
    assert_eq!(state.data_valid(), Some(""));
    assert_eq!(state.data_invalid(), None);
    assert_eq!(state.data_filled(), Some(""));
    assert_eq!(state.data_focused(), Some(""));
}

#[test]
fn an_invalid_enabled_control_is_aria_invalid() {
    let invalid = FieldState {
        valid: Some(false),
        ..FieldState::default()
    };
    assert_eq!(invalid.data_invalid(), Some(""));
    assert_eq!(invalid.aria_invalid(false), Some("true"));
    assert_eq!(invalid.aria_invalid(true), None);
    let disabled = FieldState {
        disabled: true,
        ..invalid
    };
    assert_eq!(disabled.aria_invalid(false), None);
}

#[test]
fn the_description_lists_each_id_once() {
    let messages = vec!["description".to_string(), "error".to_string()];
    let none: Vec<String> = Vec::new();
    assert_eq!(described_by(None, &none), None);
    assert_eq!(described_by(Some(""), &none), None);
    assert_eq!(
        described_by(None, &messages),
        Some("description error".to_string())
    );
    let own = described_by(Some("hint error"), &messages);
    assert_eq!(own, Some("hint error description".to_string()));
}

#[test]
fn only_its_mode_validates_on_change_or_blur() {
    assert!(!ValidationMode::default().validates_on_change());
    assert!(!ValidationMode::OnSubmit.validates_on_blur());
    assert!(ValidationMode::OnChange.validates_on_change());
    assert!(!ValidationMode::OnChange.validates_on_blur());
    assert!(ValidationMode::OnBlur.validates_on_blur());
    assert!(!ValidationMode::OnBlur.validates_on_change());
}

#[test]
fn a_change_checks_again_only_an_invalid_field() {
    let missing = failing(ValidityCheck::ValueMissing);
    assert_eq!(recheck(None, missing), Recheck::Keep);
    assert_eq!(recheck(Some(true), missing), Recheck::Keep);
    assert_eq!(recheck(Some(false), passing()), Recheck::Clear);
    let bad_email = failing(ValidityCheck::TypeMismatch);
    assert_eq!(recheck(Some(false), bad_email), Recheck::Clear);
    assert_eq!(recheck(Some(false), missing), Recheck::Validate);
    let missing_and_short = missing.with_check(ValidityCheck::TooShort, true);
    assert_eq!(recheck(Some(false), missing_and_short), Recheck::Keep);
    let missing_and_custom = missing.with_check(ValidityCheck::CustomError, true);
    assert_eq!(recheck(Some(false), missing_and_custom), Recheck::Validate);
}

#[test]
fn a_failed_check_fails_the_validation_with_its_message() {
    let bad_email = checks(failing(ValidityCheck::TypeMismatch), BAD_EMAIL);
    let found = validate(Some(&bad_email), false, false, taken);
    assert_eq!(found.validity, bad_email.validity);
    assert_eq!(found.errors, vec![BAD_EMAIL.to_string()]);
    assert_eq!(found.custom_validity, None);
}

#[test]
fn a_forgiven_missing_value_passes_and_skips_validate() {
    let missing = checks(failing(ValidityCheck::ValueMissing), MISSING);
    let found = validate(Some(&missing), false, false, taken);
    assert_eq!(found.validity, passing());
    let data = ValidityData::default().published(found, Some(String::new()));
    assert!(data.errors.is_empty());
    assert_eq!(data.error(), "");
}

#[test]
fn validate_runs_once_the_checks_pass() {
    let fine = checks(passing(), "");
    let found = validate(Some(&fine), false, false, taken);
    assert_eq!(found.validity.valid, Some(false));
    assert!(found.validity.custom_error);
    assert_eq!(found.errors, taken());
    assert_eq!(found.custom_validity, Some(TAKEN.to_string()));
    let clean = validate(Some(&fine), false, false, no_errors);
    assert_eq!(clean.validity, passing());
    assert!(clean.errors.is_empty());
}

#[test]
fn validate_also_runs_over_failed_checks_on_each_change() {
    let missing = checks(failing(ValidityCheck::ValueMissing), MISSING);
    let found = validate(Some(&missing), true, true, taken);
    assert!(found.validity.value_missing);
    assert!(found.validity.custom_error);
    assert_eq!(found.errors, taken());
}

#[test]
fn validate_joins_its_messages_and_drops_empty_ones() {
    let fine = checks(passing(), "");
    let found = validate(Some(&fine), false, false, || {
        vec![
            "Too short.".to_string(),
            String::new(),
            "No spaces.".to_string(),
        ]
    });
    assert_eq!(found.errors.len(), 2);
    assert_eq!(
        found.custom_validity,
        Some("Too short.\nNo spaces.".to_string())
    );
}

#[test]
fn a_control_out_of_validation_keeps_no_custom_validity() {
    let read_only = ControlChecks {
        will_validate: false,
        ..checks(passing(), "")
    };
    let found = validate(Some(&read_only), false, false, taken);
    assert_eq!(found.validity.valid, Some(false));
    assert_eq!(found.custom_validity, None);
    let without_control = validate(None, false, false, no_errors);
    assert_eq!(without_control.validity, passing());
}

#[test]
fn clearing_keeps_only_an_error_set_outside_the_field() {
    let fine = checks(passing(), "");
    assert_eq!(cleared(Some(&fine)).validity, passing());
    assert_eq!(cleared(None).validity, passing());
    let foreign = checks(failing(ValidityCheck::CustomError), TAKEN);
    let kept = cleared(Some(&foreign));
    assert_eq!(kept.validity, Validity::custom(true));
    assert_eq!(kept.errors, taken());
}

#[test]
fn published_data_keeps_the_starting_value() {
    let started = ValidityData {
        initial_value: Some("my workspace".to_string()),
        ..ValidityData::default()
    };
    let failed = Validation {
        validity: failing(ValidityCheck::PatternMismatch),
        errors: vec!["Use letters only.".to_string()],
        custom_validity: None,
    };
    let data = started.published(failed, Some("my workspace!".to_string()));
    assert_eq!(data.initial_value, started.initial_value);
    assert_eq!(data.error(), "Use letters only.");
    assert!(!data.is_dirty("my workspace"));
    assert!(data.is_dirty("my workspace!"));
    assert!(!ValidityData::default().is_dirty(""));
}
