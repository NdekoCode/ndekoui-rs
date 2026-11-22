use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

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

/// Small cards in a row for picking a server location.
#[component]
pub fn Radio14() -> Element {
    let id = use_id();
    let caption_id = format!("{id}-caption");
    rsx! {
        div { class: "flex flex-col gap-3",
            span {
                id: "{caption_id}",
                class: "text-foreground text-[13px] leading-none font-medium",
                "Server location"
            }
            RadioGroup {
                default_value: "usa",
                aria_labelledby: "{caption_id}",
                class: "flex flex-wrap gap-2",
                {
                    LOCATIONS
                        .iter()
                        .map(|location| {
                            let item_id = format!("{id}-{}", location.value);
                            rsx! {
                                div { key: "{location.value}", class: LOCATION_CHIP,
                                    RadioGroupItem {
                                        value: "{location.value}",
                                        id: "{item_id}",
                                        class: "after:absolute after:inset-0",
                                    }
                                    Label { r#for: "{item_id}", "{location.label}" }
                                }
                            }
                        })
                }
            }
        }
    }
}
