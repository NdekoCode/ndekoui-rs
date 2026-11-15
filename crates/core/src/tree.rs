//! The tree of headless-tree 1.8.0, without a DOM, as ndekoui's `Tree`
//! uses it with the synchronous data loader: the rows a tree draws and the
//! folders that are open. The `tree` part of each flavour applies these
//! answers to its elements.

use std::collections::HashMap;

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
