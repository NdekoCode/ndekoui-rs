#![allow(dead_code, reason = "a project calls it where it draws one")]

use std::collections::HashSet;

use leptos::prelude::*;
use ndekoui_leptos::checkbox_tree::{default_checked_ids, state_of, toggled};

pub use ndekoui_leptos::checkbox_tree::CheckboxTreeNode;

pub struct CheckboxTreeRenderProps {
    pub node: CheckboxTreeNode,
    pub checked: Signal<bool>,
    pub indeterminate: Signal<bool>,
    pub on_checked_change: Callback<bool>,
    pub children: Option<AnyView>,
}

#[component]
pub fn CheckboxTree(
    tree: CheckboxTreeNode,
    render_node: Callback<CheckboxTreeRenderProps, AnyView>,
) -> impl IntoView {
    let checked_ids = RwSignal::new(default_checked_ids(&tree));
    render_tree_node(tree, checked_ids, render_node)
}

fn render_tree_node(
    node: CheckboxTreeNode,
    checked_ids: RwSignal<HashSet<String>>,
    render_node: Callback<CheckboxTreeRenderProps, AnyView>,
) -> AnyView {
    let children = render_children(&node, checked_ids, render_node);
    let watched = node.clone();
    let state = Memo::new(move |_| checked_ids.with(|ids| state_of(&watched, ids)));
    let checked = Signal::derive(move || state.get().is_checked());
    let indeterminate = Signal::derive(move || state.get().is_indeterminate());
    let clicked = node.clone();
    let on_checked_change = Callback::new(move |_: bool| {
        checked_ids.update(|ids| {
            let next = toggled(&clicked, ids);
            *ids = next;
        });
    });
    render_node.run(CheckboxTreeRenderProps {
        node,
        checked,
        indeterminate,
        on_checked_change,
        children,
    })
}

fn render_children(
    node: &CheckboxTreeNode,
    checked_ids: RwSignal<HashSet<String>>,
    render_node: Callback<CheckboxTreeRenderProps, AnyView>,
) -> Option<AnyView> {
    let children = node.children.as_ref()?;
    let mut views = Vec::new();
    for child in children {
        let view = render_tree_node(child.clone(), checked_ids, render_node);
        views.push(view);
    }
    Some(views.into_any())
}
