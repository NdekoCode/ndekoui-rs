use std::collections::HashMap;
use std::rc::Rc;

use ndekoui_leptos::tree::{DragTarget, TreeConfig, TreeDataLoader, TreeState};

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
pub fn find_branch(branch: &'static Branch, branch_id: &str) -> BranchItem {
    let is_wanted = branch.id == branch_id;
    if is_wanted {
        return Some(branch);
    }
    let mut children = branch.children.iter();
    children.find_map(|child| find_branch(child, branch_id))
}

/// Every branch of `branch`, each folder before its children:
/// `indexBranches`.
fn collect_branches(branch: &'static Branch, branches: &mut Vec<&'static Branch>) {
    branches.push(branch);
    for child in branch.children {
        collect_branches(child, branches);
    }
}

fn branches_of(root: &'static Branch) -> Vec<&'static Branch> {
    let mut branches = Vec::new();
    collect_branches(root, &mut branches);
    branches
}

fn ids_of(branches: Vec<&'static Branch>) -> Vec<String> {
    let ids = branches.into_iter().map(|branch| branch.id.to_string());
    ids.collect()
}

/// The ids of the branches of `root` that have no children: `leafIdsOf`.
pub fn leaf_ids_of(root: &'static Branch) -> Vec<String> {
    let mut branches = branches_of(root);
    branches.retain(|branch| branch.children.is_empty());
    ids_of(branches)
}

/// The ids of the branches of `root` that have children, the root
/// included: `folderIdsOf`.
pub fn folder_ids_of(root: &'static Branch) -> Vec<String> {
    let mut branches = branches_of(root);
    branches.retain(|branch| !branch.children.is_empty());
    ids_of(branches)
}

/// The branch whose children hold `branch_id`, from `parentIdsOf`.
pub fn parent_of(root: &'static Branch, branch_id: &str) -> BranchItem {
    let branches = branches_of(root);
    branches.into_iter().find(|branch| {
        let mut children = branch.children.iter();
        children.any(|child| child.id == branch_id)
    })
}

/// How many of `ids` are in `picked_ids`. A tree may list a checked id
/// twice, so the ids are counted from the side that has each of them once:
/// `countIn`.
pub fn count_in(ids: &[String], picked_ids: &[String]) -> usize {
    let picked = ids.iter().filter(|id| picked_ids.contains(id));
    picked.count()
}

/// A branch whose name or place can change: `FlatNode`.
#[derive(Clone, PartialEq)]
pub struct FlatNode {
    pub name: String,
    pub is_folder: bool,
    pub child_ids: Vec<String>,
}

/// Every node of a tree by id: `FlatNodes`.
pub type FlatNodes = HashMap<String, FlatNode>;

fn flat_node_of(branch: &'static Branch) -> FlatNode {
    let is_folder = !branch.children.is_empty();
    let child_ids = branch.children.iter().map(|child| child.id.to_string());
    FlatNode {
        name: branch.name.to_string(),
        is_folder,
        child_ids: child_ids.collect(),
    }
}

/// Every branch of `root` as a node that can change: `flattenBranches`.
pub fn flatten_branches(root: &'static Branch) -> FlatNodes {
    let branches = branches_of(root);
    let nodes = branches
        .into_iter()
        .map(|branch| (branch.id.to_string(), flat_node_of(branch)));
    nodes.collect()
}

/// What a tree of nodes reads for an id: its node, or none for an id the
/// nodes do not hold.
pub type NodeItem = Option<FlatNode>;

/// The name of a node: `nameOf`.
pub fn node_name_of(item: &NodeItem) -> String {
    let Some(node) = item else {
        return String::new();
    };
    node.name.clone()
}

/// Whether a node is a folder: `isFlatFolder`.
pub fn is_flat_folder(item: &NodeItem) -> bool {
    let Some(node) = item else {
        return false;
    };
    node.is_folder
}

/// Where the rows land among the children left: at the place dropped on,
/// or after the last child.
fn slot_of(target: &DragTarget, sibling_count: usize) -> usize {
    let Some(place) = target.place else {
        return sibling_count;
    };
    place.insertion_index
}

/// Moves the nodes of `moved_ids` into the target's node, in one update,
/// so no render ever shows the moved rows missing from the tree:
/// `moveNodes`.
pub fn move_nodes(nodes: &mut FlatNodes, moved_ids: &[String], target: &DragTarget) {
    for node in nodes.values_mut() {
        node.child_ids
            .retain(|child_id| !moved_ids.contains(child_id));
    }
    let Some(parent) = nodes.get_mut(&target.item_id) else {
        return;
    };
    let sibling_count = parent.child_ids.len();
    let slot = slot_of(target, sibling_count);
    let kept_slot = slot.min(sibling_count);
    let after = parent.child_ids.split_off(kept_slot);
    parent.child_ids.extend_from_slice(moved_ids);
    parent.child_ids.extend(after);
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
