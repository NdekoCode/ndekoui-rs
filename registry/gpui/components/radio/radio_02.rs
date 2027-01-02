use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct DensityOption {
    value: &'static str,
    label: &'static str,
}

const DENSITY_OPTIONS: [DensityOption; 3] = [
    DensityOption {
        value: "comfortable",
        label: "Comfortable",
    },
    DensityOption {
        value: "compact",
        label: "Compact",
    },
    DensityOption {
        value: "spacious",
        label: "Spacious",
    },
];

pub struct Radio02 {
    key: Key,
}

component!(Radio02);
ndekoui_gpui::default_new!(Radio02);

#[allow(dead_code)]
impl Radio02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(
                Look::new()
                    .var("primary", theme().info)
                    .var("ring", theme().info),
            )
            .default_value("comfortable")
            .aria_label("Row density")
            .children(DENSITY_OPTIONS.iter().map(|option| {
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
