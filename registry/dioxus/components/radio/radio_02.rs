use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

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

/// A radio group whose picked option takes the info hue.
#[component]
pub fn Radio02() -> Element {
    let id = use_id();
    rsx! {
        RadioGroup {
            default_value: "comfortable",
            aria_label: "Row density",
            class: "[--primary:var(--info)] [--ring:var(--info)]",
            {
                DENSITY_OPTIONS
                    .iter()
                    .map(|option| {
                        let item_id = format!("{id}-{}", option.value);
                        rsx! {
                            div { key: "{option.value}", class: "flex items-center gap-2",
                                RadioGroupItem { value: "{option.value}", id: "{item_id}" }
                                Label { r#for: "{item_id}", "{option.label}" }
                            }
                        }
                    })
            }
        }
    }
}
