use leptos::prelude::*;
use ndekoui_leptos::use_id;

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

fn plan_of(plan: &'static Plan, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", plan.value);
    let description_id = format!("{item_id}-description");
    let value = plan.value;
    let text = plan.label;
    let text_2 = plan.note;
    view! {
        <div class="flex items-start gap-2">
            <RadioGroupItem
                value=value
                id=item_id.clone()
                attr:aria-describedby=description_id.clone()
            />
            <div class="grid grow gap-1.5">
                <Label attr:r#for=item_id.clone()>
                    {text}
                    {" "}
                    <span class="text-muted-foreground text-xs leading-[inherit] font-normal">
                        "("
                        {text_2}
                        ")"
                    </span>
                </Label>
                <p id=description_id.clone() class="text-muted-foreground text-xs">
                    {plan.description}
                </p>
            </div>
        </div>
    }
}

/// Each option has a quiet sublabel and a line of help.
#[component]
pub fn Radio04() -> impl IntoView {
    let id = use_id();
    let plans = {
        let id = id.clone();
        move || {
            let plans = PLANS.iter().map(|entry| plan_of(entry, id.clone()));
            plans.collect_view()
        }
    };
    view! {
        <RadioGroup default_value="starter" attr:aria-label="Plan" class="gap-6">
            {plans}
        </RadioGroup>
    }
}
