use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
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

pub struct Select28 {
    key: Key,
}

component!(Select28);
ndekoui_gpui::default_new!(Select28);

#[allow(dead_code)]
impl Select28 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select28 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = frameworks_item_labels();
        Field::new()
            .look(Look::new().relative().w_full().max_w_80())
            .child(
                FieldLabel::new()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .absolute()
                            .left_1p5()
                            .top_0()
                            .z(10)
                            .translate_y(relative(-0.5))
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Framework"),
            )
            .child(
                Select::new()
                    .items(items)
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
    }
}
