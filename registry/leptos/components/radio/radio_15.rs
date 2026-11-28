use leptos::prelude::*;
use ndekoui_leptos::use_id;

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

fn plan_of(plan: &'static Plan, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", plan.value);
    let price_id = format!("{item_id}-price");
    let value = plan.value;
    let text = plan.label;
    let shows_badge = plan.is_popular == Some(true);
    let badge = shows_badge.then(|| {
        view! { <Badge>"Popular"</Badge> }
    });
    view! {
        <div class=PLAN_ROW>
            <div class="flex items-center gap-2">
                <RadioGroupItem
                    value=value
                    id=item_id.clone()
                    attr:aria-describedby=price_id.clone()
                    class="after:absolute after:inset-0"
                />
                <Label attr:r#for=item_id.clone()>{text} {badge}</Label>
            </div>
            <span id=price_id.clone() class="text-muted-foreground text-xs tabular-nums">
                {plan.price}
            </span>
        </div>
    }
}

/// Joined plan rows with prices and a popular badge.
#[component]
pub fn Radio15() -> impl IntoView {
    let id = use_id();
    let caption_id = format!("{id}-caption");
    let plans = {
        let id = StoredValue::new(id.clone());
        move || {
            let plans = PLANS.iter().map(|entry| plan_of(entry, id.get_value()));
            plans.collect_view()
        }
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "Choose a plan"
            </span>
            <RadioGroup
                default_value="plus"
                attr:aria-labelledby=caption_id.clone()
                class=PLAN_LIST
            >
                {plans}
            </RadioGroup>
        </div>
    }
}
