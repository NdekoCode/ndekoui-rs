use crate::composite::Modifiers;

pub const RESET_MS: u32 = 750;

pub const MENU_RESET_MS: u32 = 500;

const SPACE: &str = " ";
const SPACE_CHAR: char = ' ';
const NO_ITEM: isize = -1;
const SINGLE_UNIT: usize = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeaheadItem<'a> {
    pub label: Option<&'a str>,
    pub available: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeaheadKey<'a> {
    pub key: &'a str,
    pub modifiers: Modifiers,
    pub open: bool,
    pub selected: Option<usize>,
    pub active: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeaheadResponse {
    pub stops: bool,
    pub typing: Option<bool>,
    pub matched: Option<usize>,
    pub restarts_timer: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionChange {
    Kept,
    Cleared { typing_ended: bool },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typeahead {
    typed: String,
    previous: Option<isize>,
    matched: Option<usize>,
}

impl Typeahead {
    pub fn new(selected: Option<usize>, active: Option<usize>) -> Self {
        let start = session_start(selected, active);
        Self {
            typed: String::new(),
            previous: Some(start),
            matched: None,
        }
    }

    pub fn typed(&self) -> &str {
        &self.typed
    }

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

    pub fn end_session(&mut self) {
        self.typed.clear();
        self.previous = self.matched.map(position_of);
    }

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

fn is_single_character(key: &str) -> bool {
    let units = key.encode_utf16().count();
    units == SINGLE_UNIT
}

fn holds_shortcut_modifier(modifiers: Modifiers) -> bool {
    let control_or_meta = modifiers.control || modifiers.meta;
    control_or_meta || modifiers.alt
}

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

fn allows_first_letter_cycling(items: &[TypeaheadItem]) -> bool {
    let has_doubled_letter = items.iter().any(starts_with_doubled_letter);
    !has_doubled_letter
}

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

fn lowered_unit(unit: u16) -> Vec<u16> {
    let decoded = char::decode_utf16([unit]).next();
    let Some(Ok(character)) = decoded else {
        return vec![unit];
    };
    let lowered: String = character.to_lowercase().collect();
    lowered.encode_utf16().collect()
}
