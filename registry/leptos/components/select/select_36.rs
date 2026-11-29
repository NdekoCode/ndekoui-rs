use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Plan {
    value: &'static str,
    label: &'static str,
    description: &'static str,
}

const PLANS: [Plan; 3] = [
    Plan {
        value: "starter",
        label: "Starter",
        description: "For one person trying things out",
    },
    Plan {
        value: "pro",
        label: "Pro",
        description: "For freelancers and small studios",
    },
    Plan {
        value: "team",
        label: "Team",
        description: "For teams that share projects",
    },
];

/// The label the trigger shows for one row's value.
fn plan_item_label(row: &Plan) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `PLANS`.
fn plans_item_labels() -> Vec<ItemLabel> {
    PLANS.iter().map(plan_item_label).collect()
}

fn plan_of(plan: &'static Plan) -> impl IntoView + use<> {
    let value = plan.value;
    let label = plan.label;
    let text = plan.label;
    let text_2 = plan.description;
    view! {
        <SelectItem value=value label=label class="h-auto py-1.5">
            <span class="flex min-w-0 flex-col gap-0.5">
                <span class="truncate">{text}</span>
                <span class="text-muted-foreground truncate text-xs">{text_2}</span>
            </span>
        </SelectItem>
    }
}

/// Each plan has a line of detail in the list; the trigger keeps the name.
#[component]
pub fn Select36() -> impl IntoView {
    let plans = move || {
        let plans = PLANS.iter().map(plan_of);
        plans.collect_view()
    };
    let items = plans_item_labels();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Plan"</FieldLabel>
            <Select items=items default_value="pro">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a plan" />
                </SelectTrigger>
                <SelectContent>{plans}</SelectContent>
            </Select>
        </Field>
    }
}
