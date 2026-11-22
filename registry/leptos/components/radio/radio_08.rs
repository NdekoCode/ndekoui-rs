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

fn plan_of(plan: &'static Plan, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", plan.value);
    let description_id = format!("{item_id}-description");
    let value = plan.value;
    let text = plan.label;
    let text_2 = plan.note;
    view! {
        <div class=CHOICE_CARD>
            <RadioGroupItem
                value=value
                id=item_id.clone()
                attr:aria-describedby=description_id.clone()
                class="order-1 after:absolute after:inset-0"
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

/// Two plan cards where the picked one takes a primary hairline.
#[component]
pub fn Radio08() -> impl IntoView {
    let id = use_id();
    let plans = {
        let id = id.clone();
        move || {
            let plans = PLANS.iter().map(|entry| plan_of(entry, id.clone()));
            plans.collect_view()
        }
    };
    view! {
        <RadioGroup default_value="starter" attr:aria-label="Plan" class="w-full gap-2">
            {plans}
        </RadioGroup>
    }
}
