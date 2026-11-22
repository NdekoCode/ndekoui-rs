use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Location {
    value: &'static str,
    label: &'static str,
}

const LOCATIONS: [Location; 3] = [
    Location {
        value: "usa",
        label: "USA",
    },
    Location {
        value: "uk",
        label: "UK",
    },
    Location {
        value: "france",
        label: "France",
    },
];

const LOCATION_CHIP: &str = concat!(
    "relative flex items-center gap-2 rounded-lg bg-card p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

fn location_of(location: &'static Location, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", location.value);
    let value = location.value;
    let text = location.label;
    view! {
        <div class=LOCATION_CHIP>
            <RadioGroupItem value=value id=item_id.clone() class="after:absolute after:inset-0" />
            <Label attr:r#for=item_id.clone()>{text}</Label>
        </div>
    }
}

/// Small cards in a row for picking a server location.
#[component]
pub fn Radio14() -> impl IntoView {
    let id = use_id();
    let caption_id = format!("{id}-caption");
    let locations = {
        let id = id.clone();
        move || {
            let locations = LOCATIONS.iter().map(|entry| location_of(entry, id.clone()));
            locations.collect_view()
        }
    };
    view! {
        <div class="flex flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "Server location"
            </span>
            <RadioGroup
                default_value="usa"
                attr:aria-labelledby=caption_id.clone()
                class="flex flex-wrap gap-2"
            >
                {locations}
            </RadioGroup>
        </div>
    }
}
