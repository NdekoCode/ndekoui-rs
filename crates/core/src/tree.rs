//! The tree of headless-tree 1.8.0, without a DOM, as ndekoui's `Tree`
//! uses it with the synchronous data loader and the core hotkeys: the rows a
//! tree draws, the folders that are open, and the keys that name a hotkey.
//! The `tree` part of each flavour applies these answers to its elements.

use std::collections::HashMap;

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

/// What headless-tree keeps of a tree: the open folders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeState {
    /// The folders that are open, in the order they opened.
    pub expanded_items: Vec<String>,
}

impl TreeState {
    /// A state with `expanded_items` open, as
    /// `initialState: { expandedItems }` gives it.
    pub fn with_expanded(expanded_items: &[&str]) -> Self {
        let expanded_items = expanded_items.iter().map(|id| id.to_string()).collect();
        Self { expanded_items }
    }

    /// Whether `item_id` is open.
    pub fn is_expanded(&self, item_id: &str) -> bool {
        self.expanded_items.iter().any(|id| id == item_id)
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
}
