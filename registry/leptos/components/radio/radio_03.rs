use leptos::prelude::*;
use ndekoui_leptos::use_id;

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

fn option_of(option: &'static BillingOption, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", option.value);
    let value = option.value;
    let text = option.label;
    view! {
        <div class="flex items-center gap-2">
            <RadioGroupItem value=value id=item_id.clone() />
            <Label attr:r#for=item_id.clone()>{text}</Label>
        </div>
    }
}

/// A radio group and its labels dimmed because they cannot be changed.
#[component]
pub fn Radio03() -> impl IntoView {
    let id = use_id();
    let billing_options = {
        let id = id.clone();
        move || {
            let billing_options = BILLING_OPTIONS
                .iter()
                .map(|entry| option_of(entry, id.clone()));
            billing_options.collect_view()
        }
    };
    view! {
        <RadioGroup
            default_value="quarterly"
            disabled=true
            attr:aria-label="Billing cycle"
            class="group"
        >
            {billing_options}
        </RadioGroup>
    }
}
