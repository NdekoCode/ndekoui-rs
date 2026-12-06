//! The keys of a `Reorder.Item` as motion 14.9.1's `Reorder.Group` reads
//! them in its `onKeyDown`.

use ndekoui_core::motion::{DragAxis, ReorderKeyAction, ReorderKeyPress, reorder_key_action};

fn press(key: &str) -> ReorderKeyPress<'_> {
    ReorderKeyPress {
        key,
        has_modifier: false,
        is_repeat: false,
        is_grabbed: false,
        is_right_to_left: false,
    }
}

fn grabbed(key: &str) -> ReorderKeyPress<'_> {
    ReorderKeyPress {
        is_grabbed: true,
        ..press(key)
    }
}

#[test]
fn space_grabs_a_free_item_and_drops_a_grabbed_one() {
    let grab = reorder_key_action(press(" "), DragAxis::Y, 1, 3);
    let drop = reorder_key_action(grabbed(" "), DragAxis::Y, 1, 3);
    assert_eq!(grab, ReorderKeyAction::Grab);
    assert_eq!(drop, ReorderKeyAction::Drop);
}

#[test]
fn a_held_space_changes_nothing() {
    let held = ReorderKeyPress {
        is_repeat: true,
        ..press(" ")
    };
    let action = reorder_key_action(held, DragAxis::Y, 1, 3);
    assert_eq!(action, ReorderKeyAction::Hold);
}

#[test]
fn arrows_along_the_list_move_the_focus_of_a_free_item() {
    let up = reorder_key_action(press("ArrowUp"), DragAxis::Y, 1, 3);
    let down = reorder_key_action(press("ArrowDown"), DragAxis::Y, 1, 3);
    assert_eq!(up, ReorderKeyAction::Focus(0));
    assert_eq!(down, ReorderKeyAction::Focus(2));
}

#[test]
fn arrows_along_the_list_move_a_grabbed_item() {
    let up = reorder_key_action(grabbed("ArrowUp"), DragAxis::Y, 1, 3);
    let down = reorder_key_action(grabbed("ArrowDown"), DragAxis::Y, 1, 3);
    assert_eq!(up, ReorderKeyAction::Move(0));
    assert_eq!(down, ReorderKeyAction::Move(2));
}

#[test]
fn an_arrow_past_an_end_changes_nothing() {
    let first = reorder_key_action(grabbed("ArrowUp"), DragAxis::Y, 0, 3);
    let last = reorder_key_action(press("ArrowDown"), DragAxis::Y, 2, 3);
    assert_eq!(first, ReorderKeyAction::Hold);
    assert_eq!(last, ReorderKeyAction::Hold);
}

#[test]
fn arrows_across_the_list_are_left_to_the_page() {
    let left = reorder_key_action(press("ArrowLeft"), DragAxis::Y, 1, 3);
    let up = reorder_key_action(grabbed("ArrowUp"), DragAxis::X, 1, 3);
    assert_eq!(left, ReorderKeyAction::Pass);
    assert_eq!(up, ReorderKeyAction::Pass);
}

#[test]
fn side_arrows_turn_round_right_to_left() {
    let right_to_left = ReorderKeyPress {
        is_right_to_left: true,
        ..grabbed("ArrowRight")
    };
    let left_to_right = reorder_key_action(grabbed("ArrowRight"), DragAxis::X, 1, 3);
    let turned = reorder_key_action(right_to_left, DragAxis::X, 1, 3);
    assert_eq!(left_to_right, ReorderKeyAction::Move(2));
    assert_eq!(turned, ReorderKeyAction::Move(0));
}

#[test]
fn escape_restores_only_a_grabbed_item() {
    let restore = reorder_key_action(grabbed("Escape"), DragAxis::Y, 1, 3);
    let free = reorder_key_action(press("Escape"), DragAxis::Y, 1, 3);
    assert_eq!(restore, ReorderKeyAction::Restore);
    assert_eq!(free, ReorderKeyAction::Pass);
}

#[test]
fn a_modifier_leaves_the_press_to_the_page() {
    let with_alt = ReorderKeyPress {
        has_modifier: true,
        ..grabbed("ArrowDown")
    };
    let action = reorder_key_action(with_alt, DragAxis::Y, 1, 3);
    assert_eq!(action, ReorderKeyAction::Pass);
}

#[test]
fn other_keys_are_left_to_the_page() {
    let action = reorder_key_action(press("Enter"), DragAxis::Y, 1, 3);
    assert_eq!(action, ReorderKeyAction::Pass);
}
