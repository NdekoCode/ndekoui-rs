//! The rules of ndekoui's `CheckboxTree`: which boxes of a nested list are
//! checked, and what one click checks or clears.
//!
//! A leaf is checked when its id is in the checked set. A parent is checked
//! when every child is, mixed when at least one child is checked or mixed,
//! and clear otherwise. Clicking a box that is not fully checked checks it
//! and everything below it; clicking a checked box clears them all.

use std::collections::HashSet;

/// One box of the tree, with the boxes nested under it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckboxTreeNode {
    /// The id, unique in the tree.
    pub id: String,
    /// The text next to the box.
    pub label: String,
    /// Whether the box starts checked. Only leaves read it: a parent's state
    /// comes from its children.
    pub default_checked: bool,
    /// The nested boxes, or `None` for a leaf. An empty list is a parent
    /// whose every child is checked, as in ndekoui.
    pub children: Option<Vec<CheckboxTreeNode>>,
}

impl CheckboxTreeNode {
    /// A leaf box.
    pub fn leaf(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            default_checked: false,
            children: None,
        }
    }

    /// A parent box with `children` under it.
    pub fn parent(
        id: impl Into<String>,
        label: impl Into<String>,
        children: Vec<CheckboxTreeNode>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            default_checked: false,
            children: Some(children),
        }
    }

    /// The same box, starting checked.
    pub fn checked(mut self) -> Self {
        self.default_checked = true;
        self
    }
}

/// What a box shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckboxTreeState {
    /// Clear.
    Unchecked,
    /// Ticked.
    Checked,
    /// Some of the boxes below are ticked.
    Indeterminate,
}

impl CheckboxTreeState {
    /// Whether the box is ticked.
    pub fn is_checked(self) -> bool {
        self == Self::Checked
    }

    /// Whether the box shows the mixed mark.
    pub fn is_indeterminate(self) -> bool {
        self == Self::Indeterminate
    }

    /// Whether the box is ticked or mixed.
    fn is_partly_checked(self) -> bool {
        self != Self::Unchecked
    }
}

/// The ids of the boxes that start checked in `tree`.
pub fn default_checked_ids(tree: &CheckboxTreeNode) -> HashSet<String> {
    let mut checked = HashSet::new();
    collect_default_checked(tree, &mut checked);
    checked
}

fn collect_default_checked(node: &CheckboxTreeNode, checked: &mut HashSet<String>) {
    if node.default_checked {
        checked.insert(node.id.clone());
    }
    for child in node.children.iter().flatten() {
        collect_default_checked(child, checked);
    }
}

/// What `node` shows when the ids in `checked_ids` are checked.
pub fn state_of(node: &CheckboxTreeNode, checked_ids: &HashSet<String>) -> CheckboxTreeState {
    let Some(children) = &node.children else {
        return leaf_state(checked_ids.contains(&node.id));
    };
    let mut every_child_checked = true;
    let mut some_child_partly_checked = false;
    for child in children {
        let child_state = state_of(child, checked_ids);
        if !child_state.is_checked() {
            every_child_checked = false;
        }
        if child_state.is_partly_checked() {
            some_child_partly_checked = true;
        }
    }
    if every_child_checked {
        return CheckboxTreeState::Checked;
    }
    if some_child_partly_checked {
        return CheckboxTreeState::Indeterminate;
    }
    CheckboxTreeState::Unchecked
}

fn leaf_state(is_checked: bool) -> CheckboxTreeState {
    if is_checked {
        return CheckboxTreeState::Checked;
    }
    CheckboxTreeState::Unchecked
}

/// The checked ids after a click on `node`: a box that is not fully checked
/// becomes checked with everything below it, a checked one is cleared with
/// everything below it.
pub fn toggled(node: &CheckboxTreeNode, checked_ids: &HashSet<String>) -> HashSet<String> {
    let mut next = checked_ids.clone();
    let state = state_of(node, checked_ids);
    let should_check = !state.is_checked();
    set_checked(node, should_check, &mut next);
    next
}

fn set_checked(node: &CheckboxTreeNode, is_checked: bool, checked: &mut HashSet<String>) {
    if is_checked {
        checked.insert(node.id.clone());
    } else {
        checked.remove(&node.id);
    }
    for child in node.children.iter().flatten() {
        set_checked(child, is_checked, checked);
    }
}
