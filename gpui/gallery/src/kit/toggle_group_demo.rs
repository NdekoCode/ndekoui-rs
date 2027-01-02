use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle::ToggleVariant;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

pub struct ToggleGroupDemo {
    key: Key,
}

component!(ToggleGroupDemo);
ndekoui_gpui::default_new!(ToggleGroupDemo);

#[allow(dead_code)]
impl ToggleGroupDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToggleGroupDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let layouts = vec!["list".to_string()];
        let filters = vec!["assigned".to_string()];

        div()
            .look(Look::new().flex().flex_col().items_center().gap_4())
            .child(
                ToggleGroup::new()
                    .travel(true)
                    .default_value(layouts)
                    .aria_label("Layout")
                    .child(ToggleGroupItem::new().value("list").child("List"))
                    .child(ToggleGroupItem::new().value("board").child("Board"))
                    .child(ToggleGroupItem::new().value("timeline").child("Timeline")),
            )
            .child(
                ToggleGroup::new()
                    .variant(ToggleVariant::Outline)
                    .multiple(true)
                    .default_value(filters)
                    .aria_label("Filters")
                    .child(
                        ToggleGroupItem::new()
                            .value("assigned")
                            .child("Assigned to me"),
                    )
                    .child(ToggleGroupItem::new().value("due").child("Has a due date")),
            )
    }
}
