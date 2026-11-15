//! The transition status of an element a condition shows, as Base UI's
//! `useTransitionStatus` and `useOpenChangeComplete` walk it: at rest when
//! shown from the start, entering with its starting look for one frame,
//! leaving with its ending look until its animations finish, with the idle
//! step, the deferred ending look and the entry on creation that a part can
//! ask for.

use ndekoui_core::transition_status::{TransitionOptions, TransitionState, TransitionStatus};

/// A part with Base UI's `enableIdleState`.
const IDLE_STEP: TransitionOptions = TransitionOptions {
    enable_idle_state: true,
    defer_ending_state: false,
    animate_initial_open: false,
};

/// A part with Base UI's `deferEndingState`.
const DEFERRED_ENDING: TransitionOptions = TransitionOptions {
    enable_idle_state: false,
    defer_ending_state: true,
    animate_initial_open: false,
};

/// A collapsible panel, which asks for both.
const COLLAPSIBLE: TransitionOptions = TransitionOptions {
    enable_idle_state: true,
    defer_ending_state: true,
    animate_initial_open: false,
};

/// A part with Base UI's `animateInitialOpen`.
const ENTRY_ON_CREATION: TransitionOptions = TransitionOptions {
    enable_idle_state: false,
    defer_ending_state: false,
    animate_initial_open: true,
};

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

#[test]
fn the_default_options_walk_the_element_as_new_does() {
    let options = TransitionOptions::default();

    let shown = TransitionState::with_options(true, options);
    let hidden = TransitionState::with_options(false, options);

    assert_eq!(shown, TransitionState::new(true));
    assert_eq!(hidden, TransitionState::new(false));
}

#[test]
fn with_the_idle_step_an_element_shown_from_the_start_is_idle() {
    let state = TransitionState::with_options(true, IDLE_STEP);

    assert!(state.is_mounted());
    assert_eq!(state.status(), Some(TransitionStatus::Idle));
    assert_eq!(state.starting_style(), None);
    assert_eq!(state.ending_style(), None);
    assert!(!state.waits_for_frame(true));
}

#[test]
fn with_the_idle_step_an_element_hidden_from_the_start_has_no_status() {
    let state = TransitionState::with_options(false, IDLE_STEP);

    assert!(!state.is_mounted());
    assert_eq!(state.status(), None);
}

#[test]
fn with_the_idle_step_an_entering_element_is_idle_after_a_frame() {
    let shown = TransitionState::with_options(false, IDLE_STEP).toggled(true);

    assert_eq!(shown.status(), Some(TransitionStatus::Starting));
    assert!(shown.waits_for_frame(true));
    let drawn = shown.frame_drawn(true);
    assert_eq!(drawn.status(), Some(TransitionStatus::Idle));
    assert!(!drawn.waits_for_frame(true));
}

#[test]
fn with_the_idle_step_an_element_shown_again_while_leaving_enters_over() {
    let leaving = TransitionState::with_options(true, IDLE_STEP).toggled(false);

    let shown_again = leaving.toggled(true);

    assert_eq!(leaving.status(), Some(TransitionStatus::Ending));
    assert_eq!(shown_again.status(), Some(TransitionStatus::Starting));
    assert_eq!(shown_again.starting_style(), Some(""));
    assert_eq!(shown_again.ending_style(), None);
    let drawn = shown_again.frame_drawn(true);
    assert_eq!(drawn.status(), Some(TransitionStatus::Idle));
}

#[test]
fn a_deferred_ending_look_comes_a_frame_late() {
    let hidden = TransitionState::with_options(true, DEFERRED_ENDING).toggled(false);

    assert!(hidden.is_mounted());
    assert_eq!(hidden.status(), None);
    assert_eq!(hidden.ending_style(), None);
    assert!(hidden.waits_for_frame(false));
    let drawn = hidden.frame_drawn(false);
    assert_eq!(drawn.status(), Some(TransitionStatus::Ending));
    assert_eq!(drawn.ending_style(), Some(""));
    assert!(!drawn.waits_for_frame(false));
}

#[test]
fn an_element_hidden_while_entering_keeps_its_starting_look_until_its_deferred_ending() {
    let entering = TransitionState::with_options(false, DEFERRED_ENDING).toggled(true);

    let hidden = entering.toggled(false);

    assert_eq!(hidden.status(), Some(TransitionStatus::Starting));
    let drawn = hidden.frame_drawn(false);
    assert_eq!(drawn.status(), Some(TransitionStatus::Ending));
}

#[test]
fn a_collapsible_panel_goes_from_idle_to_ending_a_frame_after_it_closes() {
    let closed = TransitionState::with_options(true, COLLAPSIBLE).toggled(false);

    assert!(closed.is_mounted());
    assert_eq!(closed.status(), Some(TransitionStatus::Idle));
    let drawn = closed.frame_drawn(false);
    assert_eq!(drawn.status(), Some(TransitionStatus::Ending));
}

#[test]
fn an_element_shown_from_the_start_can_enter() {
    let state = TransitionState::with_options(true, ENTRY_ON_CREATION);

    assert!(state.is_mounted());
    assert_eq!(state.status(), Some(TransitionStatus::Starting));
    assert_eq!(state.starting_style(), Some(""));
    assert!(state.waits_for_frame(true));
    let drawn = state.frame_drawn(true);
    assert_eq!(drawn.status(), None);
}

#[test]
fn an_element_hidden_from_the_start_waits_to_be_shown_before_it_enters() {
    let state = TransitionState::with_options(false, ENTRY_ON_CREATION);

    assert!(!state.is_mounted());
    assert_eq!(state.status(), None);
    assert!(!state.waits_for_frame(false));
}

#[test]
fn a_leaving_element_taken_out_drops_its_ending_look() {
    let leaving = TransitionState::new(true).toggled(false);

    let taken_out = leaving.mounted_set(false, false);

    assert!(!taken_out.is_mounted());
    assert_eq!(taken_out.status(), None);
    assert_eq!(taken_out, leaving.animations_finished(false));
}

#[test]
fn a_shown_element_taken_out_comes_back_with_its_starting_look() {
    let shown = TransitionState::new(true);

    let taken_out = shown.mounted_set(true, false);

    assert!(taken_out.is_mounted());
    assert_eq!(taken_out.status(), Some(TransitionStatus::Starting));
}

#[test]
fn an_element_put_in_the_page_as_it_shows_draws_at_rest() {
    let hidden = TransitionState::new(false);

    let put_in = hidden.mounted_set(true, true);

    assert!(put_in.is_mounted());
    assert_eq!(put_in.status(), None);
    assert!(!put_in.waits_for_frame(true));
}

#[test]
fn putting_a_mounted_element_in_the_page_again_changes_nothing() {
    let shown = TransitionState::new(true);

    let again = shown.mounted_set(true, true);

    assert_eq!(again, shown);
}
