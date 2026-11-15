//! The typed-text matching of menus and selects, as Base UI's
//! `useTypeahead` matches it.

use ndekoui_core::composite::Modifiers;
use ndekoui_core::typeahead::{
    SessionChange, Typeahead, TypeaheadItem, TypeaheadKey, TypeaheadResponse,
};

fn items<'a>(labels: &[&'a str]) -> Vec<TypeaheadItem<'a>> {
    labels
        .iter()
        .map(|label| TypeaheadItem {
            label: Some(label),
            available: true,
        })
        .collect()
}

fn typed(key: &str, active: Option<usize>) -> TypeaheadKey<'_> {
    TypeaheadKey {
        key,
        modifiers: Modifiers::default(),
        open: true,
        selected: None,
        active,
    }
}

/// A key typed into an open list, matching `index`.
fn matched(index: usize) -> TypeaheadResponse {
    TypeaheadResponse {
        stops: true,
        typing: Some(true),
        matched: Some(index),
        restarts_timer: true,
    }
}

#[test]
fn a_letter_highlights_the_next_item_that_starts_with_it() {
    let list = items(&["Apple", "Banana", "Cherry", "Blueberry"]);
    let mut typeahead = Typeahead::new(None, None);
    let first = typeahead.key_down(typed("b", None), &list);
    assert_eq!(first, matched(1));
    let mut from_banana = Typeahead::new(None, Some(1));
    let next = from_banana.key_down(typed("b", Some(1)), &list);
    assert_eq!(next, matched(3));
}

#[test]
fn the_matching_ignores_case() {
    let list = items(&["apple", "BANANA"]);
    let mut typeahead = Typeahead::new(None, None);
    let response = typeahead.key_down(typed("B", None), &list);
    assert_eq!(response.matched, Some(1));
}

#[test]
fn letters_typed_in_a_row_spell_one_string() {
    let list = items(&["Banana", "Blueberry", "Blackberry"]);
    let mut typeahead = Typeahead::new(None, None);
    typeahead.key_down(typed("b", None), &list);
    let response = typeahead.key_down(typed("l", Some(0)), &list);
    assert_eq!(response, matched(1));
    let third = typeahead.key_down(typed("a", Some(1)), &list);
    assert_eq!(third, matched(2));
    assert_eq!(typeahead.typed(), "bla");
}

#[test]
fn the_same_first_letter_again_cycles_through_its_items() {
    let list = items(&["Banana", "Cherry", "Blueberry", "Blackberry"]);
    let mut typeahead = Typeahead::new(None, None);
    let first = typeahead.key_down(typed("b", None), &list);
    assert_eq!(first.matched, Some(0));
    let second = typeahead.key_down(typed("b", Some(0)), &list);
    assert_eq!(second.matched, Some(2));
    let third = typeahead.key_down(typed("b", Some(2)), &list);
    assert_eq!(third.matched, Some(3));
    let fourth = typeahead.key_down(typed("b", Some(3)), &list);
    assert_eq!(fourth.matched, Some(0));
}

#[test]
fn a_doubled_first_letter_stops_the_cycling() {
    let list = items(&["Llama", "Lemur", "Lion"]);
    let mut typeahead = Typeahead::new(None, None);
    let first = typeahead.key_down(typed("l", None), &list);
    assert_eq!(first.matched, Some(0));
    let second = typeahead.key_down(typed("l", Some(0)), &list);
    assert_eq!(second.matched, Some(0));
    assert_eq!(typeahead.typed(), "ll");
}

#[test]
fn a_doubled_letter_on_an_unavailable_item_keeps_the_cycling() {
    let mut list = items(&["Lemur", "Llama", "Lion"]);
    list[1].available = false;
    let mut typeahead = Typeahead::new(None, None);
    typeahead.key_down(typed("l", None), &list);
    let second = typeahead.key_down(typed("l", Some(0)), &list);
    assert_eq!(second.matched, Some(2));
}

#[test]
fn unavailable_and_unlabelled_items_are_skipped() {
    let mut list = items(&["Banana", "Blueberry"]);
    list[0].available = false;
    list.insert(
        0,
        TypeaheadItem {
            label: None,
            available: true,
        },
    );
    let mut typeahead = Typeahead::new(None, None);
    let response = typeahead.key_down(typed("b", None), &list);
    assert_eq!(response.matched, Some(2));
}

#[test]
fn the_search_wraps_past_the_end() {
    let list = items(&["Banana", "Cherry", "Date"]);
    let mut typeahead = Typeahead::new(None, Some(2));
    let response = typeahead.key_down(typed("b", Some(2)), &list);
    assert_eq!(response.matched, Some(0));
}

#[test]
fn a_new_string_starts_after_the_selected_item() {
    let list = items(&["Banana", "Blueberry", "Blackberry"]);
    let mut typeahead = Typeahead::new(None, None);
    let press = TypeaheadKey {
        selected: Some(1),
        active: Some(0),
        ..typed("b", Some(0))
    };
    let response = typeahead.key_down(press, &list);
    assert_eq!(response.matched, Some(2));
}

#[test]
fn a_string_that_matches_nothing_ends_the_typing() {
    let list = items(&["Apple", "Banana"]);
    let mut typeahead = Typeahead::new(None, None);
    let response = typeahead.key_down(typed("z", None), &list);
    let expected = TypeaheadResponse {
        stops: true,
        typing: Some(false),
        matched: None,
        restarts_timer: true,
    };
    assert_eq!(response, expected);
    assert_eq!(typeahead.typed(), "");
}

#[test]
fn space_goes_on_a_string_under_way() {
    let list = items(&["New tab", "New window"]);
    let mut typeahead = Typeahead::new(None, None);
    let letters = ["n", "e", "w"];
    for letter in letters {
        typeahead.key_down(typed(letter, Some(0)), &list);
    }
    let space = typeahead.key_down(typed(" ", Some(0)), &list);
    let expected = TypeaheadResponse {
        stops: true,
        typing: Some(true),
        matched: Some(1),
        restarts_timer: true,
    };
    assert_eq!(space, expected);
    let w = typeahead.key_down(typed("w", Some(1)), &list);
    assert_eq!(w.matched, Some(1));
}

#[test]
fn space_alone_stops_nothing() {
    let list = items(&["Apple", "Banana"]);
    let mut typeahead = Typeahead::new(None, None);
    let response = typeahead.key_down(typed(" ", None), &list);
    let expected = TypeaheadResponse {
        restarts_timer: true,
        ..TypeaheadResponse::default()
    };
    assert_eq!(response, expected);
}

#[test]
fn a_closed_list_matches_without_stopping_the_key() {
    let list = items(&["Apple", "Banana"]);
    let mut typeahead = Typeahead::new(None, None);
    let press = TypeaheadKey {
        open: false,
        ..typed("b", None)
    };
    let response = typeahead.key_down(press, &list);
    let expected = TypeaheadResponse {
        matched: Some(1),
        restarts_timer: true,
        ..TypeaheadResponse::default()
    };
    assert_eq!(response, expected);
}

#[test]
fn shortcuts_and_named_keys_type_nothing() {
    let list = items(&["Apple", "Banana"]);
    let mut typeahead = Typeahead::new(None, None);
    let shortcut = TypeaheadKey {
        modifiers: Modifiers {
            control: true,
            ..Modifiers::default()
        },
        ..typed("b", None)
    };
    assert_eq!(
        typeahead.key_down(shortcut, &list),
        TypeaheadResponse::default()
    );
    let named = typeahead.key_down(typed("ArrowDown", None), &list);
    assert_eq!(named, TypeaheadResponse::default());
    let emoji = typeahead.key_down(typed("\u{1F600}", None), &list);
    assert_eq!(emoji, TypeaheadResponse::default());
    let shifted = TypeaheadKey {
        modifiers: Modifiers {
            shift: true,
            ..Modifiers::default()
        },
        ..typed("B", None)
    };
    assert_eq!(typeahead.key_down(shifted, &list).matched, Some(1));
}

#[test]
fn a_named_key_after_a_dead_string_ends_the_typing() {
    let list = items(&["Apple", "Banana"]);
    let mut word = Typeahead::new(None, None);
    word.key_down(typed("a", None), &list);
    word.key_down(typed("p", Some(0)), &list);
    let renamed = items(&["Melon", "Banana"]);
    let arrow = word.key_down(typed("ArrowDown", Some(0)), &renamed);
    let expected = TypeaheadResponse {
        typing: Some(false),
        ..TypeaheadResponse::default()
    };
    assert_eq!(arrow, expected);
}

#[test]
fn an_ended_string_lets_the_next_letter_start_a_new_one() {
    let list = items(&["Banana", "Blueberry", "Lemon"]);
    let mut typeahead = Typeahead::new(None, None);
    typeahead.key_down(typed("b", None), &list);
    typeahead.end_session();
    assert_eq!(typeahead.typed(), "");
    let response = typeahead.key_down(typed("l", Some(0)), &list);
    assert_eq!(response.matched, Some(2));
    assert_eq!(typeahead.typed(), "l");
}

#[test]
fn the_string_ends_as_the_list_opens_or_closes_without_a_selection() {
    let list = items(&["Banana", "Blueberry"]);
    let mut typeahead = Typeahead::new(None, None);
    typeahead.key_down(typed("b", None), &list);
    let kept = typeahead.follow(false, Some(0));
    assert_eq!(kept, SessionChange::Kept);
    assert_eq!(typeahead.typed(), "b");
    let cleared = typeahead.follow(true, Some(0));
    let expected = SessionChange::Cleared { typing_ended: true };
    assert_eq!(cleared, expected);
    let again = typeahead.follow(false, None);
    let quiet = SessionChange::Cleared {
        typing_ended: false,
    };
    assert_eq!(again, quiet);
}
