use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const PRIORITIES: [(&str, &str); 4] = [
    ("Urgent", "urgent"),
    ("High", "high"),
    ("Medium", "medium"),
    ("Low", "low"),
];

fn priority_labels() -> Vec<ItemLabel> {
    PRIORITIES
        .iter()
        .map(|(label, value)| ItemLabel::new(*value, *label))
        .collect()
}

pub struct SelectDemo {
    key: Key,
}

component!(SelectDemo);
ndekoui_gpui::default_new!(SelectDemo);

#[allow(dead_code)]
impl SelectDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SelectDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Priority"))
            .child(
                Select::new()
                    .items(priority_labels())
                    .default_value("medium")
                    .child(
                        SelectTrigger::new()
                            .child(SelectValue::new().placeholder("Pick a priority")),
                    )
                    .child(
                        SelectContent::new().children(
                            PRIORITIES
                                .into_iter()
                                .map(|(label, value)| SelectItem::new().value(value).child(label)),
                        ),
                    ),
            )
    }
}
