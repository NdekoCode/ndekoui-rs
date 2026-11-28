use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::badge::Badge;
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Plan {
    value: &'static str,
    label: &'static str,
    price: &'static str,
    is_popular: Option<bool>,
}

const PLANS: &[Plan] = &[
    Plan {
        value: "hobby",
        label: "Hobby",
        price: "$9/mo",
        is_popular: None,
    },
    Plan {
        value: "plus",
        label: "Plus",
        price: "$29/mo",
        is_popular: Some(true),
    },
    Plan {
        value: "team",
        label: "Team",
        price: "$49/mo",
        is_popular: None,
    },
    Plan {
        value: "enterprise",
        label: "Enterprise",
        price: "Custom",
        is_popular: None,
    },
];

const PLAN_LIST: &str = "gap-0 rounded-xl bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border hairline-divide-y divide-border";

const PLAN_ROW: &str = concat!(
    "relative flex items-center justify-between gap-2 px-4 py-3.5 hairline-ring ring-transparent first:rounded-t-xl last:rounded-b-xl transition-[box-shadow] duration-150 ",
    "has-data-checked:z-10 has-data-checked:border-transparent has-data-checked:shadow-[0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

/// Joined plan rows with prices and a popular badge.
#[component]
pub fn Radio15() -> Element {
    let id = use_id();
    let caption_id = format!("{id}-caption");
    rsx! {
        div { class: "flex w-full flex-col gap-3",
            span {
                id: "{caption_id}",
                class: "text-foreground text-[13px] leading-none font-medium",
                "Choose a plan"
            }
            RadioGroup {
                default_value: "plus",
                aria_labelledby: "{caption_id}",
                class: PLAN_LIST,
                {
                    PLANS
                        .iter()
                        .map(|plan| {
                            let item_id = format!("{id}-{}", plan.value);
                            let price_id = format!("{item_id}-price");
                            rsx! {
                                div { key: "{plan.value}", class: PLAN_ROW,
                                    div { class: "flex items-center gap-2",
                                        RadioGroupItem {
                                            value: "{plan.value}",
                                            id: "{item_id}",
                                            aria_describedby: "{price_id}",
                                            class: "after:absolute after:inset-0",
                                        }
                                        Label { r#for: "{item_id}",
                                            "{plan.label}"
                                            if plan.is_popular == Some(true) {
                                                Badge { "Popular" }
                                            }
                                        }
                                    }
                                    span { id: "{price_id}", class: "text-muted-foreground text-xs tabular-nums", "{plan.price}" }
                                }
                            }
                        })
                }
            }
        }
    }
}
