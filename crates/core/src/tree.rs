use std::collections::HashMap;

use crate::composite::Modifiers;
use crate::tree_features::{AssistiveDndState, DndState};

const HOTKEYS: [TreeHotkey; 6] = [
    TreeHotkey::FocusNextItem,
    TreeHotkey::FocusPreviousItem,
    TreeHotkey::ExpandOrDown,
    TreeHotkey::CollapseOrUp,
    TreeHotkey::FocusFirstItem,
    TreeHotkey::FocusLastItem,
];

const UNIDENTIFIED: &str = "Unidentified";

const KEY_PREFIX: &str = "key";

const MODIFIER_CODES: [&str; 12] = [
    "MetaLeft",
    "MetaRight",
    "Meta",
    "ControlLeft",
    "ControlRight",
    "Control",
    "AltLeft",
    "AltRight",
    "Alt",
    "ShiftLeft",
    "ShiftRight",
    "Shift",
];

pub trait TreeSource {
    fn children_of(&self, item_id: &str) -> Vec<String>;

    fn is_item_folder(&self, item_id: &str) -> bool;

    fn name_of(&self, _item_id: &str) -> String {
        String::new()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemMeta {
    pub item_id: String,
    pub parent_id: String,
    pub level: usize,
    pub index: usize,
    pub set_size: usize,
    pub pos_in_set: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeRows {
    rows: Vec<ItemMeta>,
    index_of: HashMap<String, usize>,
}

impl TreeRows {
    pub fn build(source: &dyn TreeSource, root_item_id: &str, expanded_items: &[String]) -> Self {
        let mut rows = Vec::new();
        let children = source.children_of(root_item_id);
        let set_size = children.len();
        let path = vec![root_item_id.to_string()];
        let walk = Walk {
            source,
            expanded_items,
        };
        for (pos_in_set, child_id) in children.iter().enumerate() {
            let place = Place {
                level: 0,
                set_size,
                pos_in_set,
            };
            walk.add(&mut rows, child_id, &path, place);
        }
        let index_of = rows
            .iter()
            .map(|meta| (meta.item_id.clone(), meta.index))
            .collect();
        Self { rows, index_of }
    }

    pub fn rows(&self) -> &[ItemMeta] {
        &self.rows
    }

    pub fn meta_of(&self, item_id: &str) -> Option<&ItemMeta> {
        let index = self.index_of.get(item_id)?;
        self.rows.get(*index)
    }

    pub fn first(&self) -> Option<&ItemMeta> {
        self.rows.first()
    }

    pub fn last(&self) -> Option<&ItemMeta> {
        self.rows.last()
    }

    pub fn at(&self, index: usize) -> Option<&ItemMeta> {
        self.rows.get(index)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

struct Walk<'a> {
    source: &'a dyn TreeSource,
    expanded_items: &'a [String],
}

#[derive(Clone, Copy)]
struct Place {
    level: usize,
    set_size: usize,
    pos_in_set: usize,
}

impl Walk<'_> {
    fn add(&self, rows: &mut Vec<ItemMeta>, item_id: &str, path: &[String], place: Place) {
        let is_circular = path.iter().any(|ancestor| ancestor == item_id);
        if is_circular {
            return;
        }
        let parent = path.last();
        let parent_id = parent.cloned().unwrap_or_default();
        let index = rows.len();
        rows.push(ItemMeta {
            item_id: item_id.to_string(),
            parent_id,
            level: place.level,
            index,
            set_size: place.set_size,
            pos_in_set: place.pos_in_set,
        });
        let is_expanded = self.expanded_items.iter().any(|id| id == item_id);
        if !is_expanded {
            return;
        }
        let children = self.source.children_of(item_id);
        let set_size = children.len();
        let mut child_path = path.to_vec();
        child_path.push(item_id.to_string());
        let level = place.level + 1;
        for (pos_in_set, child_id) in children.iter().enumerate() {
            let child_place = Place {
                level,
                set_size,
                pos_in_set,
            };
            self.add(rows, child_id, &child_path, child_place);
        }
    }
}

pub fn is_folder(source: &dyn TreeSource, root_item_id: &str, item_id: &str) -> bool {
    let is_root = item_id == root_item_id;
    if is_root {
        return true;
    }
    source.is_item_folder(item_id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeHotkey {
    FocusNextItem,
    FocusPreviousItem,
    ExpandOrDown,
    CollapseOrUp,
    FocusFirstItem,
    FocusLastItem,
}

impl TreeHotkey {
    pub fn hotkey(self) -> &'static str {
        match self {
            Self::FocusNextItem => "ArrowDown",
            Self::FocusPreviousItem => "ArrowUp",
            Self::ExpandOrDown => "ArrowRight",
            Self::CollapseOrUp => "ArrowLeft",
            Self::FocusFirstItem => "Home",
            Self::FocusLastItem => "End",
        }
    }

    pub fn can_repeat(self) -> bool {
        match self {
            Self::FocusNextItem => true,
            Self::FocusPreviousItem => true,
            Self::ExpandOrDown => true,
            Self::CollapseOrUp => true,
            Self::FocusFirstItem => false,
            Self::FocusLastItem => false,
        }
    }

    pub fn prevents_default(self) -> bool {
        match self {
            Self::FocusNextItem => true,
            Self::FocusPreviousItem => true,
            Self::ExpandOrDown => false,
            Self::CollapseOrUp => false,
            Self::FocusFirstItem => false,
            Self::FocusLastItem => false,
        }
    }

    fn matches(self, pressed: &[String]) -> bool {
        let is_alone = pressed.len() == 1;
        if !is_alone {
            return false;
        }
        let name = self.hotkey().to_lowercase();
        let letter_code = format!("{KEY_PREFIX}{name}");
        let held = pressed[0].to_lowercase();
        let is_key = held == name;
        let is_letter_code = held == letter_code;
        is_key || is_letter_code
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyInput<'a> {
    pub code: &'a str,
    pub key: &'a str,
    pub is_input_focused: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PressedKeys {
    keys: Vec<String>,
}

impl PressedKeys {
    pub fn key_down(&mut self, input: KeyInput) -> Option<TreeHotkey> {
        let resolved = resolve_key_code(input.code, input.key);
        let is_held = self.keys.iter().any(|held| held == resolved);
        let is_new_key = !is_held;
        let has_code = !resolved.is_empty();
        let adds_key = has_code && is_new_key;
        if adds_key {
            self.keys.push(resolved.to_string());
        }
        let found = HOTKEYS
            .into_iter()
            .find(|hotkey| hotkey.matches(&self.keys));
        let releases_now = input.is_input_focused && has_code;
        if releases_now {
            self.keys.retain(|held| held != resolved);
        }
        let hotkey = found?;
        if input.is_input_focused {
            return None;
        }
        let is_blocked_repeat = !hotkey.can_repeat() && !is_new_key;
        if is_blocked_repeat {
            return None;
        }
        Some(hotkey)
    }

    pub fn press(&mut self, input: KeyInput) -> KeyPress {
        let resolved = resolve_key_code(input.code, input.key);
        let is_held = self.keys.iter().any(|held| held == resolved);
        let is_new_key = !is_held;
        let has_code = !resolved.is_empty();
        let adds_key = has_code && is_new_key;
        if adds_key {
            self.keys.push(resolved.to_string());
        }
        let held = self.keys.clone();
        let releases_now = input.is_input_focused && has_code;
        if releases_now {
            self.keys.retain(|kept| kept != resolved);
        }
        KeyPress { held, is_new_key }
    }

    pub fn key_up(&mut self, code: &str, key: &str) {
        let resolved = resolve_key_code(code, key);
        if resolved.is_empty() {
            return;
        }
        let is_modifier = is_modifier_code(resolved);
        if is_modifier {
            self.keys.retain(|held| is_modifier_code(held));
        }
        self.keys.retain(|held| held != resolved);
    }

    pub fn clear(&mut self) {
        self.keys.clear();
    }

    pub fn keys(&self) -> &[String] {
        &self.keys
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPress {
    pub held: Vec<String>,
    pub is_new_key: bool,
}

fn resolve_key_code<'a>(code: &'a str, key: &'a str) -> &'a str {
    let is_missing = code.is_empty();
    let is_unidentified = code == UNIDENTIFIED;
    let uses_key = is_missing || is_unidentified;
    if uses_key {
        return key;
    }
    code
}

fn is_modifier_code(code: &str) -> bool {
    MODIFIER_CODES.contains(&code)
}

fn keeps_folder(modifiers: Modifiers) -> bool {
    let control_or_shift = modifiers.control || modifiers.shift;
    control_or_shift || modifiers.meta
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeOutcome {
    pub moves_focus: bool,
}

enum FocusedRow<'a> {
    Drawn(&'a ItemMeta),
    Hidden(&'a str),
    Missing,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeState {
    pub expanded_items: Vec<String>,
    pub focused_item: Option<String>,
    pub selected_items: Vec<String>,
    pub checked_items: Vec<String>,
    pub search: Option<String>,
    pub renaming_item: Option<String>,
    pub renaming_value: String,
    pub dnd: Option<DndState>,
    pub assistive_dnd_state: AssistiveDndState,
}

impl TreeState {
    pub fn with_expanded(expanded_items: &[&str]) -> Self {
        let expanded_items = expanded_items.iter().map(|id| id.to_string()).collect();
        Self {
            expanded_items,
            ..Self::default()
        }
    }

    pub fn is_expanded(&self, item_id: &str) -> bool {
        self.expanded_items.iter().any(|id| id == item_id)
    }

    pub fn is_focused(&self, meta: &ItemMeta) -> bool {
        let Some(focused) = &self.focused_item else {
            return meta.index == 0;
        };
        focused == &meta.item_id
    }

    pub fn set_focused(&mut self, item_id: &str) {
        self.focused_item = Some(item_id.to_string());
    }

    pub fn expand(&mut self, item_id: &str, is_folder: bool) {
        if !is_folder {
            return;
        }
        self.expanded_items.push(item_id.to_string());
    }

    pub fn collapse(&mut self, item_id: &str, is_folder: bool) {
        if !is_folder {
            return;
        }
        self.expanded_items.retain(|id| id != item_id);
    }

    pub fn click(&mut self, item_id: &str, is_folder: bool, modifiers: Modifiers) {
        self.set_focused(item_id);
        let keeps_folder = keeps_folder(modifiers);
        if keeps_folder {
            return;
        }
        if !is_folder {
            return;
        }
        let is_open = self.is_expanded(item_id);
        if is_open {
            self.collapse(item_id, is_folder);
            return;
        }
        self.expand(item_id, is_folder);
    }

    pub fn run_hotkey(
        &mut self,
        hotkey: TreeHotkey,
        rows: &TreeRows,
        is_folder: &dyn Fn(&str) -> bool,
    ) -> TreeOutcome {
        match hotkey {
            TreeHotkey::FocusNextItem => self.focus_next(rows),
            TreeHotkey::FocusPreviousItem => self.focus_previous(rows),
            TreeHotkey::ExpandOrDown => self.expand_or_down(rows, is_folder),
            TreeHotkey::CollapseOrUp => self.collapse_or_up(rows, is_folder),
            TreeHotkey::FocusFirstItem => self.focus_row(rows.first()),
            TreeHotkey::FocusLastItem => self.focus_row(rows.last()),
        }
    }

    pub fn focus_first(&mut self, rows: &TreeRows) {
        let Some(first) = rows.first() else {
            return;
        };
        self.set_focused(&first.item_id);
    }

    fn focused_row<'a>(&'a self, rows: &'a TreeRows) -> FocusedRow<'a> {
        let Some(focused) = &self.focused_item else {
            let Some(first) = rows.first() else {
                return FocusedRow::Missing;
            };
            return FocusedRow::Drawn(first);
        };
        let Some(meta) = rows.meta_of(focused) else {
            return FocusedRow::Hidden(focused);
        };
        FocusedRow::Drawn(meta)
    }

    fn focus_next(&mut self, rows: &TreeRows) -> TreeOutcome {
        let next_index = match self.focused_row(rows) {
            FocusedRow::Missing => return TreeOutcome::default(),
            FocusedRow::Hidden(_) => 0,
            FocusedRow::Drawn(meta) => next_index_of(meta.index, rows.len()),
        };
        self.focus_row(rows.at(next_index))
    }

    fn focus_previous(&mut self, rows: &TreeRows) -> TreeOutcome {
        let previous_index = match self.focused_row(rows) {
            FocusedRow::Missing => return TreeOutcome::default(),
            FocusedRow::Hidden(_) => 0,
            FocusedRow::Drawn(meta) => meta.index.saturating_sub(1),
        };
        self.focus_row(rows.at(previous_index))
    }

    fn focus_row(&mut self, row: Option<&ItemMeta>) -> TreeOutcome {
        if let Some(meta) = row {
            let item_id = meta.item_id.clone();
            self.set_focused(&item_id);
        }
        TreeOutcome { moves_focus: true }
    }

    fn expand_or_down(&mut self, rows: &TreeRows, is_folder: &dyn Fn(&str) -> bool) -> TreeOutcome {
        let item_id = match self.focused_row(rows) {
            FocusedRow::Missing => return TreeOutcome::default(),
            FocusedRow::Hidden(item_id) => item_id.to_string(),
            FocusedRow::Drawn(meta) => meta.item_id.clone(),
        };
        let is_open = self.is_expanded(&item_id);
        let is_item_folder = is_folder(&item_id);
        let moves_down = is_open || !is_item_folder;
        if moves_down {
            return self.focus_next(rows);
        }
        self.expand(&item_id, is_item_folder);
        TreeOutcome::default()
    }

    fn collapse_or_up(&mut self, rows: &TreeRows, is_folder: &dyn Fn(&str) -> bool) -> TreeOutcome {
        let (item_id, parent) = match self.focused_row(rows) {
            FocusedRow::Missing => return TreeOutcome::default(),
            FocusedRow::Hidden(item_id) => (item_id.to_string(), Parent::None),
            FocusedRow::Drawn(meta) => (meta.item_id.clone(), parent_of(meta)),
        };
        let is_open = self.is_expanded(&item_id);
        let is_item_folder = is_folder(&item_id);
        let is_closed_or_leaf = !is_open || !is_item_folder;
        let is_first_level = parent == Parent::Root;
        let moves_up = is_closed_or_leaf && !is_first_level;
        if !moves_up {
            self.collapse(&item_id, is_item_folder);
            return TreeOutcome::default();
        }
        if let Parent::Item(parent_id) = parent {
            self.set_focused(&parent_id);
        }
        TreeOutcome { moves_focus: true }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Parent {
    Root,
    Item(String),
    None,
}

fn parent_of(meta: &ItemMeta) -> Parent {
    let is_first_level = meta.level == 0;
    if is_first_level {
        return Parent::Root;
    }
    Parent::Item(meta.parent_id.clone())
}

fn next_index_of(index: usize, count: usize) -> usize {
    let next = index + 1;
    let last = count.saturating_sub(1);
    next.min(last)
}
