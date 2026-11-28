//! The drag state chat-file-upload keeps while files cross the page.

use ndekoui_core::file_drop::{DragState, DragStep, added_files};

fn state_after(steps: &[DragStep]) -> DragState {
    let mut state = DragState::default();
    for step in steps {
        state = state.after(*step);
    }
    state
}

#[test]
fn stays_over_the_page_until_every_enter_is_left() {
    let entered = state_after(&[DragStep::Enter, DragStep::Enter, DragStep::Leave]);
    let left = entered.after(DragStep::Leave);

    assert!(entered.is_dragging());
    assert!(!left.is_dragging());
}

#[test]
fn ignores_a_leave_that_no_enter_opened() {
    let state = state_after(&[DragStep::Leave, DragStep::Leave, DragStep::Enter]);
    let left = state.after(DragStep::Leave);

    assert!(state.is_dragging());
    assert!(!left.is_dragging());
}

#[test]
fn ends_the_drag_on_a_drop() {
    let state = state_after(&[DragStep::Enter, DragStep::Enter, DragStep::Drop]);
    let entered_again = state.after(DragStep::Enter);
    let left_again = entered_again.after(DragStep::Leave);

    assert!(!state.is_dragging());
    assert!(!left_again.is_dragging());
}

#[test]
fn keeps_the_drag_but_restarts_the_count_when_stopped() {
    let entered = state_after(&[DragStep::Enter, DragStep::Enter]);
    let stopped = entered.stopped();
    let left = stopped.after(DragStep::Leave);

    assert!(stopped.is_dragging());
    assert!(!left.is_dragging());
}

#[test]
fn keeps_the_first_file_when_the_upload_takes_one() {
    let files = vec!["notes.txt", "photo.png"];

    assert_eq!(added_files(files.clone(), true), files);
    assert_eq!(added_files(files, false), vec!["notes.txt"]);
    assert_eq!(added_files(Vec::<&str>::new(), false), Vec::<&str>::new());
}
