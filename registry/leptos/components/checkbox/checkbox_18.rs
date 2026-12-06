use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::checkbox_tree::{
    CheckboxTree, CheckboxTreeNode, CheckboxTreeRenderProps,
};
use crate::components::ui::label::Label;

fn projects() -> CheckboxTreeNode {
    let mobile = vec![
        CheckboxTreeNode::leaf("ios", "iOS release"),
        CheckboxTreeNode::leaf("android", "Android release").checked(),
    ];
    let children = vec![
        CheckboxTreeNode::leaf("website", "Website redesign").checked(),
        CheckboxTreeNode::parent("mobile", "Mobile app", mobile),
        CheckboxTreeNode::leaf("brand", "Brand refresh"),
    ];
    CheckboxTreeNode::parent("all", "All projects", children)
}

/// Nested project boxes: a parent ticks or clears its whole branch and
/// shows a mixed mark when only some of it is ticked.
#[component]
pub fn Checkbox18() -> impl IntoView {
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
            <CheckboxTree tree=projects() render_node=render_node />
        </div>
    }
}
