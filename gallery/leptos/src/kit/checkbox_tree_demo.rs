use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::checkbox_tree::{
    CheckboxTree, CheckboxTreeNode, CheckboxTreeRenderProps,
};
use crate::components::ui::label::Label;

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

#[component]
pub fn CheckboxTreeDemo() -> impl IntoView {
    let id = use_id();
    let render_node = Callback::new(move |props: CheckboxTreeRenderProps| {
        let node_id = format!("{id}-{}", props.node.id);
        let children = props
            .children
            .map(|children| view! { <div class="ms-6 space-y-3">{children}</div> });
        view! {
            <div class="flex items-center gap-2">
                <Checkbox
                    id=node_id.clone()
                    checked=props.checked
                    indeterminate=props.indeterminate
                    on_checked_change=props.on_checked_change
                />
                <Label attr:r#for=node_id>{props.node.label}</Label>
            </div>
            {children}
        }
        .into_any()
    });

    view! {
        <div class="space-y-3">
            <CheckboxTree tree=notifications() render_node=render_node />
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <CheckboxTreeDemo /> }.into_any()
}
