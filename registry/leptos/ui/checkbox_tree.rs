//! A nested list of checkboxes, as ndekoui's `CheckboxTree`: a parent box is
//! ticked when every box below it is, mixed when some are, and a click on it
//! ticks or clears its whole branch. The caller draws each box.

#![allow(dead_code, reason = "a project calls it where it draws one")]

use std::collections::HashSet;

use leptos::prelude::*;
use ndekoui_leptos::checkbox_tree::{default_checked_ids, state_of, toggled};

pub use ndekoui_leptos::checkbox_tree::CheckboxTreeNode;

/// What `render_node` gets for one box.
pub struct CheckboxTreeRenderProps {
    /// The box.
    pub node: CheckboxTreeNode,
    /// Whether the box is ticked, following the clicks.
    pub checked: Signal<bool>,
    /// Whether the box shows the mixed mark, following the clicks.
    pub indeterminate: Signal<bool>,
    /// Ticks or clears the box and its branch. It ignores the value it gets,
    /// so it plugs straight into a checkbox's `on_checked_change`.
    pub on_checked_change: Callback<bool>,
    /// The boxes below, already drawn, or `None` for a leaf.
    pub children: Option<AnyView>,
}

/// Draws `tree` through `render_node`, one call per box, from the root
/// down. The boxes start as `default_checked` says and follow the clicks.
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
