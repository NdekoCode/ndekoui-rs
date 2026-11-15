//! Steps through a list whose items may be disabled, as the list helpers of
//! Base UI 1.9.0 (`floating-ui-react/utils/composite`) step through the
//! items of a composite, a menu or a select.
//!
//! A position is an `isize`: an item's index, or a place past either end,
//! `-1` before the first item and the list's length after the last. A step
//! lands there when no enabled item lies that way.

/// Whether `position` names no item of a list of `length` items.
pub fn is_outside(length: usize, position: isize) -> bool {
    let is_before = position < 0;
    let last = list_end(length) - 1;
    let is_after = position > last;
    is_before || is_after
}

/// The first enabled item after `start`, or before it with `backwards`, as
/// `findNonDisabledListIndex` finds it: past the end of the list when no
/// enabled item lies that way. `disabled` holds one flag per item.
pub fn step_to_enabled(disabled: &[bool], start: isize, backwards: bool) -> isize {
    let mut position = start;
    loop {
        position = moved(position, backwards);
        let is_item = !is_outside(disabled.len(), position);
        if !is_item {
            return position;
        }
        let item = position as usize;
        let is_disabled = disabled[item];
        if !is_disabled {
            return position;
        }
    }
}

/// The first enabled item, or the list's length when every item is
/// disabled, as `getMinListIndex` gives it.
pub fn first_enabled(disabled: &[bool]) -> isize {
    let before_first = -1;
    step_to_enabled(disabled, before_first, false)
}

/// The last enabled item, or `-1` when every item is disabled, as
/// `getMaxListIndex` gives it.
pub fn last_enabled(disabled: &[bool]) -> isize {
    let after_last = list_end(disabled.len());
    step_to_enabled(disabled, after_last, true)
}

/// The position after `length` items.
fn list_end(length: usize) -> isize {
    length as isize
}

fn moved(position: isize, backwards: bool) -> isize {
    if backwards {
        return position - 1;
    }
    position + 1
}
