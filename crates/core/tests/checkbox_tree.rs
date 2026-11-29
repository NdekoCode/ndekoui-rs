use std::collections::HashSet;

use ndekoui_core::checkbox_tree::{
    CheckboxTreeNode, CheckboxTreeState, default_checked_ids, state_of, toggled,
};

/// The demo's tree: all > (mentions*, comments > (own-tasks*, followed-tasks), due-dates).
fn notifications() -> CheckboxTreeNode {
    let comments = CheckboxTreeNode::parent(
        "comments",
        "Comments",
        vec![
            CheckboxTreeNode::leaf("own-tasks", "On my tasks").checked(),
            CheckboxTreeNode::leaf("followed-tasks", "On tasks I follow"),
        ],
    );
    CheckboxTreeNode::parent(
        "all",
        "All notifications",
        vec![
            CheckboxTreeNode::leaf("mentions", "Mentions").checked(),
            comments,
            CheckboxTreeNode::leaf("due-dates", "Due dates"),
        ],
    )
}

fn ids(list: &[&str]) -> HashSet<String> {
    list.iter().map(|id| id.to_string()).collect()
}

fn child(tree: &CheckboxTreeNode, index: usize) -> &CheckboxTreeNode {
    let children = tree.children.as_ref().expect("a parent");
    &children[index]
}

#[test]
fn default_checked_ids_collects_every_level() {
    let tree = notifications();
    assert_eq!(default_checked_ids(&tree), ids(&["mentions", "own-tasks"]));
}

#[test]
fn leaf_state_follows_the_set() {
    let tree = notifications();
    let mentions = child(&tree, 0);
    let due_dates = child(&tree, 2);
    let checked = default_checked_ids(&tree);
    assert_eq!(state_of(mentions, &checked), CheckboxTreeState::Checked);
    assert_eq!(state_of(due_dates, &checked), CheckboxTreeState::Unchecked);
}

#[test]
fn parent_is_mixed_when_some_children_are_checked() {
    let tree = notifications();
    let comments = child(&tree, 1);
    let checked = default_checked_ids(&tree);
    assert_eq!(
        state_of(comments, &checked),
        CheckboxTreeState::Indeterminate
    );
    assert_eq!(state_of(&tree, &checked), CheckboxTreeState::Indeterminate);
}

#[test]
fn parent_is_mixed_when_a_child_is_mixed() {
    let tree = notifications();
    let checked = ids(&["own-tasks"]);
    assert_eq!(state_of(&tree, &checked), CheckboxTreeState::Indeterminate);
}

#[test]
fn parent_is_checked_when_every_child_is_checked() {
    let tree = notifications();
    let checked = ids(&["mentions", "own-tasks", "followed-tasks", "due-dates"]);
    assert_eq!(state_of(&tree, &checked), CheckboxTreeState::Checked);
}

#[test]
fn parent_ignores_its_own_id() {
    let tree = notifications();
    let checked = ids(&["all", "comments"]);
    assert_eq!(state_of(&tree, &checked), CheckboxTreeState::Unchecked);
}

#[test]
fn parent_without_children_is_checked() {
    let empty = CheckboxTreeNode::parent("empty", "Empty", Vec::new());
    assert_eq!(
        state_of(&empty, &HashSet::new()),
        CheckboxTreeState::Checked
    );
}

#[test]
fn toggling_a_mixed_parent_checks_its_branch() {
    let tree = notifications();
    let comments = child(&tree, 1);
    let checked = default_checked_ids(&tree);
    let next = toggled(comments, &checked);
    assert_eq!(
        next,
        ids(&["mentions", "comments", "own-tasks", "followed-tasks"])
    );
    assert_eq!(state_of(comments, &next), CheckboxTreeState::Checked);
}

#[test]
fn toggling_a_checked_parent_clears_its_branch() {
    let tree = notifications();
    let checked = ids(&["mentions", "own-tasks", "followed-tasks", "due-dates"]);
    let next = toggled(&tree, &checked);
    assert!(next.is_empty());
}

#[test]
fn toggling_a_leaf_flips_it_alone() {
    let tree = notifications();
    let due_dates = child(&tree, 2);
    let checked = default_checked_ids(&tree);
    let next = toggled(due_dates, &checked);
    assert_eq!(next, ids(&["mentions", "own-tasks", "due-dates"]));
    let back = toggled(due_dates, &next);
    assert_eq!(back, checked);
}

#[test]
fn toggling_the_root_from_mixed_checks_everything() {
    let tree = notifications();
    let checked = default_checked_ids(&tree);
    let next = toggled(&tree, &checked);
    assert_eq!(state_of(&tree, &next), CheckboxTreeState::Checked);
    assert_eq!(next.len(), 6);
}
