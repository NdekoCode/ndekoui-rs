use ndekoui_core::autoplay::{AutoplayState, PendingStep, TypedStep, TypingOptions, typing_texts};

fn playing() -> AutoplayState {
    AutoplayState {
        is_enabled: true,
        is_taken_over: false,
        should_reduce_motion: false,
        is_in_view: true,
        is_visible: true,
        is_gate_open: true,
    }
}

#[test]
fn a_piece_on_screen_plays() {
    let state = playing();
    assert!(state.is_autoplaying());
    assert!(state.should_play());
}

#[test]
fn a_taken_over_piece_stops_for_good() {
    let state = AutoplayState {
        is_taken_over: true,
        ..playing()
    };
    assert!(!state.is_autoplaying());
    assert!(!state.should_play());
}

#[test]
fn reduced_motion_and_disabled_stop_the_demonstration() {
    let reduced = AutoplayState {
        should_reduce_motion: true,
        ..playing()
    };
    let disabled = AutoplayState {
        is_enabled: false,
        ..playing()
    };
    assert!(!reduced.is_autoplaying());
    assert!(!disabled.is_autoplaying());
}

#[test]
fn off_screen_hidden_or_gated_holds_but_still_autoplays() {
    let off_screen = AutoplayState {
        is_in_view: false,
        ..playing()
    };
    let hidden = AutoplayState {
        is_visible: false,
        ..playing()
    };
    let gated = AutoplayState {
        is_gate_open: false,
        ..playing()
    };
    for state in [off_screen, hidden, gated] {
        assert!(state.is_autoplaying());
        assert!(!state.is_its_turn());
        assert!(!state.should_play());
    }
}

#[test]
fn a_fresh_step_waits_its_own_delay() {
    assert_eq!(PendingStep::wait_of(None, 600.0), 600.0);
}

#[test]
fn a_held_step_takes_up_where_it_stopped() {
    let scheduled = PendingStep::scheduled(600.0, 1_000.0);
    let held = scheduled.held_at(1_250.0);
    assert_eq!(held.remaining, 350.0);
    assert_eq!(held.scheduled_at, 1_000.0);
    assert_eq!(PendingStep::wait_of(Some(held), 600.0), 350.0);
}

#[test]
fn a_step_held_past_its_time_plays_at_once() {
    let scheduled = PendingStep::scheduled(200.0, 1_000.0);
    let held = scheduled.held_at(1_500.0);
    assert_eq!(held.remaining, 0.0);
}

#[test]
fn typing_waits_before_the_first_character_then_between_each() {
    let steps = typing_texts("Hey", TypingOptions::default());
    let expected = vec![
        TypedStep {
            after: 400.0,
            typed: "H".to_string(),
        },
        TypedStep {
            after: 42.0,
            typed: "He".to_string(),
        },
        TypedStep {
            after: 42.0,
            typed: "Hey".to_string(),
        },
    ];
    assert_eq!(steps, expected);
}

#[test]
fn typing_takes_its_own_waits_and_whole_characters() {
    let options = TypingOptions {
        start_after: 0.0,
        character_ms: 10.0,
    };
    let steps = typing_texts("é✓", options);
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].after, 0.0);
    assert_eq!(steps[1].typed, "é✓");
}

#[test]
fn typing_nothing_has_no_step() {
    let steps = typing_texts("", TypingOptions::default());
    assert!(steps.is_empty());
}
