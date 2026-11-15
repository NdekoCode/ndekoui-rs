//! Steps through a list with disabled items, as Base UI's list helpers take
//! them for composites, menus and selects.

use ndekoui_core::list_index::{
    ListStep, StepLanding, first_enabled, is_outside, last_enabled, next_position, step_to_enabled,
};

const ALL_ENABLED: [bool; 4] = [false, false, false, false];
const ENDS_DISABLED: [bool; 5] = [true, false, false, false, true];
const ALL_DISABLED: [bool; 3] = [true, true, true];

const FORWARD: ListStep = ListStep {
    backwards: false,
    loops: false,
    allows_escape: false,
};

const BACKWARD: ListStep = ListStep {
    backwards: true,
    loops: false,
    allows_escape: false,
};

const LOOPING_FORWARD: ListStep = ListStep {
    backwards: false,
    loops: true,
    allows_escape: false,
};

const LOOPING_BACKWARD: ListStep = ListStep {
    backwards: true,
    loops: true,
    allows_escape: false,
};

const ESCAPING_FORWARD: ListStep = ListStep {
    backwards: false,
    loops: true,
    allows_escape: true,
};

const ESCAPING_BACKWARD: ListStep = ListStep {
    backwards: true,
    loops: true,
    allows_escape: true,
};

fn at(index: usize) -> StepLanding {
    StepLanding {
        index: Some(index),
        wrapped: false,
    }
}

fn wrapped_to(index: usize) -> StepLanding {
    StepLanding {
        index: Some(index),
        wrapped: true,
    }
}

const NOWHERE: StepLanding = StepLanding {
    index: None,
    wrapped: false,
};

#[test]
fn a_position_outside_the_list_names_no_item() {
    assert!(is_outside(3, -1));
    assert!(is_outside(3, 3));
    assert!(!is_outside(3, 0));
    assert!(!is_outside(3, 2));
    assert!(is_outside(0, 0));
}

#[test]
fn a_step_skips_disabled_items() {
    let flags = [false, true, true, false];
    assert_eq!(step_to_enabled(&flags, 0, false), 3);
    assert_eq!(step_to_enabled(&flags, 3, true), 0);
}

#[test]
fn a_step_with_no_enabled_item_ahead_leaves_the_list() {
    let flags = [false, true, true];
    assert_eq!(step_to_enabled(&flags, 0, false), 3);
    assert_eq!(step_to_enabled(&flags, 0, true), -1);
}

#[test]
fn the_first_and_last_enabled_items_skip_disabled_ends() {
    assert_eq!(first_enabled(&ENDS_DISABLED), 1);
    assert_eq!(last_enabled(&ENDS_DISABLED), 3);
    assert_eq!(first_enabled(&ALL_ENABLED), 0);
    assert_eq!(last_enabled(&ALL_ENABLED), 3);
}

#[test]
fn a_list_without_enabled_items_has_its_ends_outside() {
    assert_eq!(first_enabled(&ALL_DISABLED), 3);
    assert_eq!(last_enabled(&ALL_DISABLED), -1);
    assert_eq!(first_enabled(&[]), 0);
    assert_eq!(last_enabled(&[]), -1);
}

#[test]
fn a_step_that_does_not_loop_stays_at_the_end() {
    assert_eq!(next_position(&ALL_ENABLED, 1, FORWARD), at(2));
    assert_eq!(next_position(&ALL_ENABLED, 3, FORWARD), at(3));
    assert_eq!(next_position(&ALL_ENABLED, 0, BACKWARD), at(0));
    assert_eq!(next_position(&ENDS_DISABLED, 3, FORWARD), at(3));
    assert_eq!(next_position(&ENDS_DISABLED, 1, BACKWARD), at(1));
}

#[test]
fn a_step_from_nowhere_enters_at_the_first_enabled_item() {
    assert_eq!(next_position(&ENDS_DISABLED, -1, FORWARD), at(1));
    assert_eq!(next_position(&ENDS_DISABLED, -1, BACKWARD), at(1));
    assert_eq!(next_position(&ENDS_DISABLED, -1, LOOPING_FORWARD), at(1));
}

#[test]
fn a_looping_step_wraps_to_the_other_end() {
    assert_eq!(
        next_position(&ALL_ENABLED, 3, LOOPING_FORWARD),
        wrapped_to(0)
    );
    assert_eq!(
        next_position(&ALL_ENABLED, 0, LOOPING_BACKWARD),
        wrapped_to(3)
    );
    assert_eq!(
        next_position(&ENDS_DISABLED, 3, LOOPING_FORWARD),
        wrapped_to(1)
    );
    assert_eq!(
        next_position(&ENDS_DISABLED, 1, LOOPING_BACKWARD),
        wrapped_to(3)
    );
}

#[test]
fn a_looping_step_inside_the_list_moves_one_enabled_item() {
    assert_eq!(next_position(&ENDS_DISABLED, 1, LOOPING_FORWARD), at(2));
    assert_eq!(next_position(&ENDS_DISABLED, 3, LOOPING_BACKWARD), at(2));
}

#[test]
fn an_escaping_step_leaves_the_list_from_its_end() {
    assert_eq!(next_position(&ALL_ENABLED, 3, ESCAPING_FORWARD), NOWHERE);
    assert_eq!(next_position(&ALL_ENABLED, 0, ESCAPING_BACKWARD), NOWHERE);
    assert_eq!(next_position(&ALL_ENABLED, 1, ESCAPING_FORWARD), at(2));
}

#[test]
fn an_escaping_step_from_outside_enters_at_the_far_end() {
    assert_eq!(
        next_position(&ALL_ENABLED, 4, ESCAPING_FORWARD),
        wrapped_to(0)
    );
    assert_eq!(
        next_position(&ALL_ENABLED, -1, ESCAPING_BACKWARD),
        wrapped_to(3)
    );
}

#[test]
fn a_list_without_enabled_items_lands_nowhere() {
    assert_eq!(next_position(&ALL_DISABLED, -1, FORWARD), NOWHERE);
    assert_eq!(next_position(&[], -1, LOOPING_FORWARD).index, None);
}
