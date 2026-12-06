//! The state machine of a presence: an element that enters when it is
//! shown and leaves when it is hidden, as motion's `AnimatePresence` plays
//! it, including the height a look with `height: auto` measures.

use ndekoui_core::motion::{
    CubicBezier, Length, PresenceMotion, PresencePhase, PresenceReading, PresenceState,
    PresenceStep, Target, Transition,
};

const EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// Fades in for 250 ms and out for 125 ms.
const FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: Transition::tween(0.25, EASE),
    delay: 0.0,
    exit_transition: Transition::tween(0.125, EASE),
    exit_delay: 0.0,
};

const FOLDED: Target = Target {
    height: Some(Length::Px(0.0)),
    ..Target::NONE
};

const UNFOLDED: Target = Target {
    height: Some(Length::Auto),
    ..Target::NONE
};

/// Unfolds to the height of its content, and folds back.
const FOLD: PresenceMotion = PresenceMotion {
    initial: FOLDED,
    animate: UNFOLDED,
    exit: FOLDED,
    ..FADE
};

#[test]
fn an_element_shown_on_mount_rests() {
    let state = PresenceState::first(true);

    assert_eq!(state.phase, PresencePhase::Present);
    assert!(state.is_mounted());
    assert_eq!(state.step(&FADE), PresenceStep::Rest);
}

#[test]
fn an_element_hidden_on_mount_is_out_of_the_page() {
    let state = PresenceState::first(false);

    assert_eq!(state.phase, PresencePhase::Absent);
    assert!(!state.is_mounted());
    assert_eq!(state.step(&FADE), PresenceStep::Rest);
}

#[test]
fn a_shown_element_reads_its_content_then_enters() {
    let appearing = PresenceState::first(false).shown();
    assert_eq!(appearing.phase, PresencePhase::Appearing);
    assert!(appearing.is_mounted());
    let reading = PresenceStep::Read(PresenceReading::ContentHeight);
    assert_eq!(appearing.step(&FADE), reading);

    let entering = appearing.measured(48.0);
    assert_eq!(entering.phase, PresencePhase::Entering);
    assert_eq!(entering.content_height, Some(48.0));
    assert_eq!(entering.step(&FADE), PresenceStep::Wait(250.0));

    let present = entering.settled();
    assert_eq!(present.phase, PresencePhase::Present);
    assert_eq!(present.content_height, None);
}

#[test]
fn a_hidden_element_leaves_then_goes() {
    let leaving = PresenceState::first(true).hidden(&FADE);
    assert_eq!(leaving.phase, PresencePhase::Leaving);
    assert_eq!(leaving.step(&FADE), PresenceStep::Wait(125.0));

    let absent = leaving.settled();

    assert_eq!(absent.phase, PresencePhase::Absent);
    assert!(!absent.is_mounted());
}

#[test]
fn an_element_whose_look_sets_the_height_holds_it_before_it_leaves() {
    let holding = PresenceState::first(true).hidden(&FOLD);
    assert_eq!(holding.phase, PresencePhase::Holding);
    let reading = PresenceStep::Read(PresenceReading::Height);
    assert_eq!(holding.step(&FOLD), reading);

    let held = holding.measured(48.0);
    assert_eq!(held.phase, PresencePhase::Holding);
    assert_eq!(held.content_height, Some(48.0));
    assert_eq!(held.step(&FOLD), reading);

    let leaving = held.measured(48.0);
    assert_eq!(leaving.phase, PresencePhase::Leaving);
    assert_eq!(leaving.content_height, Some(48.0));
    assert_eq!(leaving.step(&FOLD), PresenceStep::Wait(125.0));
}

/// Opens to the width of its content and fades in, as a spinner that
/// makes room beside a label.
const OPEN: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        width: Some(Length::Px(0.0)),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        width: Some(Length::Auto),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        width: Some(Length::Px(0.0)),
        ..Target::NONE
    },
    ..FADE
};

#[test]
fn an_element_whose_look_sets_the_width_reads_and_holds_its_width() {
    let appearing = PresenceState::first(false).shown();
    let content_reading = PresenceStep::Read(PresenceReading::ContentWidth);
    assert_eq!(appearing.step(&OPEN), content_reading);
    assert_eq!(OPEN.style(&appearing), "opacity:0;width:0px");

    let entering = appearing.measured(16.0);
    let entering_style = OPEN.style(&entering);
    assert!(entering_style.starts_with("opacity:1;width:16px;"));

    let present = entering.settled();
    assert_eq!(OPEN.style(&present), "opacity:1;width:auto");

    let holding = present.hidden(&OPEN);
    assert_eq!(holding.phase, PresencePhase::Holding);
    let held_reading = PresenceStep::Read(PresenceReading::Width);
    assert_eq!(holding.step(&OPEN), held_reading);
}

#[test]
fn an_element_shown_while_it_holds_rests_again() {
    let holding = PresenceState::first(true).hidden(&FOLD);

    let shown = holding.shown();

    assert_eq!(shown.phase, PresencePhase::Present);
    assert_eq!(shown.content_height, None);
}

#[test]
fn an_element_shown_while_it_leaves_returns_from_where_it_stands() {
    let entering = PresenceState::first(false).shown().measured(48.0);
    let leaving = entering.hidden(&FOLD);
    assert_eq!(leaving.phase, PresencePhase::Leaving);
    assert_eq!(leaving.content_height, Some(48.0));

    let returning = leaving.shown();
    assert_eq!(returning.phase, PresencePhase::Returning);
    assert_eq!(returning.content_height, Some(48.0));
    let reading = PresenceStep::Read(PresenceReading::ContentHeight);
    assert_eq!(returning.step(&FOLD), reading);

    let entering_again = returning.measured(60.0);
    assert_eq!(entering_again.phase, PresencePhase::Entering);
    assert_eq!(entering_again.content_height, Some(60.0));
}

#[test]
fn an_element_hidden_before_it_enters_goes_at_once() {
    let appearing = PresenceState::first(false).shown();

    let hidden = appearing.hidden(&FADE);

    assert_eq!(hidden.phase, PresencePhase::Absent);
}

#[test]
fn an_element_moves_on_when_the_page_cannot_measure() {
    let appearing = PresenceState::first(false).shown();
    let holding = PresenceState::first(true).hidden(&FOLD);

    let entering = appearing.unmeasured();
    let leaving = holding.unmeasured();

    assert_eq!(entering.phase, PresencePhase::Entering);
    assert_eq!(entering.content_height, None);
    assert_eq!(leaving.phase, PresencePhase::Leaving);
    assert_eq!(leaving.content_height, None);
}

#[test]
fn toggling_shows_or_hides() {
    let shown = PresenceState::first(false).toggled(true, &FADE);
    let hidden = PresenceState::first(true).toggled(false, &FADE);

    assert_eq!(shown.phase, PresencePhase::Appearing);
    assert_eq!(hidden.phase, PresencePhase::Leaving);
}

#[test]
fn a_change_without_a_move_does_nothing() {
    let present = PresenceState::first(true);
    let absent = PresenceState::first(false);

    assert_eq!(present.shown(), present);
    assert_eq!(present.settled(), present);
    assert_eq!(present.measured(10.0), present);
    assert_eq!(absent.hidden(&FADE), absent);
    assert_eq!(absent.settled(), absent);
}

#[test]
fn a_delay_adds_to_the_wait() {
    let delayed = PresenceMotion {
        delay: 0.5,
        exit_delay: 0.25,
        ..FADE
    };
    let entering = PresenceState::first(false).shown().measured(0.0);
    let leaving = PresenceState::first(true).hidden(&delayed);

    assert_eq!(entering.step(&delayed), PresenceStep::Wait(750.0));
    assert_eq!(leaving.step(&delayed), PresenceStep::Wait(375.0));
}

#[test]
fn a_negative_delay_shortens_the_wait_down_to_none() {
    let early = PresenceMotion {
        exit_delay: -1.0,
        ..FADE
    };
    let leaving = PresenceState::first(true).hidden(&early);

    assert_eq!(leaving.step(&early), PresenceStep::Wait(0.0));
}

#[test]
fn an_instant_move_waits_for_nothing() {
    let instant = PresenceMotion {
        transition: Transition::Instant,
        exit_transition: Transition::Instant,
        ..FADE
    };
    let entering = PresenceState::first(false).shown().measured(0.0);

    assert_eq!(entering.step(&instant), PresenceStep::Wait(0.0));
}

#[test]
fn a_row_of_a_list_starts_as_its_list_says() {
    let at_rest = PresenceState::first_in_list(true);
    let joining = PresenceState::first_in_list(false);

    assert_eq!(at_rest.phase, PresencePhase::Present);
    assert_eq!(joining.phase, PresencePhase::Appearing);
}

#[test]
fn a_row_that_has_left_stays_in_the_page_until_its_list_drops_it() {
    let leaving = PresenceState::first(true).hidden(&FADE);
    let absent = leaving.settled();

    let left = absent.in_list();
    let still_leaving = leaving.in_list();

    assert_eq!(left.phase, PresencePhase::Left);
    assert!(left.is_mounted());
    assert_eq!(left.step(&FADE), PresenceStep::Rest);
    assert_eq!(still_leaving, leaving);
}

#[test]
fn a_row_that_has_left_returns_when_its_key_comes_back() {
    let left = PresenceState::first(false).in_list();

    let returning = left.shown();

    assert_eq!(returning.phase, PresencePhase::Returning);
}

#[test]
fn a_moving_element_names_the_properties_its_transition_moves() {
    let rolled = PresenceMotion {
        exit: Target {
            css: &[("transform", "translateY(-110%)"), ("filter", "blur(4px)")],
            ..Target::NONE
        },
        ..FADE
    };
    let entering = PresenceState::first(false).shown().measured(40.0);
    let leaving = PresenceState::first(true).hidden(&FADE);
    let resting = PresenceState::first(true);

    let rolled_leaving = rolled.moving_properties(&leaving);

    assert_eq!(FADE.moving_properties(&entering), vec!["opacity"]);
    assert_eq!(FADE.moving_properties(&leaving), vec!["opacity"]);
    assert_eq!(FOLD.moving_properties(&entering), vec!["height"]);
    assert_eq!(rolled_leaving, vec!["transform", "filter"]);
    assert!(FADE.moving_properties(&resting).is_empty());
}

/// A surface that folds with a slow tween while it fades out faster, its
/// padding closing with its height.
const SURFACE_FOLD: PresenceMotion = PresenceMotion {
    initial: FOLDED,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(Transition::tween(0.1, EASE)),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        padding_top: Some(0.0),
        padding_bottom: Some(0.0),
        opacity_transition: Some(Transition::tween(0.5, EASE)),
        ..Target::NONE
    },
    ..FADE
};

#[test]
fn a_look_with_its_own_opacity_transition_moves_opacity_with_it() {
    let entering = PresenceState::first(false).shown().measured(40.0);

    let style = SURFACE_FOLD.style(&entering);

    let expected = "height:40px;opacity:1;transition:height 250ms cubic-bezier(0.23, 1, 0.32, 1), opacity 100ms cubic-bezier(0.23, 1, 0.32, 1)";
    assert_eq!(style, expected);
    assert_eq!(entering.step(&SURFACE_FOLD), PresenceStep::Wait(250.0));
}

#[test]
fn a_look_that_closes_its_padding_moves_it_with_its_height() {
    let holding = PresenceState::first(true).hidden(&SURFACE_FOLD);
    let leaving = holding.measured(40.0).measured(40.0);
    assert_eq!(leaving.phase, PresencePhase::Leaving);

    let style = SURFACE_FOLD.style(&leaving);

    let expected = "height:0px;opacity:0;padding-top:0px;padding-bottom:0px;transition:height 125ms cubic-bezier(0.23, 1, 0.32, 1), opacity 500ms cubic-bezier(0.23, 1, 0.32, 1), padding-top 125ms cubic-bezier(0.23, 1, 0.32, 1), padding-bottom 125ms cubic-bezier(0.23, 1, 0.32, 1)";
    assert_eq!(style, expected);
    let moving = SURFACE_FOLD.moving_properties(&leaving);
    assert_eq!(
        moving,
        ["height", "opacity", "padding-top", "padding-bottom"]
    );
    assert_eq!(leaving.step(&SURFACE_FOLD), PresenceStep::Wait(500.0));
}

const CLIPPED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

/// A row that opens with its overflow clipped, and lets it show once open,
/// as `transitionEnd: { overflow: 'visible' }`.
const ROW: PresenceMotion = PresenceMotion {
    initial: CLIPPED,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: CLIPPED,
    ..FADE
};

#[test]
fn a_look_at_rest_writes_its_rest_css_last() {
    let present = PresenceState::first(true);

    let style = ROW.style(&present);

    assert_eq!(style, "height:auto;opacity:1;overflow:visible");
}

#[test]
fn an_entering_element_keeps_the_initial_value_of_a_rest_css_property() {
    let entering = PresenceState::first(false).shown().measured(40.0);

    let style = ROW.style(&entering);

    let expected = "height:40px;opacity:1;overflow:hidden;transition:height 250ms cubic-bezier(0.23, 1, 0.32, 1), opacity 250ms cubic-bezier(0.23, 1, 0.32, 1)";
    assert_eq!(style, expected);
}

#[test]
fn a_holding_element_rests_then_leaves_with_the_exit_css() {
    let held = PresenceState::first(true).hidden(&ROW).measured(40.0);
    let held_style = ROW.style(&held);
    assert_eq!(held_style, "height:40px;opacity:1;overflow:visible");

    let leaving = held.measured(40.0);
    let style = ROW.style(&leaving);

    assert_eq!(leaving.phase, PresencePhase::Leaving);
    assert!(style.starts_with("overflow:hidden;height:0px;opacity:0;transition:"));
}
