use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct VisibilityOption {
    value: &'static str,
    label: &'static str,
}

const VISIBILITY_OPTIONS: [VisibilityOption; 3] = [
    VisibilityOption {
        value: "everyone",
        label: "Everyone",
    },
    VisibilityOption {
        value: "members",
        label: "Members only",
    },
    VisibilityOption {
        value: "private",
        label: "Only me",
    },
];

pub struct Radio01 {
    key: Key,
}

component!(Radio01);
ndekoui_gpui::default_new!(Radio01);

#[allow(dead_code)]
impl Radio01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .default_value("everyone")
            .aria_label("Project visibility")
            .children(VISIBILITY_OPTIONS.iter().map(|option| {
                let item_id = format!("{id}-{}", option.value);
                div()
                    .id(option.value)
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        RadioGroupItem::new()
                            .value(option.value)
                            .id(item_id.clone()),
                    )
                    .child(Label::new().r#for(item_id).child(option.label))
                    .into_any_element()
            }))
    }
}
