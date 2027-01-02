use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: [Framework; 4] = [
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "nextjs",
        label: "Next.js",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
    },
];

fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

pub struct Select20 {
    key: Key,
}

component!(Select20);
ndekoui_gpui::default_new!(Select20);

#[allow(dead_code)]
impl Select20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select20 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = frameworks_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .invalid(true)
            .child(FieldLabel::new().child("Framework"))
            .child(
                Select::new()
                    .items(items)
                    .default_value("gatsby")
                    .child(
                        SelectTrigger::new()
                            .child(SelectValue::new().placeholder("Pick a framework")),
                    )
                    .child(
                        SelectContent::new().children(FRAMEWORKS.iter().map(|framework| {
                            SelectItem::new()
                                .key(framework.value)
                                .value(framework.value)
                                .child(framework.label)
                        })),
                    ),
            )
            .child(
                FieldError::new()
                    .matching(ErrorMatch::Always)
                    .child("Gatsby is not available on the free plan. Pick another framework."),
            )
    }
}
