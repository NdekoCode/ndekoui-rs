use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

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

pub struct CheckboxTreeDemo {
    key: Key,
}

component!(CheckboxTreeDemo);
ndekoui_gpui::default_new!(CheckboxTreeDemo);

#[allow(dead_code)]
impl CheckboxTreeDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CheckboxTreeDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let tree = use_hook(window, cx, notifications);
        let render_node = use_callback(window, cx, move |props: CheckboxTreeRenderProps| {
            let node_id = format!("{id}-{}", props.node.id);
            let label = props.node.label;
            Roots::new()
                .child(
                    div()
                        .id(node_id.clone())
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            Checkbox::new()
                                .id(node_id.clone())
                                .checked(props.checked)
                                .indeterminate(props.indeterminate)
                                .on_checked_change({
                                    let callback = props.on_checked_change.clone();
                                    move |event| callback.call(event)
                                }),
                        )
                        .child(Label::new().r#for(node_id.clone()).child(label)),
                )
                .when_some(props.children, |parent, children| {
                    parent.child(
                        div()
                            .look(Look::new().ml_6().flex().flex_col().gap_y_3())
                            .child(children),
                    )
                })
                .into_any_element()
        });

        div().look(Look::new().flex().flex_col().gap_y_3()).child(
            CheckboxTree::new()
                .tree(tree)
                .render_node(move |event| render_node.call(event)),
        )
    }
}
