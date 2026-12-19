pub mod data;
pub mod pattern_frame;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::wash::Wash;

use self::data::{BillingPeriod, PLAN, SECTION};
use self::pattern_frame::PatternFrame;

const MONTHS_PER_YEAR: f64 = 12.0;

const MONTHLY: &str = "monthly";

const YEARLY: &str = "yearly";

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const LOOP_AFTER_MS: f64 = 2000.0;

fn periods() -> Vec<Segment> {
    vec![
        Segment::new(MONTHLY, "Monthly"),
        Segment::new(YEARLY, "Yearly"),
    ]
}

fn period_value_of(period: BillingPeriod) -> &'static str {
    match period {
        BillingPeriod::Monthly => MONTHLY,
        BillingPeriod::Yearly => YEARLY,
    }
}

fn period_of_value(value: &str) -> Option<BillingPeriod> {
    match value {
        MONTHLY => Some(BillingPeriod::Monthly),
        YEARLY => Some(BillingPeriod::Yearly),
        _ => None,
    }
}

fn period_order_of(period: BillingPeriod) -> f64 {
    match period {
        BillingPeriod::Monthly => 0.0,
        BillingPeriod::Yearly => 1.0,
    }
}

fn format_price(amount: f64) -> String {
    let options = PRICE_FORMAT;
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn monthly_figure_of(period: BillingPeriod) -> f64 {
    if period == BillingPeriod::Yearly {
        let yearly = f64::from(PLAN.yearly_price);
        return yearly / MONTHS_PER_YEAR;
    }
    f64::from(PLAN.monthly_price)
}

fn billing_note_of(period: BillingPeriod) -> String {
    if period == BillingPeriod::Yearly {
        let yearly = f64::from(PLAN.yearly_price);
        let total = format_price(yearly);
        return format!("Billed {total} once a year");
    }
    "Billed every month".to_string()
}

fn announcement_of(period: BillingPeriod) -> String {
    let figure = monthly_figure_of(period);
    let price = format_price(figure);
    let note = billing_note_of(period);
    format!("{price} a month. {note}.")
}

/// One plan inside a tray of drifting hairlines, its monthly price rolling
/// to the yearly one when the billing switch moves.
#[component]
pub fn Pricing05() -> impl IntoView {
    let period = RwSignal::new(BillingPeriod::Monthly);
    let announcement = RwSignal::new(String::new());
    // Only a person's choice is said: the demonstration moves the same
    // switch in silence.
    let change_period = Callback::new(move |value: String| {
        let Some(next) = period_of_value(&value) else {
            return;
        };
        period.set(next);
        announcement.set(announcement_of(next));
    });
    let start_over = move || period.set(BillingPeriod::Monthly);
    let steps = vec![
        AutoplayStep::new(2600.0, move || period.set(BillingPeriod::Yearly)),
        AutoplayStep::new(3400.0, move || period.set(BillingPeriod::Monthly)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    let figure = Signal::derive(move || monthly_figure_of(period.get()));
    let note = Signal::derive(move || billing_note_of(period.get()));
    let period_order = Signal::derive(move || period_order_of(period.get()));
    let period_value = Signal::derive(move || {
        let value = period_value_of(period.get());
        value.to_string()
    });
    let features = PLAN
        .features
        .iter()
        .map(|feature| {
            view! {
                <li class="flex items-center gap-2.5">
                    <span aria-hidden="true" class="bg-foreground/25 size-1 shrink-0 rounded-full" />
                    {*feature}
                </li>
            }
        })
        .collect_view();
    view! {
        <section class="@container">
            <div
                node_ref=autoplay.node_ref
                class="mx-auto flex max-w-5xl flex-col items-center gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24"
            >
                <div class="flex max-w-xl flex-col items-center gap-3 text-center">
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.description}</p>
                </div>
                <PatternFrame class="w-full max-w-xl">
                    <article class="surface-brand relative isolate flex flex-col gap-6 rounded-xl p-6 @md:p-7">
                        <Wash />
                        <div class="flex items-center gap-3">
                            <CompanyMark seed=PLAN.product size=CompanyMarkSize::Lg />
                            <div class="flex min-w-0 flex-col gap-0.5">
                                <h3 class="text-sm font-medium">{PLAN.product}</h3>
                                <p class="text-muted-foreground text-xs text-pretty">
                                    {PLAN.description}
                                </p>
                            </div>
                        </div>
                        <div class="flex flex-wrap items-center gap-2">
                            <Segments
                                value=period_value
                                segments=periods()
                                on_value_change=change_period
                                label="Billing period"
                            />
                            <Badge variant=BadgeVariant::Secondary>{PLAN.yearly_note}</Badge>
                        </div>
                        <div class="flex flex-col gap-1">
                            <p class="flex items-baseline gap-1.5">
                                <MotionNumber
                                    value=figure
                                    format=PRICE_FORMAT
                                    class="text-5xl font-semibold"
                                />
                                <span class="text-muted-foreground text-[13px]">"per month"</span>
                            </p>
                            <p class="text-muted-foreground text-xs tabular-nums">
                                <WordRoll text=note value=period_order />
                            </p>
                        </div>
                        <Button size=ButtonSize::Lg href="#">
                            {PLAN.action}
                        </Button>
                        <ul class="flex flex-col gap-2.5 text-[13px]">{features}</ul>
                        <p class="text-muted-foreground text-xs text-pretty">{PLAN.trial}</p>
                    </article>
                </PatternFrame>
                <p class="text-muted-foreground text-center text-xs">{SECTION.footnote}</p>
            </div>
            <LiveRegion message=announcement />
        </section>
    }
}
