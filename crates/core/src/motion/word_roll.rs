//! A word roll as data, as ndekoui's `WordRoll` plans it: a short label
//! drawn one word per slot, whose changed words roll out while the others
//! stay, and whose new words rise in once the old ones have gone.
//! `WordRollState` follows the words and the value a roll shows, as the
//! component's state does while it renders, and `plans` gives each slot the
//! delays of its moves. A flavour draws each slot as a keyed list that
//! waits, with one row at most.

/// What separates a key's kind from its text: `word:Billed`.
const KEY_SEPARATOR: &str = ":";
/// The kind of a key made from a word's text.
const WORD_KIND: &str = "word";
/// The kind of a key made from a node's own key.
const NODE_KIND: &str = "node";
/// A space that JavaScript's `\s` matches and Rust's `char::is_whitespace`
/// does not: the byte order mark.
const BYTE_ORDER_MARK: char = '\u{feff}';
/// A space that Rust's `char::is_whitespace` matches and JavaScript's `\s`
/// does not: the next line control.
const NEXT_LINE: char = '\u{85}';

/// The way the words roll: up, the new word rising from below, or down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WordRollDirection {
    #[default]
    Up,
    Down,
}

/// How the moves of a roll follow each other, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RollTiming {
    /// How long an old word takes to leave.
    pub exit_duration: f64,
    /// How far apart two old words start to leave.
    pub exit_stagger: f64,
    /// How far apart two new words start to rise.
    pub enter_stagger: f64,
}

/// When a slot's words move, as `planSlots` gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotPlan {
    /// The slot's place in the label, from 0. It shows the word at that
    /// place, if the label has one.
    pub index: usize,
    /// How long the slot's new word waits before it rises, in seconds,
    /// from the moment it is drawn: once the old word has gone, or at once
    /// in a slot that had none.
    pub enter_delay: f64,
    /// How long the slot's old word waits before it leaves, in seconds.
    pub exit_delay: f64,
}

/// What a word roll keeps from one render to the next.
#[derive(Clone, Debug, PartialEq)]
pub struct WordRollState {
    /// How many slots the first render drew. A slot added later lets its
    /// first word rise in.
    initial_slot_count: usize,
    /// The most slots the roll has drawn: a slot stays once its word has
    /// gone.
    slot_count: usize,
    current_keys: Vec<String>,
    /// The keys before the last change, which the plans compare with the
    /// current ones until the next change.
    previous_keys: Vec<String>,
    previous_value: Option<f64>,
    /// The way the value last moved.
    trend: WordRollDirection,
}

/// Whether a slot's word leaves, and whether a new one comes in.
struct SlotChange {
    index: usize,
    exits: bool,
    enters: bool,
}

impl WordRollState {
    /// The state on the first render, with the keys of its words and the
    /// value it shows, if any. The roll rolls up until the value moves.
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

    /// Follows the keys and the value of a render, as the component updates
    /// its state while it renders: new keys become the current ones, the
    /// last ones the previous ones, and a new value sets the way the words
    /// roll.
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

    /// The way the words roll: `forced` when the roll is given one, or the
    /// way the value last moved.
    pub fn direction(&self, forced: Option<WordRollDirection>) -> WordRollDirection {
        forced.unwrap_or(self.trend)
    }

    /// Whether the slot at `index` came after the first render, so its
    /// first word rises in.
    pub fn is_added_later(&self, index: usize) -> bool {
        index >= self.initial_slot_count
    }

    /// The plan of every slot for a render whose words have `keys`, once
    /// `follow` has seen them.
    pub fn plans(&self, keys: &[String], timing: &RollTiming) -> Vec<SlotPlan> {
        let key_count = keys.len();
        let slot_count = self.slot_count.max(key_count);
        plan_slots(&self.previous_keys, keys, slot_count, timing)
    }
}

/// The plan of `slot_count` slots once the words go from `previous_keys` to
/// `keys`. Only the words that changed move: the old ones leave staggered
/// among themselves, and the new ones rise staggered once they have all
/// gone. A slot whose word leaves draws its new word when the old one is
/// gone, so its enter delay counts from that moment.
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

/// The words of `text`: split on spaces, as JavaScript's `/\s+/` splits
/// them, with none for a blank text.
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

/// The key of a word given as text: `word:Billed`. A word keeps its slot's
/// row while its text stays.
pub fn word_key(text: &str) -> String {
    format!("{WORD_KIND}{KEY_SEPARATOR}{text}")
}

/// The key of a word given as a node with a key of its own: `node:price`.
/// The node keeps its slot's row while its key stays, whatever it shows.
pub fn node_key(key: &str) -> String {
    format!("{NODE_KIND}{KEY_SEPARATOR}{key}")
}

/// The way the words roll once the value goes from `previous` to `next`:
/// down when it falls, up when it rises or stays, and as before when either
/// is missing.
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

/// How long the leaving words take as a line, so the new words rise once
/// they have all gone.
fn exit_phase_of(exit_count: usize, timing: &RollTiming) -> f64 {
    if exit_count == 0 {
        return 0.0;
    }
    let later_exits = exit_count - 1;
    let staggered = later_exits as f64 * timing.exit_stagger;
    timing.exit_duration + staggered
}

/// Whether two values are the same, as JavaScript's `Object.is` compares
/// them: a missing value only matches a missing one.
fn is_same_value(first: Option<f64>, second: Option<f64>) -> bool {
    match (first, second) {
        (None, None) => true,
        (Some(first), Some(second)) => is_same_number(first, second),
        _ => false,
    }
}

/// `Object.is` for numbers: NaN matches NaN, and 0 does not match -0.
pub(super) fn is_same_number(first: f64, second: f64) -> bool {
    let is_first_nan = first.is_nan();
    let is_second_nan = second.is_nan();
    let are_both_nan = is_first_nan && is_second_nan;
    let have_same_bits = first.to_bits() == second.to_bits();
    are_both_nan || have_same_bits
}

/// A space as JavaScript's `\s` and `trim` see it.
fn is_js_space(character: char) -> bool {
    let is_rust_space = character.is_whitespace();
    let is_next_line = character == NEXT_LINE;
    let is_shared_space = is_rust_space && !is_next_line;
    let is_byte_order_mark = character == BYTE_ORDER_MARK;
    is_shared_space || is_byte_order_mark
}
