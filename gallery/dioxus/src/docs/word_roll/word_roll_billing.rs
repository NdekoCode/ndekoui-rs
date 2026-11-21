//! The billing period switch of ndekoui's Word Roll page, as
//! `app/docs/word-roll/word-roll-billing.tsx` draws it: a plan whose monthly
//! figure and billing note roll as the period changes.

use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

const MONTHLY: &str = "monthly";

const YEARLY: &str = "yearly";

/// The billing periods, in the order the note follows.
const BILLINGS: [&str; 2] = [MONTHLY, YEARLY];

/// What the plan costs each month over a billing period, and how it is
/// billed.
struct BillingPlan {
    monthly_figure: u32,
    note: &'static str,
}

const MONTHLY_PLAN: BillingPlan = BillingPlan {
    monthly_figure: 16,
    note: "Billed every month",
};

const YEARLY_PLAN: BillingPlan = BillingPlan {
    monthly_figure: 12,
    note: "Billed $144 once a year",
};

/// Whole dollars, as `{ style: 'currency', currency: 'USD',
/// maximumFractionDigits: 0 }`.
const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn is_billing(value: &str) -> bool {
    BILLINGS.contains(&value)
}

fn plan_of(billing: &str) -> &'static BillingPlan {
    if billing == YEARLY {
        return &YEARLY_PLAN;
    }
    &MONTHLY_PLAN
}

/// The billing period's place in `BILLINGS`, as `indexOf` gives it.
fn billing_order_of(billing: &str) -> f64 {
    let mut order = 0.0;
    for known in BILLINGS {
        if known == billing {
            return order;
        }
        order += 1.0;
    }
    -1.0
}

#[component]
pub fn WordRollBilling() -> Element {
    let mut billing = use_signal(|| MONTHLY.to_string());
    let current = billing();
    let plan = plan_of(&current);
    let monthly_figure = f64::from(plan.monthly_figure);
    let billing_order = billing_order_of(&current);

    let select_billing = move |next_billing: String| {
        let is_known = is_billing(&next_billing);
        if is_known {
            billing.set(next_billing);
        }
    };

    rsx! {
        div { class: "bg-card hairline-ring ring-border flex w-full max-w-xs flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-center justify-between gap-3",
                span { class: "text-foreground text-sm font-medium", "Studio plan" }
                Tabs { value: current, on_value_change: select_billing,
                    TabsList {
                        variant: TabsListVariant::Segmented,
                        aria_label: "Billing period",
                        TabsTab { value: MONTHLY, "Monthly" }
                        TabsTab { value: YEARLY, "Yearly" }
                    }
                }
            }
            div { "aria-live": "polite", class: "flex flex-col gap-1",
                p { class: "flex items-baseline gap-1.5",
                    MotionNumber {
                        value: monthly_figure,
                        format: PRICE_FORMAT,
                        class: "text-foreground text-4xl font-semibold",
                    }
                    span { class: "text-muted-foreground text-[13px]", "per month" }
                }
                WordRoll {
                    text: plan.note,
                    value: billing_order,
                    class: "text-muted-foreground text-xs",
                }
            }
        }
    }
}
