//! The state machine of a word roll: the way its words roll, and the plan
//! of each slot when the words change. The expected values are the ones
//! ndekoui's `word-roll.tsx` gives.

use ndekoui_core::motion::{
    RollTiming, SlotPlan, WordRollDirection, WordRollState, node_key, plan_slots, word_key,
    words_of_text,
};

/// Durations that binary numbers hold exactly, so the plans compare as
/// they are.
const TIMING: RollTiming = RollTiming {
    exit_duration: 0.25,
    exit_stagger: 0.125,
    enter_stagger: 0.0625,
};

fn keys_of(words: &[&str]) -> Vec<String> {
    let mut keys = Vec::new();
    for word in words {
        let key = word_key(word);
        keys.push(key);
    }
    keys
}

fn plan(index: usize, enter_delay: f64, exit_delay: f64) -> SlotPlan {
    SlotPlan {
        index,
        enter_delay,
        exit_delay,
    }
}

#[test]
fn a_roll_rolls_up_until_its_value_falls() {
    let keys = keys_of(&["Billed", "yearly"]);
    let mut state = WordRollState::first(keys.clone(), Some(5.0));
    assert_eq!(state.direction(None), WordRollDirection::Up);

    state.follow(&keys, Some(3.0));
    assert_eq!(state.direction(None), WordRollDirection::Down);

    state.follow(&keys, Some(4.0));
    assert_eq!(state.direction(None), WordRollDirection::Up);
}

#[test]
fn a_missing_value_keeps_the_way_the_words_roll() {
    let keys = keys_of(&["Saved"]);
    let mut state = WordRollState::first(keys.clone(), Some(5.0));
    state.follow(&keys, Some(3.0));

    state.follow(&keys, None);
    assert_eq!(state.direction(None), WordRollDirection::Down);

    state.follow(&keys, Some(1.0));
    assert_eq!(state.direction(None), WordRollDirection::Down);

    state.follow(&keys, Some(2.0));
    assert_eq!(state.direction(None), WordRollDirection::Up);
}

#[test]
fn a_given_direction_wins_over_the_value() {
    let keys = keys_of(&["Saved"]);
    let mut state = WordRollState::first(keys.clone(), Some(5.0));
    state.follow(&keys, Some(3.0));

    let direction = state.direction(Some(WordRollDirection::Up));

    assert_eq!(direction, WordRollDirection::Up);
}

#[test]
fn only_the_changed_words_move_one_after_the_other() {
    let first_keys = keys_of(&["Billed", "every", "month"]);
    let next_keys = keys_of(&["Billed", "once", "yearly"]);
    let mut state = WordRollState::first(first_keys, None);

    state.follow(&next_keys, None);
    let plans = state.plans(&next_keys, &TIMING);

    let expected = vec![
        plan(0, 0.0, 0.0),
        plan(1, 0.125, 0.0),
        plan(2, 0.0625, 0.125),
    ];
    assert_eq!(plans, expected);
}

#[test]
fn the_plans_compare_with_the_words_before_the_last_change() {
    let first_keys = keys_of(&["Billed", "every", "month"]);
    let next_keys = keys_of(&["Billed", "once", "yearly"]);
    let mut state = WordRollState::first(first_keys, None);
    state.follow(&next_keys, None);

    state.follow(&next_keys, None);
    let plans = state.plans(&next_keys, &TIMING);

    let expected = vec![
        plan(0, 0.0, 0.0),
        plan(1, 0.125, 0.0),
        plan(2, 0.0625, 0.125),
    ];
    assert_eq!(plans, expected);
}

#[test]
fn a_slot_added_later_lets_its_first_word_rise() {
    let first_keys = keys_of(&["Saved"]);
    let next_keys = keys_of(&["Saved", "twice"]);
    let mut state = WordRollState::first(first_keys, None);

    state.follow(&next_keys, None);
    let plans = state.plans(&next_keys, &TIMING);

    assert!(!state.is_added_later(0));
    assert!(state.is_added_later(1));
    assert_eq!(plans, vec![plan(0, 0.0, 0.0), plan(1, 0.0, 0.0)]);
}

#[test]
fn a_slot_stays_once_its_word_has_gone() {
    let first_keys = keys_of(&["Saved", "twice"]);
    let next_keys = keys_of(&["Saved"]);
    let mut state = WordRollState::first(first_keys, None);

    state.follow(&next_keys, None);
    let plans = state.plans(&next_keys, &TIMING);

    assert_eq!(plans.len(), 2);
}

#[test]
fn new_words_rise_once_every_old_word_has_gone() {
    let previous_keys = keys_of(&["one", "two", "three"]);
    let keys = keys_of(&["four", "five", "six"]);

    let plans = plan_slots(&previous_keys, &keys, 3, &TIMING);

    let expected = vec![
        plan(0, 0.25, 0.0),
        plan(1, 0.1875, 0.125),
        plan(2, 0.125, 0.25),
    ];
    assert_eq!(plans, expected);
}

#[test]
fn words_split_on_the_spaces_javascript_sees() {
    assert_eq!(
        words_of_text("  Billed \t yearly\n"),
        vec!["Billed", "yearly"]
    );
    assert_eq!(words_of_text("   "), Vec::<&str>::new());
    assert_eq!(words_of_text("one\u{feff}two"), vec!["one", "two"]);
    assert_eq!(words_of_text("one\u{a0}two"), vec!["one", "two"]);
    assert_eq!(words_of_text("one\u{85}two"), vec!["one\u{85}two"]);
}

#[test]
fn a_key_names_where_a_word_comes_from() {
    assert_eq!(word_key("Billed"), "word:Billed");
    assert_eq!(node_key("price"), "node:price");
}
