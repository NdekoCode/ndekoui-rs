pub mod data;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{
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

fn feature_of(feature: &'static str) -> impl IntoView + use<> {
    view! {
        <li class="flex items-center gap-2.5">
            <span aria-hidden="true" class="bg-foreground/25 size-1 shrink-0 rounded-full" />
            {feature}
        </li>
    }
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

fn plan_of(plan: &'static Plan, period: RwSignal<BillingPeriod>) -> impl IntoView + use<> {
    let period_2 = Signal::derive(move || period.get());
    view! { <PlanCard plan=plan period=period_2 /> }
}

#[component]
fn PlanCard(plan: &'static Plan, period: Signal<BillingPeriod>) -> impl IntoView {
    let figure = move || monthly_figure_of(plan, period.get());
    let note = move || billing_note_of(plan, period.get());
    let period_order = move || period_order_entry_of(period.get());
    let surface = surface_of(plan);
    let action_variant = action_variant_of(plan);
    let features = plan.features.iter().copied().map(feature_of);
    let features = features.collect_view();
    let class = cn(&[
        "relative isolate flex flex-col gap-6 rounded-xl p-6 sm:p-7",
        surface,
    ]);
    let shows_wash = plan.is_featured;
    let wash = shows_wash.then(|| {
        view! { <Wash /> }
    });
    let tag = plan.tag.map(|tag| {
        view! { <Chip>{tag}</Chip> }
    });
    let figure_value = Signal::derive(figure);
    let text = Signal::derive(note);
    let period_order_value = Signal::derive(move || f64::from(period_order()));
    let text_2 = plan.action;
    view! {
        <article class=class>
            {wash}
            <div class="flex flex-col gap-1.5">
                <div class="flex items-center justify-between gap-3">
                    <h3 class="text-sm font-medium">{plan.name}</h3>
                    {tag}
                </div>
                <p class="text-muted-foreground text-[13px]">{plan.description}</p>
            </div>
            <div aria-live="polite" class="flex flex-col gap-1">
                <p class="flex items-baseline gap-1.5">
                    <MotionNumber
                        value=figure_value
                        format=PRICE_FORMAT
                        class="text-4xl font-semibold"
                    />
                    <span class="text-muted-foreground text-[13px]">"per month"</span>
                </p>
                <p class="text-muted-foreground text-xs tabular-nums">
                    <WordRoll text=text value=period_order_value />
                </p>
            </div>
            <Button size=ButtonSize::Lg variant=action_variant href="#">{text_2}</Button>
            <ul class="flex flex-col gap-2.5 text-[13px]">{features}</ul>
        </article>
    }
}

/// A monthly and yearly segmented switch whose thumb travels while the digits
/// of both prices roll to their new value, over two plans with example prices.
#[component]
pub fn Pricing01() -> impl IntoView {
    let period: RwSignal<BillingPeriod> = RwSignal::new(DEFAULT_PERIOD);
    let plans = PLANS.iter().map(|entry| plan_of(entry, period));
    let plans = plans.collect_view();
    let value = Signal::derive(move || billing_period_text(period.get()).to_string());
    let change_period = move |value: String| {
        if let Some(value) = billing_period_from_text(&value)
            && is_billing_period(value)
        {
            period.set(value);
        }
    };
    view! {
        <section class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-4xl flex-col gap-10">
                <div class="grid gap-6 md:grid-cols-[minmax(0,1fr)_auto] md:items-end">
                    <div class="flex flex-col gap-3">
                        <h2 class="text-2xl font-semibold text-balance sm:text-3xl">
                            {SECTION.title}
                        </h2>
                        <p class="text-muted-foreground max-w-lg text-base text-pretty">
                            {SECTION.description}
                        </p>
                    </div>
                    <div class="flex items-center gap-3">
                        <Tabs value=value on_value_change=change_period>
                            <TabsList
                                variant=TabsListVariant::Segmented
                                attr:aria-label="Billing period"
                            >
                                <TabsTab value="monthly">"Monthly"</TabsTab>
                                <TabsTab value="yearly">"Yearly"</TabsTab>
                            </TabsList>
                        </Tabs>
                        <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                            {SECTION.yearly_note}
                        </Badge>
                    </div>
                </div>
                <div class="grid gap-4 md:grid-cols-2">{plans}</div>
                <p class="text-muted-foreground text-xs">{SECTION.footnote}</p>
            </div>
        </section>
    }
}
