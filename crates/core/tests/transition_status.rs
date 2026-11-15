//! The transition status of an element a condition shows, as Base UI's
//! `useTransitionStatus` and `useOpenChangeComplete` walk it: at rest when
//! shown from the start, entering with its starting look for one frame,
//! leaving with its ending look until its animations finish.

use ndekoui_core::transition_status::{TransitionState, TransitionStatus};

#[test]
fn an_element_shown_from_the_start_draws_at_rest() {
    let state = TransitionState::new(true);

    assert!(state.is_mounted());
    assert_eq!(state.status(), None);
    assert_eq!(state.starting_style(), None);
    assert_eq!(state.ending_style(), None);
}

#[test]
fn an_element_hidden_from_the_start_is_not_in_the_page() {
    let state = TransitionState::new(false);

    assert!(!state.is_mounted());
    assert!(!state.waits_for_frame(false));
    assert!(!state.waits_for_animations(false));
}

#[test]
fn a_shown_element_enters_with_its_starting_look() {
    let hidden = TransitionState::new(false);

    let shown = hidden.toggled(true);

    assert!(shown.is_mounted());
    assert_eq!(shown.status(), Some(TransitionStatus::Starting));
    assert_eq!(shown.starting_style(), Some(""));
    assert_eq!(shown.ending_style(), None);
    assert!(shown.waits_for_frame(true));
}

#[test]
fn an_entering_element_takes_its_rest_look_after_a_frame() {
    let shown = TransitionState::new(false).toggled(true);

    let drawn = shown.frame_drawn(true);

    assert!(drawn.is_mounted());
    assert_eq!(drawn.status(), None);
    assert!(!drawn.waits_for_frame(true));
}

#[test]
fn a_hidden_element_leaves_with_its_ending_look() {
    let shown = TransitionState::new(true);

    let hidden = shown.toggled(false);

    assert!(hidden.is_mounted());
    assert_eq!(hidden.status(), Some(TransitionStatus::Ending));
    assert_eq!(hidden.ending_style(), Some(""));
    assert!(hidden.waits_for_animations(false));
    assert!(!hidden.waits_for_frame(false));
}

#[test]
fn a_leaving_element_keeps_its_ending_look_through_frames() {
    let hidden = TransitionState::new(true).toggled(false);

    let drawn = hidden.frame_drawn(false);

    assert_eq!(drawn, hidden);
}

#[test]
fn a_leaving_element_leaves_the_page_once_its_animations_finish() {
    let hidden = TransitionState::new(true).toggled(false);

    let finished = hidden.animations_finished(false);

    assert!(!finished.is_mounted());
    assert_eq!(finished.status(), None);
}

#[test]
fn an_element_shown_again_while_leaving_stays_and_drops_its_ending_look() {
    let leaving = TransitionState::new(true).toggled(false);

    let shown_again = leaving.toggled(true);

    assert!(shown_again.is_mounted());
    assert_eq!(shown_again.status(), Some(TransitionStatus::Ending));
    assert!(shown_again.waits_for_frame(true));
    let drawn = shown_again.frame_drawn(true);
    assert_eq!(drawn.status(), None);
    assert!(drawn.is_mounted());
}

#[test]
fn finished_animations_keep_an_element_shown_again() {
    let shown_again = TransitionState::new(true).toggled(false).toggled(true);

    let finished = shown_again.animations_finished(true);

    assert_eq!(finished, shown_again);
}

#[test]
fn an_element_hidden_while_entering_starts_leaving() {
    let entering = TransitionState::new(false).toggled(true);

    let hidden = entering.toggled(false);

    assert_eq!(hidden.status(), Some(TransitionStatus::Ending));
    assert!(hidden.waits_for_animations(false));
}

#[test]
fn hiding_twice_changes_nothing() {
    let hidden = TransitionState::new(true).toggled(false);

    let again = hidden.toggled(false);

    assert_eq!(again, hidden);
}

#[test]
fn showing_a_shown_element_changes_nothing() {
    let shown = TransitionState::new(true);

    let again = shown.toggled(true);

    assert_eq!(again, shown);
}
