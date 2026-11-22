use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct CoreOption {
    value: &'static str,
    label: &'static str,
    disabled: Option<bool>,
}

const CORE_OPTIONS: &[CoreOption] = &[
    CoreOption {
        value: "2",
        label: "2 CPU",
        disabled: None,
    },
    CoreOption {
        value: "4",
        label: "4 CPU",
        disabled: None,
    },
    CoreOption {
        value: "6",
        label: "6 CPU",
        disabled: None,
    },
    CoreOption {
        value: "8",
        label: "8 CPU",
        disabled: None,
    },
    CoreOption {
        value: "12",
        label: "12 CPU",
        disabled: None,
    },
    CoreOption {
        value: "16",
        label: "16 CPU",
        disabled: Some(true),
    },
];

const CORE_TILE: &str = concat!(
    "relative flex cursor-pointer flex-col items-center rounded-lg bg-card px-2 py-3 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45 ",
    "has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25 ",
    "has-data-disabled:cursor-not-allowed has-data-disabled:opacity-50",
);

/// A grid of CPU sizes where the largest one is not available.
#[component]
pub fn Radio13() -> Element {
    let caption_id = use_id();
    rsx! {
        div { class: "flex w-full flex-col gap-3",
            span {
                id: "{caption_id}",
                class: "text-foreground text-[13px] leading-none font-medium",
                "CPU cores"
            }
            RadioGroup {
                default_value: "2",
                aria_labelledby: "{caption_id}",
                class: "grid-cols-3 gap-2",
                for option in CORE_OPTIONS.iter() {
                    label { key: "{option.value}", class: CORE_TILE,
                        RadioGroupItem {
                            value: "{option.value}",
                            disabled: option.disabled.unwrap_or_default(),
                            class: "sr-only",
                        }
                        span { class: "text-foreground text-[13px] leading-none font-medium tabular-nums",
                            "{option.label}"
                        }
                    }
                }
            }
        }
    }
}
