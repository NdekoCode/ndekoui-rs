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
        note: "3 projects",
        description: "For one person trying things out.",
    },
    Plan {
        value: "team",
        label: "Team",
        note: "Unlimited projects",
        description: "Shared boards, guests and roles for a whole team.",
    },
];

/// Each option has a quiet sublabel and a line of help.
#[component]
pub fn Radio04() -> Element {
    let id = use_id();
    rsx! {
        RadioGroup { default_value: "starter", aria_label: "Plan", class: "gap-6",
            {
                PLANS
                    .iter()
                    .map(|plan| {
                        let item_id = format!("{id}-{}", plan.value);
                        let description_id = format!("{item_id}-description");
                        rsx! {
                            div { key: "{plan.value}", class: "flex items-start gap-2",
                                RadioGroupItem {
                                    value: "{plan.value}",
                                    id: "{item_id}",
                                    aria_describedby: "{description_id}",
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
