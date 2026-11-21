//! The price with a plan switch of ndekoui's Motion Number page, as
//! `app/docs/motion-number/motion-number-price.tsx` draws it: a plan price
//! that rolls between a monthly and a yearly figure.

use leptos::prelude::*;
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

const MONTHLY: &str = "monthly";

const YEARLY: &str = "yearly";

/// What the plan costs over a billing period, and a line about it.
struct BillingPlan {
    price: u32,
    period: &'static str,
    note: &'static str,
}

const MONTHLY_PLAN: BillingPlan = BillingPlan {
    price: 24,
    period: "per month",
    note: "Cancel at the end of any month",
};

const YEARLY_PLAN: BillingPlan = BillingPlan {
    price: 240,
    period: "per year",
    note: "Two months free compared with monthly billing",
};

/// Whole dollars, as `{ style: 'currency', currency: 'USD',
/// maximumFractionDigits: 0 }`.
const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn is_billing(value: &str) -> bool {
    let is_monthly = value == MONTHLY;
    let is_yearly = value == YEARLY;
    is_monthly || is_yearly
}

fn plan_of(billing: &str) -> &'static BillingPlan {
    if billing == YEARLY {
        return &YEARLY_PLAN;
    }
    &MONTHLY_PLAN
}

#[component]
pub fn MotionNumberPrice() -> impl IntoView {
    let billing = RwSignal::new(MONTHLY.to_string());
    let chosen = Signal::derive(move || Some(billing.get()));
    let price = Signal::derive(move || {
        let current = billing.get();
        let plan = plan_of(&current);
        f64::from(plan.price)
    });
    let period = move || {
        let current = billing.get();
        let plan = plan_of(&current);
        plan.period
    };
    let note = move || {
        let current = billing.get();
        let plan = plan_of(&current);
        plan.note
    };
    let select_billing = Callback::new(move |next_billing: String| {
        let is_known = is_billing(&next_billing);
        if is_known {
            billing.set(next_billing);
        }
    });

    view! {
        <div class="bg-card hairline-ring ring-border flex w-full max-w-xs flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex items-center justify-between gap-3">
                <span class="text-foreground text-sm font-medium">"Team plan"</span>
                <Tabs value=chosen on_value_change=select_billing>
                    <TabsList variant=TabsListVariant::Segmented attr:aria-label="Billing period">
                        <TabsTab value=MONTHLY>"Monthly"</TabsTab>
                        <TabsTab value=YEARLY>"Yearly"</TabsTab>
                    </TabsList>
                </Tabs>
            </div>
            <div class="flex flex-col gap-1">
                <div class="flex items-baseline gap-1.5">
                    <MotionNumber
                        value=price
                        format=PRICE_FORMAT
                        class="text-foreground text-4xl font-semibold"
                    />
                    <span class="text-muted-foreground text-[13px]">{period}</span>
                </div>
                <p class="text-muted-foreground text-xs">{note}</p>
            </div>
        </div>
    }
}
