const KEY_SEPARATOR: &str = ":";
const WORD_KIND: &str = "word";
const NODE_KIND: &str = "node";
const BYTE_ORDER_MARK: char = '\u{feff}';
const NEXT_LINE: char = '\u{85}';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WordRollDirection {
    #[default]
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RollTiming {
    pub exit_duration: f64,
    pub exit_stagger: f64,
    pub enter_stagger: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotPlan {
    pub index: usize,
    pub enter_delay: f64,
    pub exit_delay: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WordRollState {
    initial_slot_count: usize,
    slot_count: usize,
    current_keys: Vec<String>,
    previous_keys: Vec<String>,
    previous_value: Option<f64>,
    trend: WordRollDirection,
}

struct SlotChange {
    index: usize,
    exits: bool,
    enters: bool,
}

impl WordRollState {
    pub fn first(keys: Vec<String>, value: Option<f64>) -> Self {
        let slot_count = keys.len();
        let previous_keys = keys.clone();
        Self {
            initial_slot_count: slot_count,
            slot_count,
            current_keys: keys,
            previous_keys,
            previous_value: value,
            trend: WordRollDirection::Up,
        }
    }

    pub fn follow(&mut self, keys: &[String], value: Option<f64>) {
        let has_new_words = keys != self.current_keys.as_slice();
        if has_new_words {
            let next_keys = keys.to_vec();
            let last_keys = std::mem::replace(&mut self.current_keys, next_keys);
            self.previous_keys = last_keys;
        }
        let key_count = keys.len();
        let needs_more_slots = key_count > self.slot_count;
        if needs_more_slots {
            self.slot_count = key_count;
        }
        let is_same = is_same_value(value, self.previous_value);
        if is_same {
            return;
        }
        let next_trend = trend_of(self.previous_value, value, self.trend);
        self.previous_value = value;
        self.trend = next_trend;
    }

    pub fn direction(&self, forced: Option<WordRollDirection>) -> WordRollDirection {
        forced.unwrap_or(self.trend)
    }

    pub fn is_added_later(&self, index: usize) -> bool {
        index >= self.initial_slot_count
    }

    pub fn plans(&self, keys: &[String], timing: &RollTiming) -> Vec<SlotPlan> {
        let key_count = keys.len();
        let slot_count = self.slot_count.max(key_count);
        plan_slots(&self.previous_keys, keys, slot_count, timing)
    }
}

pub fn plan_slots(
    previous_keys: &[String],
    keys: &[String],
    slot_count: usize,
    timing: &RollTiming,
) -> Vec<SlotPlan> {
    let mut changes = Vec::new();
    for index in 0..slot_count {
        let change = change_at(index, previous_keys, keys);
        changes.push(change);
    }
    let exits = changes.iter().filter(|change| change.exits);
    let exit_count = exits.count();
    let exit_phase = exit_phase_of(exit_count, timing);
    let mut plans = Vec::new();
    let mut exit_rank = 0.0;
    let mut enter_rank = 0.0;
    for change in changes {
        let mut exit_delay = 0.0;
        let mut exit_end = 0.0;
        let mut enter_delay = 0.0;
        if change.exits {
            exit_delay = exit_rank * timing.exit_stagger;
            exit_end = exit_delay + timing.exit_duration;
            exit_rank += 1.0;
        }
        if change.enters {
            let enter_offset = enter_rank * timing.enter_stagger;
            let enter_start = exit_phase + enter_offset;
            enter_delay = enter_start - exit_end;
            enter_rank += 1.0;
        }
        let plan = SlotPlan {
            index: change.index,
            enter_delay,
            exit_delay,
        };
        plans.push(plan);
    }
    plans
}

pub fn words_of_text(text: &str) -> Vec<&str> {
    let trimmed = text.trim_matches(is_js_space);
    let pieces = trimmed.split(is_js_space);
    let mut words = Vec::new();
    for piece in pieces {
        let is_empty = piece.is_empty();
        if is_empty {
            continue;
        }
        words.push(piece);
    }
    words
}

pub fn word_key(text: &str) -> String {
    format!("{WORD_KIND}{KEY_SEPARATOR}{text}")
}

pub fn node_key(key: &str) -> String {
    format!("{NODE_KIND}{KEY_SEPARATOR}{key}")
}

fn trend_of(
    previous: Option<f64>,
    next: Option<f64>,
    current: WordRollDirection,
) -> WordRollDirection {
    let Some(previous) = previous else {
        return current;
    };
    let Some(next) = next else {
        return current;
    };
    let falls = next < previous;
    if falls {
        return WordRollDirection::Down;
    }
    WordRollDirection::Up
}

fn change_at(index: usize, previous_keys: &[String], keys: &[String]) -> SlotChange {
    let previous_key = previous_keys.get(index);
    let key = keys.get(index);
    let is_changed = previous_key != key;
    let had_word = previous_key.is_some();
    let has_word = key.is_some();
    let exits = is_changed && had_word;
    let enters = is_changed && has_word;
    SlotChange {
        index,
        exits,
        enters,
    }
}

fn exit_phase_of(exit_count: usize, timing: &RollTiming) -> f64 {
    if exit_count == 0 {
        return 0.0;
    }
    let later_exits = exit_count - 1;
    let staggered = later_exits as f64 * timing.exit_stagger;
    timing.exit_duration + staggered
}

fn is_same_value(first: Option<f64>, second: Option<f64>) -> bool {
    match (first, second) {
        (None, None) => true,
        (Some(first), Some(second)) => is_same_number(first, second),
        _ => false,
    }
}

pub(super) fn is_same_number(first: f64, second: f64) -> bool {
    let is_first_nan = first.is_nan();
    let is_second_nan = second.is_nan();
    let are_both_nan = is_first_nan && is_second_nan;
    let have_same_bits = first.to_bits() == second.to_bits();
    are_both_nan || have_same_bits
}

fn is_js_space(character: char) -> bool {
    let is_rust_space = character.is_whitespace();
    let is_next_line = character == NEXT_LINE;
    let is_shared_space = is_rust_space && !is_next_line;
    let is_byte_order_mark = character == BYTE_ORDER_MARK;
    is_shared_space || is_byte_order_mark
}
