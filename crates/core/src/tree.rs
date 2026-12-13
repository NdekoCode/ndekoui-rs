//! The tree of headless-tree 1.8.0, without a DOM, as ndekoui's `Tree`
//! uses it with the synchronous data loader and the core hotkeys: the rows a
//! tree draws, the folders that are open, the item that holds the focus,
//! what a click does, and the keyboard map. The `tree` part of each flavour
//! applies these answers to its elements.

use std::collections::HashMap;

use crate::composite::Modifiers;
use crate::tree_features::{AssistiveDndState, DndState};

/// The hotkeys of the tree, in the order headless-tree lists them.
const HOTKEYS: [TreeHotkey; 6] = [
    TreeHotkey::FocusNextItem,
    TreeHotkey::FocusPreviousItem,
    TreeHotkey::ExpandOrDown,
    TreeHotkey::CollapseOrUp,
    TreeHotkey::FocusFirstItem,
    TreeHotkey::FocusLastItem,
];

/// What a phone keyboard or a composing input sends as `code`.
const UNIDENTIFIED: &str = "Unidentified";

/// The prefix headless-tree also accepts before a letter in a hotkey.
const KEY_PREFIX: &str = "key";

/// The `code`s of the modifier keys. Releasing one of them forgets every
/// other key held, since macOS sends no `keyup` for a key released while
/// Meta is down.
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

/// What a tree reads from its data: headless-tree's `dataLoader` and
/// `isItemFolder`.
pub trait TreeSource {
    /// The ids of the children of `item_id`, in order: `getChildren`.
    fn children_of(&self, item_id: &str) -> Vec<String>;

    /// Whether `item_id` is a folder: `isItemFolder`. The root is always one.
    fn is_item_folder(&self, item_id: &str) -> bool;

    /// The name of `item_id`: `getItemName`, which the search and the
    /// renaming read. A tree without them may leave it empty.
    fn name_of(&self, _item_id: &str) -> String {
        String::new()
    }
}

/// Where a row sits in the tree, as headless-tree's `ItemMeta`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemMeta {
    /// The item's id.
    pub item_id: String,
    /// The id of its parent: the root's for a row of the first level.
    pub parent_id: String,
    /// How deep it sits, 0 for a child of the root.
    pub level: usize,
    /// Its place among the rows, from 0.
    pub index: usize,
    /// How many children its parent has.
    pub set_size: usize,
    /// Its place among them, from 0.
    pub pos_in_set: usize,
}

/// The rows a tree draws: the children of the root, each followed by its
/// own children while it is open, as headless-tree's `getItemsMeta` lists
/// them. An item met again below itself is skipped, as headless-tree skips
/// a circular reference.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeRows {
    rows: Vec<ItemMeta>,
    index_of: HashMap<String, usize>,
}

impl TreeRows {
    /// The rows of the tree under `root_item_id`, with `expanded_items`
    /// open.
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

    /// Every row, in order.
    pub fn rows(&self) -> &[ItemMeta] {
        &self.rows
    }

    /// The row of `item_id`, when the tree draws it.
    pub fn meta_of(&self, item_id: &str) -> Option<&ItemMeta> {
        let index = self.index_of.get(item_id)?;
        self.rows.get(*index)
    }

    /// The first row.
    pub fn first(&self) -> Option<&ItemMeta> {
        self.rows.first()
    }

    /// The last row.
    pub fn last(&self) -> Option<&ItemMeta> {
        self.rows.last()
    }

    /// The row at `index`.
    pub fn at(&self, index: usize) -> Option<&ItemMeta> {
        self.rows.get(index)
    }

    /// How many rows the tree draws.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether the tree draws no row.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// The data a walk through the open folders reads.
struct Walk<'a> {
    source: &'a dyn TreeSource,
    expanded_items: &'a [String],
}

/// Where the walk meets an item.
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

/// Whether `item_id` is a folder, as headless-tree's `isFolder`: the root,
/// or an item its data calls a folder.
pub fn is_folder(source: &dyn TreeSource, root_item_id: &str, item_id: &str) -> bool {
    let is_root = item_id == root_item_id;
    if is_root {
        return true;
    }
    source.is_item_folder(item_id)
}

/// The hotkeys of headless-tree's tree feature, by their names there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeHotkey {
    /// ArrowDown: the focus moves to the next row.
    FocusNextItem,
    /// ArrowUp: the focus moves to the row before.
    FocusPreviousItem,
    /// ArrowRight: a closed folder opens, any other row passes the focus
    /// on to the next row.
    ExpandOrDown,
    /// ArrowLeft: an open folder, or a row of the first level, closes,
    /// any other row passes the focus up to its parent.
    CollapseOrUp,
    /// Home: the focus moves to the first row.
    FocusFirstItem,
    /// End: the focus moves to the last row.
    FocusLastItem,
}

impl TreeHotkey {
    /// The key it answers, as headless-tree writes it.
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

    /// Whether it runs again while its key is held: the arrows do, Home and
    /// End do not.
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

    /// Whether it stops the key's default action, the page's scroll: only
    /// ArrowDown and ArrowUp do.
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

    /// Whether `pressed`, the keys held now, is this hotkey: its key alone.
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

/// A `keydown` as the tree reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyInput<'a> {
    /// The event's `code`, such as `ArrowDown`.
    pub code: &'a str,
    /// The event's `key`, read when `code` is empty or unidentified.
    pub key: &'a str,
    /// Whether the event comes from an `<input>`, where the tree's hotkeys
    /// stay silent.
    pub is_input_focused: bool,
}

/// The keys held down, as headless-tree's core hotkeys follow them: a
/// hotkey runs only when its key is the one key held.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PressedKeys {
    keys: Vec<String>,
}

impl PressedKeys {
    /// Notes a `keydown` on the tree, and gives the hotkey to run, if any.
    /// When the hotkey `prevents_default`, the caller stops the event's
    /// default action before running it.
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

    /// Notes a `keydown` on the tree, and gives the keys held as the
    /// features' hotkeys are matched. A key pressed in an `<input>` is
    /// forgotten at once, since the input sends no `keyup` for it.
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

    /// Notes a `keyup` anywhere on the page.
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

    /// Forgets every key, as when the window gets the focus back.
    pub fn clear(&mut self) {
        self.keys.clear();
    }

    /// The keys held, in the order they were pressed.
    pub fn keys(&self) -> &[String] {
        &self.keys
    }
}

/// The keys held as a `keydown` is matched against the hotkeys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPress {
    /// The keys held, the new one included, in the order they were pressed.
    pub held: Vec<String>,
    /// Whether the key was not held already, so the press is not a repeat.
    pub is_new_key: bool,
}

/// The `code` of a key, or its `key` when a phone keyboard or a composing
/// input sends no code.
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

/// Whether a click with `modifiers` held leaves a folder as it is: Control,
/// Shift or Meta, as headless-tree reads them. Alt does not count.
fn keeps_folder(modifiers: Modifiers) -> bool {
    let control_or_shift = modifiers.control || modifiers.shift;
    control_or_shift || modifiers.meta
}

/// What the page does once a hotkey or a click has run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeOutcome {
    /// Moves the page's focus to the element of the focused row, as
    /// headless-tree's `updateDomFocus` does after a short wait.
    pub moves_focus: bool,
}

/// The row that holds the focus, as `getFocusedItem` finds it.
enum FocusedRow<'a> {
    /// A row the tree draws.
    Drawn(&'a ItemMeta),
    /// An item the tree does not draw, inside a closed folder: headless-tree
    /// gives it the place before the first row and no parent.
    Hidden(&'a str),
    /// The tree draws no row.
    Missing,
}

/// What headless-tree keeps of a tree: the open folders and the focused
/// item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeState {
    /// The folders that are open, in the order they opened.
    pub expanded_items: Vec<String>,
    /// The item that holds the focus. With none, the first row holds it.
    pub focused_item: Option<String>,
    /// The selected items, in the order they were selected: the selection
    /// feature's `selectedItems`.
    pub selected_items: Vec<String>,
    /// The checked items, a folder's leaves possibly twice: the checkboxes
    /// feature's `checkedItems`.
    pub checked_items: Vec<String>,
    /// The text searched, `None` while the search is closed: the search
    /// feature's `search`.
    pub search: Option<String>,
    /// The item being renamed: the renaming feature's `renamingItem`.
    pub renaming_item: Option<String>,
    /// The name typed for it: `renamingValue`.
    pub renaming_value: String,
    /// The drag in progress, from a pointer or from the keyboard: the drag
    /// and drop feature's `dnd`.
    pub dnd: Option<DndState>,
    /// What a drag from the keyboard has done so far: the keyboard drag
    /// and drop feature's `assistiveDndState`.
    pub assistive_dnd_state: AssistiveDndState,
}

impl TreeState {
    /// A state with `expanded_items` open and the focus on the first row,
    /// as `initialState: { expandedItems }` gives it.
    pub fn with_expanded(expanded_items: &[&str]) -> Self {
        let expanded_items = expanded_items.iter().map(|id| id.to_string()).collect();
        Self {
            expanded_items,
            ..Self::default()
        }
    }

    /// Whether `item_id` is open.
    pub fn is_expanded(&self, item_id: &str) -> bool {
        self.expanded_items.iter().any(|id| id == item_id)
    }

    /// Whether the row `meta` holds the focus: the focused item, or the
    /// first row while no item is focused.
    pub fn is_focused(&self, meta: &ItemMeta) -> bool {
        let Some(focused) = &self.focused_item else {
            return meta.index == 0;
        };
        focused == &meta.item_id
    }

    /// Gives `item_id` the focus.
    pub fn set_focused(&mut self, item_id: &str) {
        self.focused_item = Some(item_id.to_string());
    }

    /// Opens `item_id`, when it is a folder.
    pub fn expand(&mut self, item_id: &str, is_folder: bool) {
        if !is_folder {
            return;
        }
        self.expanded_items.push(item_id.to_string());
    }

    /// Closes `item_id`, when it is a folder.
    pub fn collapse(&mut self, item_id: &str, is_folder: bool) {
        if !is_folder {
            return;
        }
        self.expanded_items.retain(|id| id != item_id);
    }

    /// A click on `item_id`: it takes the focus, and a folder opens or
    /// closes unless Control, Shift or Meta is held.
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

    /// Runs `hotkey` on the tree whose rows are `rows`. `is_folder` tells
    /// the folders apart, as [`is_folder`] does.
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

    /// Gives the first row the focus, as `updateDomFocus` does when the
    /// focused item has no element.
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

/// The parent of a row, as `getParent` finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Parent {
    /// A row of the first level, whose parent is the root.
    Root,
    /// A deeper row, whose parent is another row.
    Item(String),
    /// A hidden item, which has no parent.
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
