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

/// How one arrow press steps through a list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListStep {
    /// Steps towards the first item.
    pub backwards: bool,
    /// Wraps from one end of the list to the other.
    pub loops: bool,
    /// Lets a looping step leave the list instead of wrapping, so nothing
    /// is highlighted, as a combobox's input keeps the focus.
    pub allows_escape: bool,
}

/// Where a step lands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepLanding {
    /// The item the step reaches, or none when it left the list.
    pub index: Option<usize>,
    /// Whether the step jumped from one end of the list to the other.
    pub wrapped: bool,
}

/// Where one arrow press moves the highlight from `current`, as
/// `getNextListIndex` moves it. `current` may be `-1` or the list's length
/// when nothing is highlighted.
pub fn next_position(disabled: &[bool], current: isize, step: ListStep) -> StepLanding {
    let min_index = first_enabled(disabled);
    let max_index = last_enabled(disabled);
    if !step.loops {
        let reached = step_to_enabled(disabled, current, step.backwards);
        let held = held_inside(reached, min_index, max_index, step.backwards);
        return landing(disabled.len(), held, false);
    }
    let is_at_end = is_at_far_end(current, min_index, max_index, step.backwards);
    if !is_at_end {
        let reached = step_to_enabled(disabled, current, step.backwards);
        return landing(disabled.len(), reached, false);
    }
    let outside = outside_position(disabled.len(), step.backwards);
    let is_inside = current != outside;
    let escapes = step.allows_escape && is_inside;
    if escapes {
        return landing(disabled.len(), -1, false);
    }
    let wrapped_to = wrap_target(min_index, max_index, step.backwards);
    landing(disabled.len(), wrapped_to, true)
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

/// A step that does not loop stays on the enabled item at the end it
/// reached.
fn held_inside(reached: isize, min_index: isize, max_index: isize, backwards: bool) -> isize {
    if backwards {
        return reached.max(min_index);
    }
    reached.min(max_index)
}

/// Whether `current` sits at the end the step heads for, or past it.
fn is_at_far_end(current: isize, min_index: isize, max_index: isize, backwards: bool) -> bool {
    if backwards {
        return current <= min_index;
    }
    current >= max_index
}

/// The place past the end the step heads for.
fn outside_position(length: usize, backwards: bool) -> isize {
    if backwards {
        return -1;
    }
    list_end(length)
}

/// The enabled item at the other end of the list.
fn wrap_target(min_index: isize, max_index: isize, backwards: bool) -> isize {
    if backwards {
        return max_index;
    }
    min_index
}

fn landing(length: usize, position: isize, wrapped: bool) -> StepLanding {
    let left_list = is_outside(length, position);
    if left_list {
        return StepLanding {
            index: None,
            wrapped,
        };
    }
    let index = position as usize;
    StepLanding {
        index: Some(index),
        wrapped,
    }
}
