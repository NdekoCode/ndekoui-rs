//! Which elements the Tab key reaches in a popup, as Base UI's `tabbable`
//! chooses them: focusable candidates with a tab index of 0 or more, in
//! document order, and one radio button per group.

use ndekoui_core::tabbable::{TabCandidate, tabbable_positions};

fn element(tab_index: i32) -> TabCandidate<'static> {
    TabCandidate {
        tab_index,
        is_focusable: true,
        radio_group: None,
        is_checked: false,
    }
}

fn radio(group: &'static str, is_checked: bool) -> TabCandidate<'static> {
    TabCandidate {
        tab_index: 0,
        is_focusable: true,
        radio_group: Some(group),
        is_checked,
    }
}

#[test]
fn candidates_keep_document_order() {
    let candidates = [element(0), element(3), element(0)];
    assert_eq!(tabbable_positions(&candidates), vec![0, 1, 2]);
}

#[test]
fn a_negative_tab_index_leaves_the_tab_order() {
    let candidates = [element(0), element(-1), element(0)];
    assert_eq!(tabbable_positions(&candidates), vec![0, 2]);
}

#[test]
fn an_element_that_cannot_take_focus_is_skipped() {
    let hidden = TabCandidate {
        is_focusable: false,
        ..element(0)
    };
    let candidates = [hidden, element(0)];
    assert_eq!(tabbable_positions(&candidates), vec![1]);
}

#[test]
fn a_radio_group_lets_the_checked_button_in() {
    let candidates = [
        radio("size", false),
        radio("size", true),
        radio("size", false),
    ];
    assert_eq!(tabbable_positions(&candidates), vec![1]);
}

#[test]
fn a_radio_group_with_nothing_checked_lets_the_first_button_in() {
    let candidates = [element(0), radio("size", false), radio("size", false)];
    assert_eq!(tabbable_positions(&candidates), vec![0, 1]);
}

#[test]
fn radio_groups_are_counted_apart() {
    let candidates = [
        radio("size", false),
        radio("colour", true),
        radio("size", true),
    ];
    assert_eq!(tabbable_positions(&candidates), vec![1, 2]);
}

#[test]
fn a_checked_radio_that_cannot_take_focus_leaves_the_group_to_the_first() {
    let disabled_checked = TabCandidate {
        is_focusable: false,
        ..radio("size", true)
    };
    let candidates = [radio("size", false), disabled_checked];
    assert_eq!(tabbable_positions(&candidates), vec![0]);
}

#[test]
fn a_radio_out_of_the_tab_order_still_holds_its_group() {
    let checked_out = TabCandidate {
        tab_index: -1,
        ..radio("size", true)
    };
    let candidates = [radio("size", false), checked_out];
    assert!(tabbable_positions(&candidates).is_empty());
}
