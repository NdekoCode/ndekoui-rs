//! React Aria's `ListBox` without the page: the options in their order
//! ([`ListOption`]), the keys that move the focus between the enabled ones,
//! the typed search that finds one, and the selection ([`ListSelection`])
//! as a list box with the `toggle` selection behaviour changes it.
//!
//! The flavours keep the options, the focused key and the selection, and ask
//! these functions what they become.
//!
//! Ported from `react-stately` 3.51.0 (`SelectionManager`, `Selection`) and
//! `react-aria` 3.53.1 (`ListKeyboardDelegate`, `useSelectableCollection`,
//! `useSelectableItem`, `useTypeSelect`), Apache License 2.0, Copyright 2020
//! Adobe. THIRD_PARTY_NOTICES.md holds the notice.

/// How many options a list box keeps selected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    /// One option at most.
    #[default]
    Single,
    /// Any number of options.
    Multiple,
}

impl SelectionMode {
    /// The options' `data-selection-mode`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Multiple => "multiple",
        }
    }
}

/// One option of the list, in the list's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListOption {
    /// The option's key (`id`).
    pub key: String,
    /// The text the typed search reads (`textValue`).
    pub text: String,
    /// The option can be neither focused nor selected.
    pub is_disabled: bool,
}

/// A key that moves the focus in the list, read from a `keydown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKey {
    /// Arrow Down: the next enabled option.
    Next,
    /// Arrow Up: the previous enabled option.
    Previous,
    /// Home or Page Up: the first enabled option.
    First,
    /// End or Page Down: the last enabled option.
    Last,
}

/// The move `key` asks for, if any.
pub fn list_key(key: &str) -> Option<ListKey> {
    match key {
        "ArrowDown" => Some(ListKey::Next),
        "ArrowUp" => Some(ListKey::Previous),
        "Home" | "PageUp" => Some(ListKey::First),
        "End" | "PageDown" => Some(ListKey::Last),
        _ => None,
    }
}

/// Whether a move selects the options on its way: Shift with the arrows,
/// Shift and Control (or Command) with Home and End, in a multiple list.
pub fn move_extends(key: ListKey, shift: bool, control: bool, mode: SelectionMode) -> bool {
    let is_multiple = mode == SelectionMode::Multiple;
    let is_jump = matches!(key, ListKey::First | ListKey::Last);
    let jump_extends = shift && control;
    if is_jump {
        return is_multiple && jump_extends;
    }
    is_multiple && shift
}

/// The position of `key` in `options`.
fn position_of(options: &[ListOption], key: &str) -> Option<usize> {
    options.iter().position(|option| option.key == key)
}

/// The key of the first enabled option.
pub fn first_key(options: &[ListOption]) -> Option<String> {
    let found = options.iter().find(|option| !option.is_disabled);
    found.map(|option| option.key.clone())
}

/// The key of the last enabled option.
pub fn last_key(options: &[ListOption]) -> Option<String> {
    let found = options.iter().rev().find(|option| !option.is_disabled);
    found.map(|option| option.key.clone())
}

/// The key of the first enabled option after `key`.
fn key_after(options: &[ListOption], key: &str) -> Option<String> {
    let position = position_of(options, key)?;
    let mut rest = options.iter().skip(position + 1);
    let found = rest.find(|option| !option.is_disabled);
    found.map(|option| option.key.clone())
}

/// The key of the last enabled option before `key`.
fn key_before(options: &[ListOption], key: &str) -> Option<String> {
    let position = position_of(options, key)?;
    let mut before = options[..position].iter().rev();
    let found = before.find(|option| !option.is_disabled);
    found.map(|option| option.key.clone())
}

/// The option the focus moves to from `focused` with `key`; the first or
/// the last enabled one when nothing is focused, and `focused` itself at
/// either end.
pub fn moved_key(options: &[ListOption], focused: Option<&str>, key: ListKey) -> Option<String> {
    let Some(focused) = focused else {
        let goes_back = matches!(key, ListKey::Previous | ListKey::Last);
        if goes_back {
            return last_key(options);
        }
        return first_key(options);
    };
    let moved = match key {
        ListKey::Next => key_after(options, focused),
        ListKey::Previous => key_before(options, focused),
        ListKey::First => first_key(options),
        ListKey::Last => last_key(options),
    };
    moved.or_else(|| Some(focused.to_string()))
}

/// The first enabled option from `from` on, `from` included, whose text
/// starts with `search`, ignoring case (`getKeyForSearch`).
pub fn key_for_search(options: &[ListOption], from: Option<&str>, search: &str) -> Option<String> {
    let from_position = from.and_then(|key| position_of(options, key));
    let start = from_position.unwrap_or(0);
    let wanted = search.to_lowercase();
    let mut rest = options.iter().skip(start);
    let found = rest.find(|option| {
        let text = option.text.to_lowercase();
        let matches = text.starts_with(&wanted);
        matches && !option.is_disabled
    });
    found.map(|option| option.key.clone())
}

/// Whether `key` extends a typed search: one printable character, not a
/// space, with no Control, Alt or Command.
pub fn is_search_key(key: &str, has_modifier: bool) -> bool {
    let mut characters = key.chars();
    let first = characters.next();
    let is_single = characters.next().is_none();
    let Some(first) = first else {
        return false;
    };
    let is_printable = !first.is_control();
    let is_space = first == ' ';
    is_single && is_printable && !is_space && !has_modifier
}

/// The keys between `from` and `to`, both included, in the list's order.
fn keys_between(options: &[ListOption], from: &str, to: &str) -> Vec<String> {
    let (Some(first), Some(second)) = (position_of(options, from), position_of(options, to)) else {
        return Vec::new();
    };
    let low = first.min(second);
    let high = first.max(second);
    let span = &options[low..=high];
    span.iter().map(|option| option.key.clone()).collect()
}

/// The selected keys, with the anchor a Shift press extends from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListSelection {
    mode: SelectionMode,
    keys: Vec<String>,
    anchor: Option<String>,
    current: Option<String>,
}

impl ListSelection {
    /// A selection of `mode` holding `keys` (`defaultSelectedKeys`).
    pub fn new(mode: SelectionMode, keys: Vec<String>) -> Self {
        Self {
            mode,
            keys,
            anchor: None,
            current: None,
        }
    }

    /// The list's selection mode.
    pub fn mode(&self) -> SelectionMode {
        self.mode
    }

    /// Whether `key` is selected.
    pub fn is_selected(&self, key: &str) -> bool {
        self.keys.iter().any(|selected| selected == key)
    }

    /// Whether nothing is selected.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// The first selected key in the list's order.
    pub fn first_selected(&self, options: &[ListOption]) -> Option<String> {
        let found = options.iter().find(|option| self.is_selected(&option.key));
        found.map(|option| option.key.clone())
    }

    /// The last selected key in the list's order.
    pub fn last_selected(&self, options: &[ListOption]) -> Option<String> {
        let found = options
            .iter()
            .rev()
            .find(|option| self.is_selected(&option.key));
        found.map(|option| option.key.clone())
    }

    /// Selects only `key` (`replaceSelection`).
    fn replace(&mut self, key: &str) {
        self.keys = vec![key.to_string()];
        self.anchor = Some(key.to_string());
        self.current = Some(key.to_string());
    }

    /// Selects `key` or lets it go (`toggleSelection`).
    fn toggle(&mut self, key: &str) {
        let was_selected = self.is_selected(key);
        let is_single = self.mode == SelectionMode::Single;
        if is_single {
            if was_selected {
                self.clear();
                return;
            }
            self.replace(key);
            return;
        }
        if was_selected {
            self.keys.retain(|selected| selected != key);
        }
        if !was_selected {
            self.keys.push(key.to_string());
        }
        self.anchor = Some(key.to_string());
        self.current = Some(key.to_string());
    }

    /// Selects the options from the anchor to `key`, in place of the ones
    /// the last extension selected (`extendSelection`).
    pub fn extend(&mut self, options: &[ListOption], key: &str) {
        let is_single = self.mode == SelectionMode::Single;
        if is_single {
            self.replace(key);
            return;
        }
        let anchor = self.anchor.clone().unwrap_or_else(|| key.to_string());
        let current = self.current.clone().unwrap_or_else(|| key.to_string());
        let dropped = keys_between(options, &anchor, &current);
        self.keys.retain(|selected| !dropped.contains(selected));
        let added = keys_between(options, key, &anchor);
        for added_key in added {
            let is_disabled = options
                .iter()
                .any(|option| option.key == added_key && option.is_disabled);
            let is_held = self.is_selected(&added_key);
            let skips = is_disabled || is_held;
            if !skips {
                self.keys.push(added_key);
            }
        }
        self.anchor = Some(anchor);
        self.current = Some(key.to_string());
    }

    /// Runs a press on `key` (`onSelect` of `useSelectableItem`): with
    /// Shift it extends the selection, else it toggles the option, and a
    /// single list chooses it or clears it.
    pub fn select(&mut self, options: &[ListOption], key: &str, extends: bool) {
        if extends {
            self.extend(options, key);
            return;
        }
        self.toggle(key);
    }

    /// Selects every enabled option, in a multiple list (`selectAll`).
    pub fn select_all(&mut self, options: &[ListOption]) {
        let is_multiple = self.mode == SelectionMode::Multiple;
        if !is_multiple {
            return;
        }
        let enabled = options.iter().filter(|option| !option.is_disabled);
        self.keys = enabled.map(|option| option.key.clone()).collect();
    }

    /// Lets every option go (`clearSelection`).
    pub fn clear(&mut self) {
        self.keys.clear();
        self.anchor = None;
        self.current = None;
    }
}

