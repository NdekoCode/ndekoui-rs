use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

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

/// The label the trigger shows for one row's value.
fn region_item_label(row: &Region) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `REGIONS`.
fn regions_item_labels() -> Vec<ItemLabel> {
    REGIONS.iter().map(region_item_label).collect()
}

fn region_of(region: &'static Region) -> impl IntoView + use<> {
    let value = region.value;
    let text = region.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

/// The picked row ends with the selected mark.
#[component]
pub fn Select31() -> impl IntoView {
    let regions = move || {
        let regions = REGIONS.iter().map(region_of);
        regions.collect_view()
    };
    let items = regions_item_labels();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Region"</FieldLabel>
            <Select items=items default_value="eu-central">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a region" />
                </SelectTrigger>
                <SelectContent>{regions}</SelectContent>
            </Select>
        </Field>
    }
}
