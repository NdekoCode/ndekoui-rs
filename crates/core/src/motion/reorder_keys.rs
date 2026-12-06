//! The keys of motion 14.9.1's `Reorder.Item`: each item is a stop of the
//! list's roving focus, Space grabs and drops it, the arrows along the
//! list's axis move a grabbed item one place or carry the focus to the
//! next item, and Escape puts a grabbed item back where it was grabbed.

use super::drag::DragAxis;

const SPACE: &str = " ";
const ESCAPE: &str = "Escape";

/// The arrows in motion's order: the backward ones first, then the
/// forward ones, each pair with the vertical arrow before the other.
const ARROWS: [&str; 4] = ["ArrowUp", "ArrowLeft", "ArrowDown", "ArrowRight"];

/// A key pressed on a `Reorder.Item` itself, not on one of its children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReorderKeyPress<'a> {
    /// The key, as `KeyboardEvent.key` names it.
    pub key: &'a str,
    /// Alt, Control or Meta is held: the page keeps the press.
    pub has_modifier: bool,
    /// The key is held down and repeats.
    pub is_repeat: bool,
    /// The item is grabbed with the keyboard.
    pub is_grabbed: bool,
    /// The list reads right to left, which turns the side arrows round.
    pub is_right_to_left: bool,
}

/// What a key does to a `Reorder.Item`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReorderKeyAction {
    /// Not a key of the list: the page keeps its default.
    Pass,
    /// A key of the list that changes nothing, such as an arrow at an end.
    Hold,
    /// Grabs the item.
    Grab,
    /// Drops the grabbed item where it stands.
    Drop,
    /// Puts the grabbed item back where it was grabbed, then drops it.
    Restore,
    /// Moves the grabbed item to this place.
    Move(usize),
    /// Carries the focus to the item at this place.
    Focus(usize),
}

/// What `press` does to the item at `index` of a list of `length` items
/// laid along `axis`.
pub fn reorder_key_action(
    press: ReorderKeyPress<'_>,
    axis: DragAxis,
    index: usize,
    length: usize,
) -> ReorderKeyAction {
    if press.has_modifier {
        return ReorderKeyAction::Pass;
    }
    let is_space = press.key == SPACE;
    if is_space {
        return space_action(press);
    }
    let is_escape = press.key == ESCAPE;
    let restores = is_escape && press.is_grabbed;
    if restores {
        return ReorderKeyAction::Restore;
    }
    let Some(arrow) = ARROWS.iter().position(|arrow| *arrow == press.key) else {
        return ReorderKeyAction::Pass;
    };
    let arrow_axis = arrow_axis_of(arrow);
    let is_across = arrow_axis != axis;
    if is_across {
        return ReorderKeyAction::Pass;
    }
    let Some(target) = target_of(press, arrow, index, length) else {
        return ReorderKeyAction::Hold;
    };
    if press.is_grabbed {
        return ReorderKeyAction::Move(target);
    }
    ReorderKeyAction::Focus(target)
}

/// Space grabs a free item and drops a grabbed one, once per press.
fn space_action(press: ReorderKeyPress<'_>) -> ReorderKeyAction {
    if press.is_repeat {
        return ReorderKeyAction::Hold;
    }
    if press.is_grabbed {
        return ReorderKeyAction::Drop;
    }
    ReorderKeyAction::Grab
}

/// The axis an arrow points along, from its place in `ARROWS`.
fn arrow_axis_of(arrow: usize) -> DragAxis {
    let is_side = arrow % 2 == 1;
    if is_side {
        return DragAxis::X;
    }
    DragAxis::Y
}

/// The place one step from `index` the arrow points to, inside the list.
fn target_of(
    press: ReorderKeyPress<'_>,
    arrow: usize,
    index: usize,
    length: usize,
) -> Option<usize> {
    let points_forward = arrow > 1;
    let is_side = arrow % 2 == 1;
    let turns_round = is_side && press.is_right_to_left;
    let moves_forward = points_forward != turns_round;
    let target = next_index_of(index, moves_forward)?;
    let is_inside = target < length;
    is_inside.then_some(target)
}

/// The place after `index`, or before it.
fn next_index_of(index: usize, moves_forward: bool) -> Option<usize> {
    if moves_forward {
        return index.checked_add(1);
    }
    index.checked_sub(1)
}
