//! The typed-text matching of Base UI 1.9.0's menus and selects, without a
//! DOM: which item the characters typed in a row reach, as `useTypeahead`
//! matches them.
//!
//! Each flavour's list part hands the items' labels to a `Typeahead` on
//! every key press, highlights the item it matches, and runs the reset
//! timer the response asks for: once it fires, or the focus leaves the
//! list and its trigger, the flavour calls `end_session`.

use crate::composite::Modifiers;

/// How long a pause ends a typed string, in milliseconds: the default of
/// `useTypeahead`, which a select keeps.
pub const RESET_MS: u32 = 750;

/// How long a pause ends a typed string in a menu, in milliseconds: Base
/// UI's `TYPEAHEAD_RESET_MS`.
pub const MENU_RESET_MS: u32 = 500;

const SPACE: &str = " ";
const SPACE_CHAR: char = ' ';
const NO_ITEM: isize = -1;
const SINGLE_UNIT: usize = 1;

/// An item as the matching reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeaheadItem<'a> {
    /// The item's text, when it has one.
    pub label: Option<&'a str>,
    /// Whether typing can reach the item: shown, not natively disabled,
    /// and not among the caller's disabled items.
    pub available: bool,
}

/// A key press as the matching reads it, with the list around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeaheadKey<'a> {
    /// The event's `key`.
    pub key: &'a str,
    /// The modifier keys held. Control, Alt and Meta turn a character into
    /// a shortcut, which the matching leaves alone.
    pub modifiers: Modifiers,
    /// Whether the list is open.
    pub open: bool,
    /// The selected item, as a select has one.
    pub selected: Option<usize>,
    /// The highlighted item.
    pub active: Option<usize>,
}

/// What a key press asks of the flavour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeaheadResponse {
    /// Whether to stop the key: prevent its default action and its
    /// propagation, so a Space typed inside a string presses no item.
    pub stops: bool,
    /// Whether the user is typing now, when the press changed it, as
    /// `onTyping` reports it. A menu item and a select item ignore Space
    /// while it holds.
    pub typing: Option<bool>,
    /// The item the typed string reaches, to highlight, or to select on a
    /// closed select.
    pub matched: Option<usize>,
    /// Whether to start the reset timer again, for `RESET_MS` or the
    /// caller's delay.
    pub restarts_timer: bool,
}

/// What a change of the list's open state or selection did to the typed
/// string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionChange {
    /// The string goes on: the list is closed on a selected item.
    Kept,
    /// The string is gone: clear the reset timer.
    Cleared {
        /// Whether the user was typing, which stops now.
        typing_ended: bool,
    },
}

/// The characters typed in a row, and where their matching goes on from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typeahead {
    typed: String,
    /// The item the next match starts after, Base UI's `prevIndexRef`:
    /// `-1` for the top of the list, none when no match was made yet.
    previous: Option<isize>,
    /// The item the string reached last, Base UI's `matchIndexRef`.
    matched: Option<usize>,
}

impl Typeahead {
    /// Starts the matching for a list whose `selected` or `active` item
    /// the first match starts after.
    pub fn new(selected: Option<usize>, active: Option<usize>) -> Self {
        let start = session_start(selected, active);
        Self {
            typed: String::new(),
            previous: Some(start),
            matched: None,
        }
    }

    /// The characters typed in the current string.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// Takes a key press on the list or its trigger: a character goes on
    /// the string, which highlights the next item whose label starts with
    /// it, after the current one. Typing the same first letter again moves
    /// on to the next item that starts with it, unless a label starts with
    /// a doubled letter. Space goes on a string under way.
    pub fn key_down(&mut self, press: TypeaheadKey, items: &[TypeaheadItem]) -> TypeaheadResponse {
        let mut response = TypeaheadResponse::default();
        let is_space = press.key == SPACE;
        let has_typed = !self.typed.is_empty();
        let continues_with_space = has_typed && is_space;
        if continues_with_space {
            response.stops = true;
            response.typing = Some(true);
        }
        let starts_with_space = self.typed.starts_with(SPACE_CHAR);
        let has_typed_word = has_typed && !starts_with_space;
        if has_typed_word {
            let reached = matching_index(items, &self.typed, 0);
            let reaches_nothing = reached.is_none();
            let ends_typing = reaches_nothing && !is_space;
            if ends_typing {
                response.typing = Some(false);
            }
        }
        let is_character = is_single_character(press.key);
        let is_shortcut = holds_shortcut_modifier(press.modifiers);
        let types_character = is_character && !is_shortcut;
        if !types_character {
            return response;
        }
        let types_into_open_list = press.open && !is_space;
        if types_into_open_list {
            response.stops = true;
            response.typing = Some(true);
        }
        let is_new_session = self.typed.is_empty();
        if is_new_session {
            let start = session_start(press.selected, press.active);
            self.previous = Some(start);
        }
        let allows_cycling = allows_first_letter_cycling(items);
        let repeats_first_letter = self.typed == press.key;
        let cycles = allows_cycling && repeats_first_letter;
        if cycles {
            self.typed.clear();
            self.previous = self.matched.map(position_of);
        }
        self.typed.push_str(press.key);
        response.restarts_timer = true;
        // A new string starts after the item set above; a string under way
        // goes on after the item it reached, or after the first item once
        // nothing matched.
        let start_after = self.previous.unwrap_or(0);
        let start_index = start_after + 1;
        let reached = matching_index(items, &self.typed, start_index);
        if let Some(index) = reached {
            response.matched = Some(index);
            self.matched = Some(index);
            return response;
        }
        if !is_space {
            self.typed.clear();
            response.typing = Some(false);
        }
        response
    }

    /// Ends the string, as the reset timer fires or the focus leaves the
    /// list and its trigger: the next character starts a new one, and the
    /// user is not typing any more.
    pub fn end_session(&mut self) {
        self.typed.clear();
        self.previous = self.matched.map(position_of);
    }

    /// Follows the list as it opens, closes or selects another item: the
    /// string ends, unless the list is closed on a selected item.
    pub fn follow(&mut self, open: bool, selected: Option<usize>) -> SessionChange {
        let has_selection = selected.is_some();
        let keeps = !open && has_selection;
        if keeps {
            return SessionChange::Kept;
        }
        self.matched = None;
        let was_typing = !self.typed.is_empty();
        self.typed.clear();
        SessionChange::Cleared {
            typing_ended: was_typing,
        }
    }
}

/// The item a new string starts after: the selected one, else the
/// highlighted one, else the top of the list.
fn session_start(selected: Option<usize>, active: Option<usize>) -> isize {
    let current = selected.or(active);
    let Some(index) = current else {
        return NO_ITEM;
    };
    position_of(index)
}

fn position_of(index: usize) -> isize {
    index as isize
}

/// Whether `key` is one character, as `key.length === 1` reads it in
/// UTF-16 units: an emoji, which takes two, types nothing.
fn is_single_character(key: &str) -> bool {
    let units = key.encode_utf16().count();
    units == SINGLE_UNIT
}

/// Whether Control, Alt or Meta is held, which makes a shortcut of the key.
fn holds_shortcut_modifier(modifiers: Modifiers) -> bool {
    let control_or_meta = modifiers.control || modifiers.meta;
    control_or_meta || modifiers.alt
}

/// The first available item from `start` on, wrapping past the end, whose
/// label starts with `typed`, ignoring case, as `getMatchingIndex` finds it.
fn matching_index(items: &[TypeaheadItem], typed: &str, start: isize) -> Option<usize> {
    let count = items.len();
    let is_empty = count == 0;
    if is_empty {
        return None;
    }
    let length = count as isize;
    let wrapped_start = start.rem_euclid(length);
    let first = wrapped_start as usize;
    let wanted = typed.to_lowercase();
    for offset in 0..count {
        let reach = first + offset;
        let index = reach % count;
        let item = items[index];
        let starts_with_typed = label_starts_with(item.label, &wanted);
        let is_match = starts_with_typed && item.available;
        if is_match {
            return Some(index);
        }
    }
    None
}

fn label_starts_with(label: Option<&str>, wanted: &str) -> bool {
    let Some(label) = label else {
        return false;
    };
    let lowered = label.to_lowercase();
    lowered.starts_with(wanted)
}

/// Whether typing a first letter again may move on to the next item that
/// starts with it: not when an available label starts with a doubled
/// letter, as "llama" or "Aaron".
fn allows_first_letter_cycling(items: &[TypeaheadItem]) -> bool {
    let has_doubled_letter = items.iter().any(starts_with_doubled_letter);
    !has_doubled_letter
}

/// Whether the item counts for the cycling rule and its label's first two
/// UTF-16 units are the same letter, ignoring case.
fn starts_with_doubled_letter(item: &TypeaheadItem) -> bool {
    let Some(label) = item.label else {
        return false;
    };
    let is_blank = label.is_empty();
    let is_ignored = is_blank || !item.available;
    if is_ignored {
        return false;
    }
    let mut units = label.encode_utf16();
    let first = units.next();
    let second = units.next();
    let Some(first) = first else {
        return false;
    };
    let Some(second) = second else {
        return false;
    };
    let first_lowered = lowered_unit(first);
    let second_lowered = lowered_unit(second);
    first_lowered == second_lowered
}

/// One UTF-16 unit in lower case, as `toLowerCase` gives it: a lone
/// surrogate, half of an emoji, stays as it is.
fn lowered_unit(unit: u16) -> Vec<u16> {
    let decoded = char::decode_utf16([unit]).next();
    let Some(Ok(character)) = decoded else {
        return vec![unit];
    };
    let lowered: String = character.to_lowercase().collect();
    lowered.encode_utf16().collect()
}
