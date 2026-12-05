pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};
use crate::components::ui::wash::Wash;

use self::data::{BillingPeriod, DEFAULT_PERIOD, PLANS, Plan, SECTION};

const MONTHS_PER_YEAR: i32 = 12;

fn period_order_entry_of(billing_period: BillingPeriod) -> i32 {
    match billing_period {
        BillingPeriod::Monthly => 0,
        BillingPeriod::Yearly => 1,
    }
}

const PLAN_SURFACE: &str = "bg-card hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

fn is_billing_period(value: BillingPeriod) -> bool {
    let is_monthly = value == BillingPeriod::Monthly;
    let is_yearly = value == BillingPeriod::Yearly;
    is_monthly || is_yearly
}

fn format_price(amount: i32) -> String {
    price_formatter(f64::from(amount))
}

fn monthly_figure_of(plan: &'static Plan, period: BillingPeriod) -> f64 {
    if period == BillingPeriod::Yearly {
        return f64::from(plan.yearly_price) / f64::from(MONTHS_PER_YEAR);
    }
    f64::from(plan.monthly_price)
}

fn billing_note_of(plan: &'static Plan, period: BillingPeriod) -> String {
    if period == BillingPeriod::Yearly {
        let total = format_price(plan.yearly_price);
        return format!("Billed {total} once a year");
    }
    "Billed every month".to_string()
}

fn surface_of(plan: &'static Plan) -> &'static str {
    if plan.is_featured {
        return "surface-brand";
    }
    PLAN_SURFACE
}

fn action_variant_of(plan: &'static Plan) -> ButtonVariant {
    if plan.is_featured {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

impl PartialEq for Plan {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn price_formatter(value: f64) -> String {
    let options = PRICE_FORMAT;
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn billing_period_from_text(text: &str) -> Option<BillingPeriod> {
    match text {
        "monthly" => Some(BillingPeriod::Monthly),
        "yearly" => Some(BillingPeriod::Yearly),
        _ => None,
    }
}

fn billing_period_text(billing_period: BillingPeriod) -> &'static str {
    match billing_period {
        BillingPeriod::Monthly => "monthly",
        BillingPeriod::Yearly => "yearly",
    }
}

#[component]
fn PlanCard(plan: &'static Plan, period: BillingPeriod) -> Element {
    let figure = monthly_figure_of(plan, period);
    let note = billing_note_of(plan, period);
    let period_order = period_order_entry_of(period);
    let surface = surface_of(plan);
    let action_variant = action_variant_of(plan);
    let class = cn(&[
        "relative isolate flex flex-col gap-6 rounded-xl p-6 sm:p-7",
        surface,
    ]);
    let period_order_value = f64::from(period_order);
    rsx! {
        article { class,
            if plan.is_featured {
                Wash {
                }
            }
            div { class: "flex flex-col gap-1.5",
                div { class: "flex items-center justify-between gap-3",
                    h3 { class: "text-sm font-medium", "{plan.name}" }
                    if let Some(tag) = plan.tag {
                        Chip { "{tag}" }
                    }
                }
                p { class: "text-muted-foreground text-[13px]", "{plan.description}" }
            }
            div { aria_live: "polite", class: "flex flex-col gap-1",
                p { class: "flex items-baseline gap-1.5",
                    MotionNumber {
                        value: figure,
                        format: PRICE_FORMAT,
                        class: "text-4xl font-semibold",
                    }
                    span { class: "text-muted-foreground text-[13px]", "per month" }
                }
                p { class: "text-muted-foreground text-xs tabular-nums",
                    WordRoll { text: "{note}", value: period_order_value }
                }
            }
            Button { size: ButtonSize::Lg, variant: action_variant, href: "#", "{plan.action}" }
            ul { class: "flex flex-col gap-2.5 text-[13px]",
                for feature in plan.features.iter().copied() {
                    li { key: "{feature}", class: "flex items-center gap-2.5",
                        span {
                            aria_hidden: "true",
                            class: "bg-foreground/25 size-1 shrink-0 rounded-full",
                        }
                        "{feature}"
                    }
                }
            }
        }
    }
}

/// A monthly and yearly segmented switch whose thumb travels while the digits
/// of both prices roll to their new value, over two plans with example prices.
#[component]
pub fn Pricing01() -> Element {
    let mut period: Signal<BillingPeriod> = use_signal(|| DEFAULT_PERIOD);
    let value = billing_period_text(period());
    let change_period = move |value: String| {
        if let Some(value) = billing_period_from_text(&value)
            && is_billing_period(value)
        {
            period.set(value);
        }
    };
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-4xl flex-col gap-10",
                div { class: "grid gap-6 md:grid-cols-[minmax(0,1fr)_auto] md:items-end",
                    div { class: "flex flex-col gap-3",
                        h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground max-w-lg text-base text-pretty",
                            "{SECTION.description}"
                        }
                    }
                    div { class: "flex items-center gap-3",
                        Tabs { value: "{value}", on_value_change: change_period,
                            TabsList {
                                variant: TabsListVariant::Segmented,
                                aria_label: "Billing period",
                                TabsTab { value: "monthly", "Monthly" }
                                TabsTab { value: "yearly", "Yearly" }
                            }
                        }
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground",
                            "{SECTION.yearly_note}"
                        }
                    }
                }
                div { class: "grid gap-4 md:grid-cols-2",
                    for plan in PLANS.iter() {
                        PlanCard { key: "{plan.id}", plan, period: period() }
                    }
                }
                p { class: "text-muted-foreground text-xs", "{SECTION.footnote}" }
            }
        }
    }
}
