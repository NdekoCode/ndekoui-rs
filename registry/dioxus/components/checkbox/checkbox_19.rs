use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;

struct Day {
    value: &'static str,
    label: &'static str,
    default_checked: Option<bool>,
    disabled: Option<bool>,
}

const DAYS: &[Day] = &[
    Day {
        value: "monday",
        label: "Monday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "tuesday",
        label: "Tuesday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "wednesday",
        label: "Wednesday",
        default_checked: None,
        disabled: None,
    },
    Day {
        value: "thursday",
        label: "Thursday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "friday",
        label: "Friday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "saturday",
        label: "Saturday",
        default_checked: None,
        disabled: None,
    },
    Day {
        value: "sunday",
        label: "Sunday",
        default_checked: None,
        disabled: Some(true),
    },
];

const DAY_CHIP: &str = concat!(
    "relative flex size-8 cursor-pointer items-center justify-center rounded-full bg-card text-[13px] font-medium text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/15 ",
    "transition-[background-color,color,box-shadow] duration-150 ",
    "has-data-checked:bg-primary has-data-checked:text-primary-foreground has-data-checked:ring-(--ring-color) ",
    "[--ring-color:color-mix(in_oklab,black_15%,var(--primary))] dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))] ",
    "has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25 ",
    "has-data-disabled:cursor-not-allowed has-data-disabled:opacity-50",
);

/// Round day chips that fill with the primary when picked.
#[component]
pub fn Checkbox19() -> Element {
    let id = use_id();
    rsx! {
        fieldset { class: "space-y-3",
            legend { class: "text-foreground text-[13px] leading-none font-medium", "Days of the week" }
            div { class: "flex gap-1.5",
                {
                    DAYS.iter()
                        .map(|day| {
                            let item_id = format!("{id}-{}", day.value);
                            let initial = day
                                .label
                                .chars()
                                .next()
                                .map(String::from)
                                .unwrap_or_default();
                            rsx! {
                                label { key: "{day.value}", class: DAY_CHIP,
                                    Checkbox {
                                        id: "{item_id}",
                                        value: "{day.value}",
                                        default_checked: day.default_checked.unwrap_or_default(),
                                        disabled: day.disabled.unwrap_or_default(),
                                        class: "sr-only",
                                    }
                                    span { aria_hidden: "true", "{initial}" }
                                    span { class: "sr-only", "{day.label}" }
                                }
                            }
                        })
                }
            }
        }
    }
}
