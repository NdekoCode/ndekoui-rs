use ndekoui_core::otp_field::{
    OtpCommit, OtpKey, OtpKeyPress, OtpReason, OtpRules, OtpState, OtpValidation, active_index,
    commit, completes, focus_target, hidden_input_id, key_down, normalized,
    normalized_with_details, removed, replaced, slot_id, slot_value,
};

const LENGTH: usize = 4;

fn numeric_rules() -> OtpRules<'static> {
    OtpRules {
        length: LENGTH,
        validation: OtpValidation::Numeric,
        normalize: None,
    }
}

fn press<'a>(key: &'a str, index: usize, code: &'a str) -> OtpKeyPress<'a> {
    OtpKeyPress {
        key,
        to_the_end: false,
        rtl: false,
        index,
        length: LENGTH,
        code,
        selects_all: true,
        read_only: false,
    }
}

#[test]
fn patterns_and_modes_follow_the_validation() {
    assert_eq!(OtpValidation::Numeric.slot_pattern(), Some(r"\d{1}"));
    assert_eq!(
        OtpValidation::Numeric.code_pattern(4).as_deref(),
        Some(r"\d{4}")
    );
    assert_eq!(OtpValidation::Numeric.input_mode(), Some("numeric"));
    assert_eq!(OtpValidation::Alpha.slot_pattern(), Some("[a-zA-Z]{1}"));
    assert_eq!(
        OtpValidation::Alpha.code_pattern(6).as_deref(),
        Some("[a-zA-Z]{6}")
    );
    assert_eq!(OtpValidation::Alphanumeric.input_mode(), Some("text"));
    assert_eq!(OtpValidation::Any.slot_pattern(), None);
    assert_eq!(OtpValidation::Any.code_pattern(4), None);
    assert_eq!(OtpValidation::Any.input_mode(), None);
}

#[test]
fn normalizing_drops_spaces_refused_characters_and_the_overflow() {
    let numeric = OtpValidation::Numeric;
    assert_eq!(
        normalized_with_details("12 34", LENGTH, numeric, None),
        ("1234".to_string(), false)
    );
    assert_eq!(
        normalized_with_details("1a2", LENGTH, numeric, None),
        ("12".to_string(), true)
    );
    assert_eq!(
        normalized_with_details("123456", LENGTH, numeric, None),
        ("1234".to_string(), true)
    );
    assert_eq!(
        normalized_with_details("\u{feff}12", LENGTH, numeric, None),
        ("12".to_string(), false)
    );
    let any = OtpValidation::Any;
    assert_eq!(normalized("a\u{85}b", LENGTH, any, None), "a\u{85}b");
    assert_eq!(normalized("é1", LENGTH, any, None), "é1");
}

#[test]
fn the_callers_clean_up_runs_before_the_validation() {
    let upper = |text: &str| text.to_uppercase();
    let alpha = OtpValidation::Alpha;
    assert_eq!(
        normalized_with_details("ab", LENGTH, alpha, Some(&upper)),
        ("AB".to_string(), false)
    );
    let shorten = |text: &str| text.chars().take(1).collect::<String>();
    assert_eq!(
        normalized_with_details("ab", LENGTH, alpha, Some(&shorten)),
        ("a".to_string(), true)
    );
    let digits = |_: &str| "1".to_string();
    assert_eq!(
        normalized_with_details("ab", LENGTH, alpha, Some(&digits)),
        (String::new(), true)
    );
}

#[test]
fn replacing_writes_from_the_slot_on() {
    let numeric = OtpValidation::Numeric;
    assert_eq!(replaced("12", 2, "3", LENGTH, numeric, None), "123");
    assert_eq!(replaced("1234", 1, "9", LENGTH, numeric, None), "1934");
    assert_eq!(replaced("1", 1, "987654", LENGTH, numeric, None), "1987");
    assert_eq!(replaced("", 0, "5678", LENGTH, numeric, None), "5678");
}

#[test]
fn removing_takes_one_slot_out() {
    assert_eq!(removed("1234", 1), "134");
    assert_eq!(removed("1234", 3), "123");
    assert_eq!(removed("12", 2), "12");
    assert_eq!(slot_value("12", 1), "2");
    assert_eq!(slot_value("12", 2), "");
}

#[test]
fn ids_follow_base_ui() {
    assert_eq!(slot_id("base", 0), "base");
    assert_eq!(slot_id("base", 1), "base-2");
    assert_eq!(slot_id("base", 3), "base-4");
    assert_eq!(
        hidden_input_id("base", false).as_deref(),
        Some("base-hidden-input")
    );
    assert_eq!(hidden_input_id("base", true), None);
}

#[test]
fn the_tab_stop_sits_on_the_first_empty_slot() {
    assert_eq!(active_index(false, 0, 0, LENGTH), 0);
    assert_eq!(active_index(false, 0, 2, LENGTH), 2);
    assert_eq!(active_index(false, 0, 4, LENGTH), 3);
    assert_eq!(active_index(true, 1, 4, LENGTH), 1);
    assert_eq!(active_index(true, 9, 0, LENGTH), 3);
}

#[test]
fn focusing_past_the_code_moves_to_its_end() {
    assert_eq!(focus_target(3, 1, LENGTH), Some(1));
    assert_eq!(focus_target(1, 1, LENGTH), None);
    assert_eq!(focus_target(0, 0, LENGTH), None);
}

#[test]
fn typing_or_pasting_the_last_character_completes() {
    assert!(completes("1234", "123", LENGTH, OtpReason::Typed));
    assert!(!completes("1234", "1234", LENGTH, OtpReason::Typed));
    assert!(completes("1234", "1234", LENGTH, OtpReason::Pasted));
    assert!(!completes("1234", "123", LENGTH, OtpReason::Key));
    assert!(!completes("123", "12", LENGTH, OtpReason::Typed));
}

#[test]
fn typed_text_writes_and_moves_on() {
    let rules = numeric_rules();
    let typed = commit("5", false, "12", 2, rules);
    let written = OtpCommit::Write {
        code: "125".to_string(),
        focus: 3,
    };
    assert_eq!(typed, (written, false));
    let pasted = commit("9 8 7 6", true, "", 0, rules);
    let filled = OtpCommit::Write {
        code: "9876".to_string(),
        focus: 3,
    };
    assert_eq!(pasted, (filled, false));
}

#[test]
fn emptied_or_refused_text_clears_or_restores_the_slot() {
    let rules = numeric_rules();
    let cleared = OtpCommit::Clear {
        code: "13".to_string(),
    };
    assert_eq!(commit("", false, "123", 1, rules), (cleared, false));
    assert_eq!(
        commit("a", false, "123", 1, rules),
        (OtpCommit::Restore, true)
    );
    assert_eq!(commit("a", false, "12", 2, rules), (OtpCommit::Keep, true));
    assert_eq!(commit("", true, "12", 0, rules), (OtpCommit::Keep, false));
}

#[test]
fn arrows_home_and_end_move_the_focus() {
    assert_eq!(key_down(press("ArrowLeft", 2, "123")), OtpKey::Focus(1));
    assert_eq!(key_down(press("ArrowLeft", 0, "123")), OtpKey::Focus(0));
    assert_eq!(key_down(press("ArrowRight", 2, "123")), OtpKey::Focus(3));
    assert_eq!(key_down(press("ArrowRight", 3, "123")), OtpKey::Focus(3));
    assert_eq!(key_down(press("Home", 3, "123")), OtpKey::Focus(0));
    assert_eq!(key_down(press("ArrowUp", 3, "123")), OtpKey::Focus(0));
    assert_eq!(key_down(press("End", 0, "12")), OtpKey::Focus(2));
    assert_eq!(key_down(press("ArrowDown", 0, "1234")), OtpKey::Focus(3));
    let to_the_end = OtpKeyPress {
        to_the_end: true,
        ..press("ArrowRight", 0, "12")
    };
    assert_eq!(key_down(to_the_end), OtpKey::Focus(2));
    let right_to_left = OtpKeyPress {
        rtl: true,
        ..press("ArrowRight", 2, "123")
    };
    assert_eq!(key_down(right_to_left), OtpKey::Focus(1));
}

#[test]
fn backspace_and_delete_edit_the_code() {
    let deleted_here = OtpKey::Edit {
        code: "12".to_string(),
        focus: 1,
    };
    assert_eq!(key_down(press("Backspace", 2, "123")), deleted_here);
    let deleted_before = OtpKey::Edit {
        code: "1".to_string(),
        focus: 1,
    };
    assert_eq!(key_down(press("Backspace", 2, "12")), deleted_before);
    let deleted_on = OtpKey::Edit {
        code: "13".to_string(),
        focus: 1,
    };
    assert_eq!(key_down(press("Delete", 1, "123")), deleted_on);
    let clear_all = OtpKeyPress {
        to_the_end: true,
        ..press("Backspace", 3, "1234")
    };
    let cleared = OtpKey::Edit {
        code: String::new(),
        focus: 0,
    };
    assert_eq!(key_down(clear_all), cleared);
}

#[test]
fn retyping_a_slots_character_moves_on() {
    assert_eq!(key_down(press("2", 1, "123")), OtpKey::Focus(2));
    assert_eq!(key_down(press("4", 3, "1234")), OtpKey::Stop);
    let partly_selected = OtpKeyPress {
        selects_all: false,
        ..press("2", 1, "123")
    };
    assert_eq!(key_down(partly_selected), OtpKey::Ignore);
    assert_eq!(key_down(press("5", 1, "123")), OtpKey::Ignore);
}

#[test]
fn a_read_only_field_only_moves_the_focus() {
    let read_only = OtpKeyPress {
        read_only: true,
        ..press("Backspace", 2, "123")
    };
    assert_eq!(key_down(read_only), OtpKey::Ignore);
    let moving = OtpKeyPress {
        read_only: true,
        ..press("Home", 2, "123")
    };
    assert_eq!(key_down(moving), OtpKey::Focus(0));
}

#[test]
fn a_slot_is_filled_by_its_own_character() {
    let field = OtpState {
        filled: true,
        focused: true,
        ..OtpState::default()
    };
    let empty_slot = field.of_slot("12", 2);
    assert_eq!(empty_slot.data_filled(), None);
    assert_eq!(empty_slot.data_focused(), Some(""));
    let filled_slot = field.of_slot("12", 1);
    assert_eq!(filled_slot.data_filled(), Some(""));
    let complete = OtpState {
        complete: true,
        ..OtpState::default()
    };
    assert_eq!(complete.data_complete(), Some(""));
    assert_eq!(complete.data_readonly(), None);
}
