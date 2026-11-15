//! The roving focus of a composite, as Base UI's `useCompositeRoot` moves
//! it in a toggle group, a tab list or a radio group: the arrows in the
//! group's orientation, Home and End, the loop, the reading direction, the
//! modifier keys and the disabled items.

use ndekoui_core::composite::{
    CompositeItem, CompositeOptions, CompositeOrientation, Modifiers, composite_key_down,
    highlight_after_change, initial_highlight, item_tab_index,
};

const ENABLED: CompositeItem = CompositeItem {
    disabled: false,
    active: false,
};

const DISABLED: CompositeItem = CompositeItem {
    disabled: true,
    active: false,
};

const ACTIVE: CompositeItem = CompositeItem {
    disabled: false,
    active: true,
};

const DISABLED_ACTIVE: CompositeItem = CompositeItem {
    disabled: true,
    active: true,
};

const NO_MODIFIER: Modifiers = Modifiers {
    shift: false,
    control: false,
    alt: false,
    meta: false,
};

const SHIFT: Modifiers = Modifiers {
    shift: true,
    control: false,
    alt: false,
    meta: false,
};

const META: Modifiers = Modifiers {
    shift: false,
    control: false,
    alt: false,
    meta: true,
};

/// A toggle group as ndekoui draws it: across the page, looping, with Home
/// and End.
const TOGGLE_GROUP: CompositeOptions = CompositeOptions {
    orientation: CompositeOrientation::Horizontal,
    loops: true,
    home_and_end: true,
    rtl: false,
    ignores_modifiers: false,
};

const VERTICAL_GROUP: CompositeOptions = CompositeOptions {
    orientation: CompositeOrientation::Vertical,
    ..TOGGLE_GROUP
};

const RIGHT_TO_LEFT_GROUP: CompositeOptions = CompositeOptions {
    rtl: true,
    ..TOGGLE_GROUP
};

const NON_LOOPING_GROUP: CompositeOptions = CompositeOptions {
    loops: false,
    ..TOGGLE_GROUP
};

/// A radio group: every arrow, no Home or End, modifiers ignored.
const RADIO_GROUP: CompositeOptions = CompositeOptions {
    orientation: CompositeOrientation::Both,
    loops: true,
    home_and_end: false,
    rtl: false,
    ignores_modifiers: true,
};

const THREE: [CompositeItem; 3] = [ENABLED, ENABLED, ENABLED];

fn press(
    options: CompositeOptions,
    key: &str,
    highlighted: usize,
    items: &[CompositeItem],
) -> Option<usize> {
    composite_key_down(options, key, NO_MODIFIER, highlighted, items)
}

#[test]
fn the_highlighted_item_alone_is_in_the_tab_order() {
    assert_eq!(item_tab_index(true), 0);
    assert_eq!(item_tab_index(false), -1);
}

#[test]
fn the_arrows_across_the_page_move_a_horizontal_group() {
    assert_eq!(press(TOGGLE_GROUP, "ArrowRight", 0, &THREE), Some(1));
    assert_eq!(press(TOGGLE_GROUP, "ArrowLeft", 1, &THREE), Some(0));
    assert_eq!(press(TOGGLE_GROUP, "ArrowDown", 0, &THREE), None);
    assert_eq!(press(TOGGLE_GROUP, "ArrowUp", 1, &THREE), None);
}

#[test]
fn the_arrows_down_the_page_move_a_vertical_group() {
    assert_eq!(press(VERTICAL_GROUP, "ArrowDown", 0, &THREE), Some(1));
    assert_eq!(press(VERTICAL_GROUP, "ArrowUp", 1, &THREE), Some(0));
    assert_eq!(press(VERTICAL_GROUP, "ArrowRight", 0, &THREE), None);
    assert_eq!(press(VERTICAL_GROUP, "ArrowLeft", 1, &THREE), None);
}

#[test]
fn every_arrow_moves_a_group_that_lies_both_ways() {
    assert_eq!(press(RADIO_GROUP, "ArrowRight", 0, &THREE), Some(1));
    assert_eq!(press(RADIO_GROUP, "ArrowDown", 0, &THREE), Some(1));
    assert_eq!(press(RADIO_GROUP, "ArrowLeft", 1, &THREE), Some(0));
    assert_eq!(press(RADIO_GROUP, "ArrowUp", 1, &THREE), Some(0));
}

#[test]
fn the_focus_loops_from_one_end_to_the_other() {
    assert_eq!(press(TOGGLE_GROUP, "ArrowRight", 2, &THREE), Some(0));
    assert_eq!(press(TOGGLE_GROUP, "ArrowLeft", 0, &THREE), Some(2));
}

#[test]
fn the_focus_stops_at_the_ends_without_the_loop() {
    assert_eq!(press(NON_LOOPING_GROUP, "ArrowRight", 2, &THREE), None);
    assert_eq!(press(NON_LOOPING_GROUP, "ArrowLeft", 0, &THREE), None);
    assert_eq!(press(NON_LOOPING_GROUP, "ArrowRight", 1, &THREE), Some(2));
}

#[test]
fn right_to_left_swaps_the_arrows_across_the_page() {
    assert_eq!(press(RIGHT_TO_LEFT_GROUP, "ArrowLeft", 0, &THREE), Some(1));
    assert_eq!(press(RIGHT_TO_LEFT_GROUP, "ArrowRight", 1, &THREE), Some(0));
}

#[test]
fn home_and_end_reach_the_enabled_ends() {
    let items = [DISABLED, ENABLED, ENABLED, ENABLED, DISABLED];
    assert_eq!(press(TOGGLE_GROUP, "Home", 3, &items), Some(1));
    assert_eq!(press(TOGGLE_GROUP, "End", 1, &items), Some(3));
}

#[test]
fn home_and_end_at_their_end_do_nothing() {
    assert_eq!(press(TOGGLE_GROUP, "Home", 0, &THREE), None);
    assert_eq!(press(TOGGLE_GROUP, "End", 2, &THREE), None);
}

#[test]
fn home_and_end_do_nothing_when_the_group_leaves_them_out() {
    assert_eq!(press(RADIO_GROUP, "Home", 2, &THREE), None);
    assert_eq!(press(RADIO_GROUP, "End", 0, &THREE), None);
}

#[test]
fn the_arrows_skip_disabled_items() {
    let items = [ENABLED, DISABLED, ENABLED];
    assert_eq!(press(TOGGLE_GROUP, "ArrowRight", 0, &items), Some(2));
    assert_eq!(press(TOGGLE_GROUP, "ArrowLeft", 2, &items), Some(0));
}

#[test]
fn the_loop_wraps_to_the_enabled_ends() {
    let items = [DISABLED, ENABLED, ENABLED, DISABLED];
    assert_eq!(press(TOGGLE_GROUP, "ArrowRight", 2, &items), Some(1));
    assert_eq!(press(TOGGLE_GROUP, "ArrowLeft", 1, &items), Some(2));
}

#[test]
fn a_group_with_one_enabled_item_keeps_the_focus() {
    let items = [DISABLED, ENABLED, DISABLED];
    assert_eq!(press(TOGGLE_GROUP, "ArrowRight", 1, &items), None);
    assert_eq!(press(TOGGLE_GROUP, "ArrowLeft", 1, &items), None);
}

#[test]
fn a_modifier_key_stops_the_arrows() {
    let shifted = composite_key_down(TOGGLE_GROUP, "ArrowRight", SHIFT, 0, &THREE);
    let with_meta = composite_key_down(TOGGLE_GROUP, "End", META, 0, &THREE);
    assert_eq!(shifted, None);
    assert_eq!(with_meta, None);
}

#[test]
fn a_radio_group_moves_while_a_modifier_is_held() {
    let shifted = composite_key_down(RADIO_GROUP, "ArrowDown", SHIFT, 0, &THREE);
    assert_eq!(shifted, Some(1));
}

#[test]
fn other_keys_leave_the_focus() {
    assert_eq!(press(TOGGLE_GROUP, "Enter", 0, &THREE), None);
    assert_eq!(press(TOGGLE_GROUP, " ", 0, &THREE), None);
    assert_eq!(press(TOGGLE_GROUP, "Tab", 0, &THREE), None);
    assert_eq!(press(TOGGLE_GROUP, "a", 0, &THREE), None);
    assert_eq!(press(TOGGLE_GROUP, "PageDown", 0, &THREE), None);
}

#[test]
fn an_empty_group_moves_nowhere() {
    assert_eq!(press(TOGGLE_GROUP, "ArrowRight", 0, &[]), None);
    assert_eq!(press(TOGGLE_GROUP, "End", 0, &[]), None);
}

#[test]
fn the_first_tab_stop_is_the_first_item() {
    assert_eq!(initial_highlight(&THREE, 0), 0);
}

#[test]
fn the_active_item_takes_the_first_tab_stop() {
    let items = [ENABLED, ENABLED, ACTIVE];
    assert_eq!(initial_highlight(&items, 0), 2);
}

#[test]
fn a_disabled_first_item_passes_the_first_tab_stop_on() {
    let items = [DISABLED, DISABLED, ENABLED];
    assert_eq!(initial_highlight(&items, 0), 2);
}

#[test]
fn a_group_of_disabled_items_keeps_its_tab_stop() {
    let items = [DISABLED, DISABLED];
    assert_eq!(initial_highlight(&items, 0), 0);
}

#[test]
fn the_tab_stop_follows_its_item_when_others_come_or_go() {
    assert_eq!(highlight_after_change(&THREE, 1, Some(2)), 2);
    assert_eq!(highlight_after_change(&THREE, 2, Some(0)), 0);
}

#[test]
fn the_item_that_takes_a_removed_one_place_keeps_the_tab_stop() {
    assert_eq!(highlight_after_change(&THREE, 1, None), 1);
}

#[test]
fn a_removed_item_without_an_enabled_replacement_passes_the_tab_stop_on() {
    let items = [ENABLED, DISABLED];
    assert_eq!(highlight_after_change(&items, 1, None), 0);
    assert_eq!(highlight_after_change(&items, 5, None), 0);
}

#[test]
fn the_fallback_prefers_the_active_enabled_item() {
    let items = [ENABLED, DISABLED_ACTIVE, ACTIVE];
    assert_eq!(highlight_after_change(&items, 7, None), 2);
}

#[test]
fn the_fallback_of_a_disabled_group_is_the_first_item() {
    let items = [DISABLED, DISABLED];
    assert_eq!(highlight_after_change(&items, 3, None), 0);
}
