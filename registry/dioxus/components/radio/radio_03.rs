use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct BillingOption {
    value: &'static str,
    label: &'static str,
}

const BILLING_OPTIONS: [BillingOption; 3] = [
    BillingOption {
        value: "monthly",
        label: "Monthly",
    },
    BillingOption {
        value: "quarterly",
        label: "Quarterly",
    },
    BillingOption {
        value: "yearly",
        label: "Yearly",
    },
];

/// A radio group and its labels dimmed because they cannot be changed.
#[component]
pub fn Radio03() -> Element {
    let id = use_id();
    rsx! {
        RadioGroup {
            default_value: "quarterly",
            disabled: true,
            aria_label: "Billing cycle",
            class: "group",
            {
                BILLING_OPTIONS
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
