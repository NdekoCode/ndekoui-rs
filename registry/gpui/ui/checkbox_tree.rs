#![allow(dead_code, reason = "a project calls it where it draws one")]

use std::collections::HashSet;

use ndekoui_gpui::checkbox_tree::{default_checked_ids, state_of, toggled};
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::checkbox_tree::CheckboxTreeNode;

pub struct CheckboxTreeRenderProps {
    pub node: CheckboxTreeNode,
    pub checked: bool,
    pub indeterminate: bool,
    pub on_checked_change: EventHandler<bool>,
    pub children: Option<AnyElement>,
}

type RenderNode = Callback<CheckboxTreeRenderProps, AnyElement>;

pub struct CheckboxTree {
    key: Key,
    tree: Option<CheckboxTreeNode>,
    render_node: Option<Callback<CheckboxTreeRenderProps, AnyElement>>,
}

component!(CheckboxTree);
ndekoui_gpui::default_new!(CheckboxTree);

impl CheckboxTree {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tree: None,
            render_node: None,
        }
    }

    pub fn tree(mut self, tree: CheckboxTreeNode) -> Self {
        self.tree = Some(tree);
        self
    }

    pub fn render_node(
        mut self,
        render_node: impl Fn(CheckboxTreeRenderProps) -> AnyElement + 'static,
    ) -> Self {
        self.render_node = Some(Callback::new(render_node));
        self
    }
}

impl RenderOnce for CheckboxTree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = self.tree.expect("a checkbox tree takes its root node");
        let render_node = self.render_node.expect("a checkbox tree draws its nodes");
        let checked_ids = use_signal(window, cx, || default_checked_ids(&tree));
        drawn_node(tree, checked_ids, &render_node)
    }
}

fn drawn_node(
    node: CheckboxTreeNode,
    checked_ids: Signal<HashSet<String>>,
    render_node: &RenderNode,
) -> AnyElement {
    let children = drawn_children(&node, checked_ids, render_node);
    let state = checked_ids.with(|ids| state_of(&node, ids));
    let clicked = node.clone();
    let on_checked_change = Callback::new(move |_: bool| {
        let next = checked_ids.with(|ids| toggled(&clicked, ids));
        checked_ids.set(next);
    });
    let id = SharedString::from(node.id.clone());
    let drawn = render_node.call(CheckboxTreeRenderProps {
        node,
        checked: state.is_checked(),
        indeterminate: state.is_indeterminate(),
        on_checked_change,
        children,
    });
    div().id(id).child(drawn).into_any_element()
}

fn drawn_children(
    node: &CheckboxTreeNode,
    checked_ids: Signal<HashSet<String>>,
    render_node: &RenderNode,
) -> Option<AnyElement> {
    let children = node.children.clone()?;
    let nodes = children
        .into_iter()
        .map(|child| drawn_node(child, checked_ids, render_node));
    let list = div().flex().flex_col().gap_3().children(nodes);
    Some(list.into_any_element())
}
