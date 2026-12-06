use std::rc::Rc;

use ndekoui_dioxus::tree::{TreeConfig, TreeDataLoader, TreeState};

/// A node of a tree's data: a folder with its children, or a leaf with none.
#[derive(Debug)]
pub struct Branch {
    pub id: &'static str,
    pub name: &'static str,
    pub children: &'static [Branch],
}

/// What the tree reads for an id: its branch, or none for an id the data
/// does not hold.
pub type BranchItem = Option<&'static Branch>;

/// The branch of `branch` or below it whose id is `branch_id`.
fn find_branch(branch: &'static Branch, branch_id: &str) -> BranchItem {
    let is_wanted = branch.id == branch_id;
    if is_wanted {
        return Some(branch);
    }
    let mut children = branch.children.iter();
    children.find_map(|child| find_branch(child, branch_id))
}

fn child_ids_of(root: &'static Branch, branch_id: &str) -> Vec<String> {
    let Some(branch) = find_branch(root, branch_id) else {
        return Vec::new();
    };
    let ids = branch.children.iter().map(|child| child.id.to_string());
    ids.collect()
}

fn name_of(item: &BranchItem) -> String {
    let Some(branch) = item else {
        return String::new();
    };
    branch.name.to_string()
}

fn has_children(item: &BranchItem) -> bool {
    let Some(branch) = item else {
        return false;
    };
    !branch.children.is_empty()
}

/// The tree of `root`, with the folders of `open_at_start` open: a folder
/// is a branch with children.
pub fn branch_config(root: &'static Branch, open_at_start: &[&str]) -> TreeConfig<BranchItem> {
    let get_item = move |branch_id: &str| find_branch(root, branch_id);
    let get_children = move |branch_id: &str| child_ids_of(root, branch_id);
    let data_loader = TreeDataLoader {
        get_item: Rc::new(get_item),
        get_children: Rc::new(get_children),
    };
    TreeConfig {
        initial_state: TreeState::with_expanded(open_at_start),
        root_item_id: root.id.to_string(),
        get_item_name: Rc::new(name_of),
        is_item_folder: Rc::new(has_children),
        data_loader,
        on_primary_action: None,
    }
}
