//! The accordion of Base UI 1.9.0: which items stay open as one opens or
//! closes, and each item's `data-index`.

use ndekoui_core::accordion::{
    ACCORDION_PANEL_VARIABLES, NO_INDEX, is_item_open, item_index, next_value,
};

fn values(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn a_single_accordion_opens_one_item_in_place_of_the_other() {
    let current = values(&["plan"]);
    let next = next_value(&current, "export", true, false);
    assert_eq!(next, values(&["export"]));
}

#[test]
fn a_single_accordion_closes_its_open_item() {
    let current = values(&["plan"]);
    let next = next_value(&current, "plan", false, false);
    assert!(next.is_empty());
}

#[test]
fn a_single_accordion_toggles_whatever_the_item_asks() {
    let current = values(&["plan"]);
    let closes = next_value(&current, "plan", true, false);
    let opens = next_value(&current, "export", false, false);
    assert!(closes.is_empty());
    assert_eq!(opens, values(&["export"]));
}

#[test]
fn a_single_accordion_opens_from_nothing() {
    let next = next_value(&[], "plan", true, false);
    assert_eq!(next, values(&["plan"]));
}

#[test]
fn a_multiple_accordion_adds_items_in_opening_order() {
    let current = values(&["export"]);
    let next = next_value(&current, "plan", true, true);
    assert_eq!(next, values(&["export", "plan"]));
}

#[test]
fn a_multiple_accordion_drops_the_closing_item_only() {
    let current = values(&["plan", "private", "export"]);
    let next = next_value(&current, "private", false, true);
    assert_eq!(next, values(&["plan", "export"]));
}

#[test]
fn an_item_is_open_while_the_value_holds_it() {
    let current = values(&["plan", "export"]);
    assert!(is_item_open(&current, "export"));
    assert!(!is_item_open(&current, "private"));
}

#[test]
fn an_item_has_no_index_before_the_page_has_it() {
    let items = values(&["a", "b"]);
    assert_eq!(item_index(false, &items, "b"), NO_INDEX);
}

#[test]
fn an_item_takes_its_place_once_mounted() {
    let items = values(&["a", "b", "c"]);
    assert_eq!(item_index(true, &items, "c"), 2);
    assert_eq!(item_index(true, &items, "missing"), NO_INDEX);
}

#[test]
fn the_panel_writes_the_accordion_variables() {
    assert_eq!(ACCORDION_PANEL_VARIABLES.height, "--accordion-panel-height");
    assert_eq!(ACCORDION_PANEL_VARIABLES.width, "--accordion-panel-width");
}
