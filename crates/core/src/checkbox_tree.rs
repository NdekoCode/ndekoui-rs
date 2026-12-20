use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckboxTreeNode {
    pub id: String,
    pub label: String,
    pub default_checked: bool,
    pub children: Option<Vec<CheckboxTreeNode>>,
}

impl CheckboxTreeNode {
    pub fn leaf(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            default_checked: false,
            children: None,
        }
    }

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

    pub fn checked(mut self) -> Self {
        self.default_checked = true;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckboxTreeState {
    Unchecked,
    Checked,
    Indeterminate,
}

impl CheckboxTreeState {
    pub fn is_checked(self) -> bool {
        self == Self::Checked
    }

    pub fn is_indeterminate(self) -> bool {
        self == Self::Indeterminate
    }

    fn is_partly_checked(self) -> bool {
        self != Self::Unchecked
    }
}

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
