use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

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

pub struct Checkbox18 {
    key: Key,
}

component!(Checkbox18);
ndekoui_gpui::default_new!(Checkbox18);

#[allow(dead_code)]
impl Checkbox18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let render_node = use_callback(window, cx, move |props: CheckboxTreeRenderProps| {
            let node_id = format!("{id}-{}", props.node.id);
            Roots::new()
                .child(
                    div()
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
                        .child(Label::new().r#for(node_id).child(props.node.label.clone())),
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
                .tree(projects())
                .render_node(move |event| render_node.call(event)),
        )
    }
}
