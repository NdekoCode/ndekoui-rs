pub mod billing_model;
pub mod data;
pub mod save_button;
pub mod spend_cap;
pub mod usage_meters;

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::motion_number::MotionNumber;

use self::billing_model::{
    MONEY_FORMAT, MONEY_LOCALE, SpendCap, days_label_of, format_whole_money, on_demand_total,
};
use self::data::{INITIAL_CAP, PLAN};
use self::spend_cap::SpendCapCard;
use self::usage_meters::UsageMeters;

const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

/// What the next invoice adds on top of the plan: everything spent, or the
/// cap when it is lower.
fn charged_on_demand_of(cap: SpendCap, spent: f64) -> f64 {
    if !cap.is_capped {
        return spent;
    }
    spent.min(cap.amount)
}

/// A usage and billing page: the next invoice, the meters of the month,
/// and a spending cap that changes the invoice as it is saved.
#[component]
pub fn Billing01() -> impl IntoView {
    let cap = RwSignal::new(INITIAL_CAP);
    let spent = on_demand_total();
    let charged_on_demand = Signal::derive(move || charged_on_demand_of(cap.get(), spent));
    let estimate = Signal::derive(move || PLAN.monthly_price + charged_on_demand.get());
    let plan_price = format_whole_money(PLAN.monthly_price);
    let resets_in = days_label_of(PLAN.resets_in_days);
    let invoice_line = format!("Next invoice, {}", PLAN.renews_on);
    let plan_line = format!("{} {plan_price}, on demand ", PLAN.name);
    let resets_line = format!("Usage resets in {resets_in} · Illustrative figures");
    let invoice_class = cn(&[
        CARD_SURFACE,
        "flex flex-wrap items-end justify-between gap-x-6 gap-y-3 p-4 sm:p-5",
    ]);
    let usage_class = cn(&[CARD_SURFACE, "flex flex-col gap-5 p-4 sm:p-5"]);
    let spending_class = cn(&[CARD_SURFACE, "p-4 sm:p-5"]);
    let change_cap = Callback::new(move |next_cap: SpendCap| cap.set(next_cap));
    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <div class="mx-auto flex w-full max-w-3xl flex-col gap-4 px-4 py-6 md:px-6 md:py-10">
                <header class="flex flex-col gap-1">
                    <p class="text-muted-foreground text-xs">{PLAN.workspace}</p>
                    <h1 class="text-lg font-semibold text-balance">"Usage and billing"</h1>
                </header>
                <section aria-label="Next invoice" class=invoice_class>
                    <div class="flex flex-col gap-1">
                        <p class="text-muted-foreground text-xs">{invoice_line}</p>
                        <MotionNumber
                            value=estimate
                            locale=MONEY_LOCALE
                            format=MONEY_FORMAT
                            class="text-2xl leading-8 font-semibold"
                        />
                        <p class="text-muted-foreground text-xs tabular-nums">
                            {plan_line}
                            <MotionNumber
                                value=charged_on_demand
                                locale=MONEY_LOCALE
                                format=MONEY_FORMAT
                            />
                        </p>
                    </div>
                    <p class="text-muted-foreground text-xs">{resets_line}</p>
                </section>
                <section aria-labelledby="billing-01-usage" class=usage_class>
                    <h2 id="billing-01-usage" class="text-sm font-medium">
                        "This month"
                    </h2>
                    <UsageMeters />
                </section>
                <section aria-label="On-demand spending" class=spending_class>
                    <SpendCapCard cap=cap spent=spent on_cap_change=change_cap />
                </section>
            </div>
        </div>
    }
}
