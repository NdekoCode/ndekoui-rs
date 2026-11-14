//! The state machine of a keyed list whose rows enter and leave, as
//! motion's `AnimatePresence initial={false}` plays a list of keyed
//! elements, in its `sync`, `popLayout` and `wait` modes.

use ndekoui_core::motion::{Point, PopBox, PresenceListState, PresenceMode};

type Items = Vec<(&'static str, u32)>;

fn items_of(keys: &[&'static str]) -> Items {
    let mut items = Vec::new();
    for (index, key) in keys.iter().enumerate() {
        let item = u32::try_from(index).unwrap();
        items.push((*key, item));
    }
    items
}

fn keys_of(state: &PresenceListState<&'static str, u32>) -> Vec<&'static str> {
    let mut keys = Vec::new();
    for entry in state.entries() {
        keys.push(entry.key);
    }
    keys
}

fn ids_of(state: &PresenceListState<&'static str, u32>) -> Vec<u64> {
    let mut ids = Vec::new();
    for entry in state.entries() {
        ids.push(entry.id);
    }
    ids
}

fn leaving_keys_of(state: &PresenceListState<&'static str, u32>) -> Vec<&'static str> {
    let mut keys = Vec::new();
    for entry in state.entries() {
        let is_leaving = !entry.is_present;
        if is_leaving {
            keys.push(entry.key);
        }
    }
    keys
}

fn pop_box() -> PopBox {
    PopBox {
        width: 12.0,
        height: 20.0,
        top: 0.0,
        left: 24.0,
        right: 40.0,
        bottom: 0.0,
        is_rtl: false,
        point: Point { x: 0.0, y: 0.0 },
    }
}

#[test]
fn the_first_rows_rest() {
    let state = PresenceListState::first(items_of(&["a", "b", "c"]), PresenceMode::Sync);

    assert_eq!(keys_of(&state), vec!["a", "b", "c"]);
    assert_eq!(ids_of(&state), vec![0, 1, 2]);
    for entry in state.entries() {
        assert!(entry.is_present);
        assert!(entry.starts_at_rest);
        assert!(!entry.has_left);
    }
}

#[test]
fn the_first_rows_can_enter() {
    let state = PresenceListState::first_entering(items_of(&["a"]), PresenceMode::Sync);

    let entry = &state.entries()[0];

    assert!(!entry.starts_at_rest);
}

#[test]
fn a_gone_key_leaves_in_its_place_then_goes() {
    let mut state = PresenceListState::first(items_of(&["a", "b", "c"]), PresenceMode::Sync);

    state.sync(items_of(&["a", "c"]));
    assert_eq!(keys_of(&state), vec!["a", "b", "c"]);
    assert_eq!(leaving_keys_of(&state), vec!["b"]);
    assert!(!state.is_present(&"b"));

    state.left(&"b");
    assert_eq!(keys_of(&state), vec!["a", "c"]);
}

#[test]
fn a_new_key_takes_the_next_number_and_enters() {
    let mut state = PresenceListState::first(items_of(&["a", "b"]), PresenceMode::Sync);

    state.sync(items_of(&["a", "b", "c"]));

    assert_eq!(ids_of(&state), vec![0, 1, 2]);
    let entry = &state.entries()[2];
    assert!(entry.is_present);
    assert!(!entry.starts_at_rest);
}

#[test]
fn a_row_draws_the_latest_item_of_its_key() {
    let mut state = PresenceListState::first(vec![("a", 1)], PresenceMode::Sync);

    state.sync(vec![("a", 7)]);

    assert_eq!(state.entries()[0].item, 7);
}

#[test]
fn a_key_that_comes_back_keeps_its_row() {
    let mut state = PresenceListState::first(items_of(&["a", "b", "c"]), PresenceMode::Sync);
    state.sync(items_of(&["a", "c"]));

    state.sync(items_of(&["a", "b", "c"]));

    assert_eq!(keys_of(&state), vec!["a", "b", "c"]);
    assert_eq!(ids_of(&state), vec![0, 1, 2]);
    assert!(state.is_present(&"b"));
    assert!(state.entries()[1].starts_at_rest);
}

#[test]
fn leaving_rows_go_together_once_the_last_has_left() {
    let mut state = PresenceListState::first(items_of(&["a", "b", "c"]), PresenceMode::Sync);
    state.sync(items_of(&["c"]));
    assert_eq!(leaving_keys_of(&state), vec!["a", "b"]);

    state.left(&"a");
    assert_eq!(keys_of(&state), vec!["a", "b", "c"]);
    assert!(state.entries()[0].has_left);

    state.left(&"b");
    assert_eq!(keys_of(&state), vec!["c"]);
}

#[test]
fn a_leaving_row_follows_the_row_it_followed() {
    let mut state = PresenceListState::first(items_of(&["a", "b", "c"]), PresenceMode::Sync);

    state.sync(items_of(&["c", "a"]));

    assert_eq!(keys_of(&state), vec!["c", "a", "b"]);
    assert_eq!(leaving_keys_of(&state), vec!["b"]);
}

#[test]
fn a_present_row_cannot_leave() {
    let mut state = PresenceListState::first(items_of(&["a", "b"]), PresenceMode::Sync);

    state.left(&"a");

    assert_eq!(keys_of(&state), vec!["a", "b"]);
    assert!(!state.entries()[0].has_left);
}

#[test]
fn a_popping_list_names_the_rows_about_to_leave() {
    let state = PresenceListState::first(items_of(&["a", "b", "c"]), PresenceMode::PopLayout);

    let leaving = state.leaving_after(&items_of(&["a", "c"]));

    assert_eq!(leaving, vec!["b"]);
}

#[test]
fn only_a_leaving_row_is_pinned() {
    let mut state = PresenceListState::first(items_of(&["a", "b", "c"]), PresenceMode::PopLayout);
    let pin = pop_box();

    state.pin(&"b", pin);
    assert_eq!(state.pin_of(&"b"), None);

    state.sync(items_of(&["a", "c"]));
    state.pin(&"b", pin);
    state.pin(&"a", pin);

    assert_eq!(state.pin_of(&"b"), Some(pin));
    assert_eq!(state.pin_of(&"a"), None);
}

#[test]
fn a_returning_row_leaves_its_pin() {
    let mut state = PresenceListState::first(items_of(&["a", "b"]), PresenceMode::PopLayout);
    state.sync(items_of(&["a"]));
    state.pin(&"b", pop_box());

    state.sync(items_of(&["a", "b"]));

    assert_eq!(state.pin_of(&"b"), None);
}

#[test]
fn a_waiting_list_draws_its_leaving_row_alone() {
    let mut state = PresenceListState::first(items_of(&["a"]), PresenceMode::Wait);

    state.sync(items_of(&["b"]));
    assert_eq!(keys_of(&state), vec!["a"]);
    assert_eq!(leaving_keys_of(&state), vec!["a"]);

    state.left(&"a");
    assert_eq!(keys_of(&state), vec!["b"]);
    assert_eq!(ids_of(&state), vec![1]);
    assert!(!state.entries()[0].starts_at_rest);
}

#[test]
fn a_waiting_list_draws_the_latest_items_once_its_row_has_left() {
    let mut state = PresenceListState::first(items_of(&["a"]), PresenceMode::Wait);
    state.sync(items_of(&["b"]));

    state.sync(items_of(&["c"]));
    assert_eq!(keys_of(&state), vec!["a"]);

    state.left(&"a");
    assert_eq!(keys_of(&state), vec!["c"]);
}

#[test]
fn a_key_that_comes_back_during_a_wait_returns_at_once() {
    let mut state = PresenceListState::first(items_of(&["a"]), PresenceMode::Wait);
    state.sync(items_of(&["b"]));

    state.sync(items_of(&["a"]));

    assert_eq!(keys_of(&state), vec!["a"]);
    assert_eq!(ids_of(&state), vec![0]);
    assert!(state.is_present(&"a"));
}
