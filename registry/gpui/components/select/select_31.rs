use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Region {
    value: &'static str,
    label: &'static str,
}

const REGIONS: [Region; 4] = [
    Region {
        value: "us-east",
        label: "US East (Virginia)",
    },
    Region {
        value: "eu-central",
        label: "Europe (Frankfurt)",
    },
    Region {
        value: "af-south",
        label: "Africa (Cape Town)",
    },
    Region {
        value: "ap-southeast",
        label: "Asia Pacific (Singapore)",
    },
];

fn region_item_label(row: &Region) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn regions_item_labels() -> Vec<ItemLabel> {
    REGIONS.iter().map(region_item_label).collect()
}

pub struct Select31 {
    key: Key,
}

component!(Select31);
ndekoui_gpui::default_new!(Select31);

#[allow(dead_code)]
impl Select31 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select31 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = regions_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Region"))
            .child(
                Select::new()
                    .items(items)
                    .default_value("eu-central")
                    .child(
                        SelectTrigger::new().child(SelectValue::new().placeholder("Pick a region")),
                    )
                    .child(SelectContent::new().children(REGIONS.iter().map(|region| {
                        SelectItem::new()
                            .key(region.value)
                            .value(region.value)
                            .child(region.label)
                    }))),
            )
    }
}
