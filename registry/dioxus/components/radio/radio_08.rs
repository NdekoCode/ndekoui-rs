use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Plan {
    value: &'static str,
    label: &'static str,
    note: &'static str,
    description: &'static str,
}

const PLANS: [Plan; 2] = [
    Plan {
        value: "starter",
        label: "Starter",
        note: "Free",
        description: "Three projects and help from the community.",
    },
    Plan {
        value: "pro",
        label: "Pro",
        note: "$12 per seat",
        description: "Unlimited projects and priority support.",
    },
];

const CHOICE_CARD: &str = concat!(
    "relative flex w-full items-start gap-2 rounded-xl bg-card p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

/// Two plan cards where the picked one takes a primary hairline.
#[component]
pub fn Radio08() -> Element {
    let id = use_id();
    rsx! {
        RadioGroup {
            default_value: "starter",
            aria_label: "Plan",
            class: "w-full gap-2",
            {
                PLANS
                    .iter()
                    .map(|plan| {
                        let item_id = format!("{id}-{}", plan.value);
                        let description_id = format!("{item_id}-description");
                        rsx! {
                            div { key: "{plan.value}", class: CHOICE_CARD,
                                RadioGroupItem {
                                    value: "{plan.value}",
                                    id: "{item_id}",
                                    aria_describedby: "{description_id}",
                                    class: "order-1 after:absolute after:inset-0",
                                }
                                div { class: "grid grow gap-1.5",
                                    Label { r#for: "{item_id}",
                                        "{plan.label}"
                                        {" "}
                                        span { class: "text-muted-foreground text-xs leading-[inherit] font-normal",
                                            "("
                                            "{plan.note}"
                                            ")"
                                        }
                                    }
                                    p { id: "{description_id}", class: "text-muted-foreground text-xs", "{plan.description}" }
                                }
                            }
                        }
                    })
            }
        }
    }
}
