#![allow(dead_code, reason = "a project calls it where it draws one")]

use std::collections::HashSet;

use dioxus::prelude::*;
use ndekoui_dioxus::checkbox_tree::{default_checked_ids, state_of, toggled};

pub use ndekoui_dioxus::checkbox_tree::CheckboxTreeNode;

pub struct CheckboxTreeRenderProps {
    pub node: CheckboxTreeNode,
    pub checked: bool,
    pub indeterminate: bool,
    pub on_checked_change: EventHandler<bool>,
    pub children: Option<Element>,
}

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
