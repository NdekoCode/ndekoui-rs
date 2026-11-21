//! The accordion of Base UI 1.9.0, without a DOM: which items stay open
//! when one opens or closes, and the variables its panels write their size
//! into.
//!
//! Each item of an accordion is a collapsible whose panel is open while the
//! root's value holds the item's value; the flavours' accordion parts build
//! on their collapsible parts and ask these rules for the root's next value.

use crate::collapsible::SizeVariables;

/// The variables an accordion's panel writes its measured size into, as
/// `AccordionPanelCssVars` names them.
pub const ACCORDION_PANEL_VARIABLES: SizeVariables = SizeVariables {
    height: "--accordion-panel-height",
    width: "--accordion-panel-width",
};

/// The `data-index` of an item before the page has it, as Base UI's server
/// render writes it.
pub const NO_INDEX: i32 = -1;

/// The root's value once the item `item` asks to open (`next_open`) or to
/// close, as `AccordionRoot`'s `handleValueChange` computes it.
///
/// A single accordion holds at most one value, and toggles it whatever
/// `next_open` says: the item already open closes, any other item opens in
/// its place. A `multiple` accordion adds the item when it opens and drops
/// it when it closes, keeping the order the items opened in.
pub fn next_value(current: &[String], item: &str, next_open: bool, multiple: bool) -> Vec<String> {
    if !multiple {
        return single_next_value(current, item);
    }
    if next_open {
        let mut next = current.to_vec();
        next.push(item.to_owned());
        return next;
    }
    let mut next = current.to_vec();
    next.retain(|value| value != item);
    next
}

/// A single accordion's next value: empty when `item` was the open one,
/// else `item` alone.
fn single_next_value(current: &[String], item: &str) -> Vec<String> {
    let first = current.first();
    let is_open_item = first.is_some_and(|value| value == item);
    if is_open_item {
        return Vec::new();
    }
    vec![item.to_owned()]
}

/// Whether the item with `item` as its value is open in `value`.
pub fn is_item_open(value: &[String], item: &str) -> bool {
    value.iter().any(|open| open == item)
}

/// An item's `data-index`: its place among the items the page has, once
/// the page has them, and [`NO_INDEX`] before, as on the server.
pub fn item_index(has_mounted: bool, items: &[String], id: &str) -> i32 {
    if !has_mounted {
        return NO_INDEX;
    }
    let position = items.iter().position(|entry| entry == id);
    let Some(position) = position else {
        return NO_INDEX;
    };
    let index = i32::try_from(position);
    index.unwrap_or(NO_INDEX)
}
