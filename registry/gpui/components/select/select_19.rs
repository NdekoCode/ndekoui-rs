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

pub struct Select19 {
    key: Key,
}

component!(Select19);
ndekoui_gpui::default_new!(Select19);

#[allow(dead_code)]
impl Select19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select19 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = frameworks_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Framework"))
            .child(
                Select::new()
                    .items(items)
                    .default_value("react")
                    .child(
                        SelectTrigger::new()
                            .look(
                                Look::new()
                                    .ring_color(theme().primary.opacity(0.4))
                                    .focus_visible(|look| {
                                        look.border_color(theme().primary.opacity(0.6))
                                            .ring_color(theme().primary.opacity(0.25))
                                    })
                                    .when_data("popup-open", |look| {
                                        look.border_color(theme().primary.opacity(0.6))
                                    })
                                    .dark(|look| {
                                        look.ring_color(theme().primary.opacity(0.45))
                                            .focus_visible(|look| {
                                                look.border_color(theme().primary.opacity(0.6))
                                            })
                                    }),
                            )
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
