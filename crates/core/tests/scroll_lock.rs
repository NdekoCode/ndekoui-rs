//! The page's scroll lock, as Base UI's `ScrollLocker` counts its holders:
//! one lock for every modal popup open at once, taken and released a task
//! later, and the values it writes on the page.

use ndekoui_core::scroll_lock::{ScrollLockCount, locked_gutter, locked_length};

#[test]
fn the_first_holder_locks_the_page_after_a_task() {
    let mut count = ScrollLockCount::new();
    assert!(count.acquire());
    assert!(count.should_lock());
    count.locked();
    assert!(!count.should_lock());
}

#[test]
fn a_second_holder_schedules_nothing() {
    let mut count = ScrollLockCount::new();
    count.acquire();
    count.locked();
    assert!(!count.acquire());
    assert!(!count.release());
    assert!(!count.should_unlock());
}

#[test]
fn the_last_holder_frees_the_page_after_a_task() {
    let mut count = ScrollLockCount::new();
    count.acquire();
    count.locked();
    assert!(count.release());
    assert!(count.should_unlock());
    count.unlocked();
    assert!(!count.should_unlock());
}

#[test]
fn a_holder_that_lets_go_before_the_task_leaves_the_page_free() {
    let mut count = ScrollLockCount::new();
    assert!(count.acquire());
    assert!(!count.release());
    assert!(!count.should_lock());
    assert!(!count.should_unlock());
}

#[test]
fn a_popup_that_opens_as_another_closes_keeps_the_page_locked() {
    let mut count = ScrollLockCount::new();
    count.acquire();
    count.locked();
    assert!(count.release());
    assert!(!count.acquire());
    assert!(!count.should_unlock());
    assert!(!count.should_lock());
}

#[test]
fn releasing_more_than_acquired_stays_at_zero() {
    let mut count = ScrollLockCount::new();
    assert!(!count.release());
    assert!(count.acquire());
}

#[test]
fn the_gutter_keeps_both_edges_when_the_page_does() {
    assert_eq!(locked_gutter("auto"), "stable");
    assert_eq!(locked_gutter("stable"), "stable");
    assert_eq!(locked_gutter("stable both-edges"), "stable both-edges");
}

#[test]
fn the_body_length_leaves_out_margins_and_scrollbar() {
    assert_eq!(locked_length("100dvh", 0.0, 0.0), "100dvh");
    assert_eq!(locked_length("100vw", 0.0, 15.0), "calc(100vw - 15px)");
    assert_eq!(locked_length("100dvh", 16.0, 0.0), "calc(100dvh - 16px)");
    assert_eq!(locked_length("100vw", 8.5, 15.0), "calc(100vw - 23.5px)");
}
