//! A nested list of checkboxes, as ndekoui's `CheckboxTree`: a parent box is
//! ticked when every box below it is, mixed when some are, and a click on it
//! ticks or clears its whole branch. The caller draws each box.

#![allow(dead_code, reason = "a project calls it where it draws one")]

use std::collections::HashSet;

use dioxus::prelude::*;
use ndekoui_dioxus::checkbox_tree::{default_checked_ids, state_of, toggled};

pub use ndekoui_dioxus::checkbox_tree::CheckboxTreeNode;

/// What `render_node` gets for one box.
pub struct CheckboxTreeRenderProps {
    /// The box.
    pub node: CheckboxTreeNode,
    /// Whether the box is ticked.
    pub checked: bool,
    /// Whether the box shows the mixed mark.
    pub indeterminate: bool,
    /// Ticks or clears the box and its branch. It ignores the value it gets,
    /// so it plugs straight into a checkbox's `on_checked_change`.
    pub on_checked_change: EventHandler<bool>,
    /// The boxes below, already drawn, or `None` for a leaf.
    pub children: Option<Element>,
}

/// Draws `tree` through `render_node`, one call per box, from the root
/// down. The boxes start as `default_checked` says and follow the clicks.
#[component]
pub fn CheckboxTree(
    tree: CheckboxTreeNode,
    render_node: Callback<CheckboxTreeRenderProps, Element>,
) -> Element {
    let initial_tree = tree.clone();
    let checked_ids = use_signal(move || default_checked_ids(&initial_tree));
    rsx! {
        CheckboxTreeItem { node: tree, checked_ids, render_node }
    }
}

/// One box and its branch, a component of its own so that its click
/// handler lives as long as the box.
#[component]
fn CheckboxTreeItem(
    node: CheckboxTreeNode,
    checked_ids: Signal<HashSet<String>>,
    render_node: Callback<CheckboxTreeRenderProps, Element>,
) -> Element {
    let children = render_children(&node, checked_ids, render_node);
    let state = checked_ids.with(|ids| state_of(&node, ids));
    let clicked = node.clone();
    let mut writable_ids = checked_ids;
    let on_checked_change = use_callback(move |_: bool| {
        let next = writable_ids.with(|ids| toggled(&clicked, ids));
        writable_ids.set(next);
    });
    render_node.call(CheckboxTreeRenderProps {
        node,
        checked: state.is_checked(),
        indeterminate: state.is_indeterminate(),
        on_checked_change,
        children,
    })
}

fn render_children(
    node: &CheckboxTreeNode,
    checked_ids: Signal<HashSet<String>>,
    render_node: Callback<CheckboxTreeRenderProps, Element>,
) -> Option<Element> {
    let children = node.children.clone()?;
    Some(rsx! {
        for child in children {
            CheckboxTreeItem {
                key: "{child.id}",
                node: child.clone(),
                checked_ids,
                render_node,
            }
        }
    })
}
