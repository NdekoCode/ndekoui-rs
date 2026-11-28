use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, RefreshCcwIcon};
use ndekoui_leptos::use_id;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Plan {
    value: &'static str,
    label: &'static str,
    price: &'static str,
}

const PLANS: [Plan; 3] = [
    Plan {
        value: "essential",
        label: "Essential",
        price: "$4 per member, monthly",
    },
    Plan {
        value: "standard",
        label: "Standard",
        price: "$19 per member, monthly",
    },
    Plan {
        value: "enterprise",
        label: "Enterprise",
        price: "$32 per member, monthly",
    },
];

const FEATURES: [&str; 6] = [
    "Unlimited projects",
    "Exports without a watermark",
    "Unlimited members and free viewers",
    "Unlimited file uploads",
    "Refund within 7 days",
    "Advanced permissions",
];

const ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const PLAN_CARD: &str = concat!(
    "relative flex w-full items-center gap-3 rounded-lg bg-card px-3.5 py-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

fn plan_of(plan: &'static Plan, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", plan.value);
    let description_id = format!("{item_id}-description");
    let value = plan.value;
    let text = plan.label;
    view! {
        <div class=PLAN_CARD>
            <RadioGroupItem
                value=value
                id=item_id.clone()
                attr:aria-describedby=description_id.clone()
                class="order-1 after:absolute after:inset-0"
            />
            <div class="grid grow gap-1.5">
                <Label attr:r#for=item_id.clone()>{text}</Label>
                <p id=description_id.clone() class="text-muted-foreground text-xs tabular-nums">
                    {plan.price}
                </p>
            </div>
        </div>
    }
}

fn feature_of(feature: &'static str) -> impl IntoView + use<> {
    view! {
        <li class="flex gap-2">
            <CheckIcon class="text-primary-ink mt-0.5 size-4 shrink-0" />
            {feature}
        </li>
    }
}

/// Plans as choice cards, with what every paid plan includes.
#[component]
pub fn Dialog18() -> impl IntoView {
    let id = use_id();
    let plans = {
        let id = StoredValue::new(id.clone());
        move || {
            let plans = PLANS.iter().map(|entry| plan_of(entry, id.get_value()));
            plans.collect_view()
        }
    };
    let features = move || {
        let features = FEATURES.into_iter().map(feature_of);
        features.collect_view()
    };
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let class_2 = StoredValue::new(cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Lg,
    )]));
    let class_3 = StoredValue::new(cn(&[&button_variants(
        ButtonVariant::Default,
        ButtonSize::Lg,
    )]));
    view! {
        <Dialog>
            <DialogTrigger class=class>"Change plan"</DialogTrigger>
            <DialogContent class="max-w-md">
                <div class="flex flex-col gap-4">
                    <span aria-hidden="true" class=ICON_TILE>
                        <RefreshCcwIcon class="size-5" />
                    </span>
                    <DialogHeader>
                        <DialogTitle>"Change your plan"</DialogTitle>
                        <DialogDescription>
                            "The new price applies from your next invoice."
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <form class="flex flex-col gap-5">
                    <RadioGroup default_value="standard" attr:aria-label="Plan" class="gap-2">
                        {plans}
                    </RadioGroup>
                    <div class="flex flex-col gap-3">
                        <p class="text-foreground text-[13px] font-medium">
                            "Every paid plan includes:"
                        </p>
                        <ul class="text-muted-foreground flex flex-col gap-2 text-[13px]">
                            {features}
                        </ul>
                    </div>
                    <DialogFooter>
                        <DialogClose class=class_2.get_value()>"Cancel"</DialogClose>
                        <DialogClose class=class_3.get_value()>"Change plan"</DialogClose>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    }
}
