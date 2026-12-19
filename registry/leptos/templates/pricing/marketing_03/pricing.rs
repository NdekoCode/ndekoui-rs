use leptos::prelude::*;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use super::data::{PLAN, PRICING, PRICING_ANCHOR};
use super::feature_table::FeatureTable;

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn format_price(amount: i32) -> String {
    let value = f64::from(amount);
    let options = PRICE_FORMAT;
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn seats_label_of(seats: i32) -> String {
    if seats == 1 {
        return "for 1 seat".to_string();
    }
    format!("for {seats} seats")
}

fn more_seats_of(seats: i32) -> i32 {
    let next = seats + 1;
    next.min(PLAN.max_seats)
}

fn fewer_seats_of(seats: i32) -> i32 {
    let next = seats - 1;
    next.max(PLAN.min_seats)
}

/// The page's heading over the per-seat plan, whose seat count and monthly
/// total roll to their new value when changed, beside a grouped table of
/// everything it includes.
#[component]
pub fn Pricing() -> impl IntoView {
    let seats = RwSignal::new(PLAN.default_seats);
    let can_remove_seat = move || seats.get() > PLAN.min_seats;
    let can_add_seat = move || seats.get() < PLAN.max_seats;
    let total = move || seats.get() * PLAN.price_per_seat;
    let seat_price = format_price(PLAN.price_per_seat);
    let seats_label = move || seats_label_of(seats.get());
    let add_seat = move |_| seats.update(|value| *value = more_seats_of(*value));
    let remove_seat = move |_| seats.update(|value| *value = fewer_seats_of(*value));
    let is_remove_disabled = Signal::derive(move || !can_remove_seat());
    let is_add_disabled = Signal::derive(move || !can_add_seat());
    let seats_value = Signal::derive(move || f64::from(seats.get()));
    let total_value = Signal::derive(move || f64::from(total()));
    let seats_text = Signal::derive(seats_label);
    view! {
        <section id=PRICING_ANCHOR class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-6xl flex-col gap-10 sm:gap-14">
                <div class="flex max-w-2xl flex-col gap-3">
                    <h1 class="text-2xl font-semibold text-balance sm:text-3xl">
                        {PRICING.title}
                    </h1>
                    <p class="text-muted-foreground text-base text-pretty">
                        {PRICING.description}
                    </p>
                </div>
                <div class="grid items-start gap-10 lg:grid-cols-[22rem_minmax(0,1fr)] lg:gap-16">
                    <article class="surface-brand relative isolate flex flex-col gap-6 rounded-xl p-6 sm:p-7 lg:sticky lg:top-8">
                        <Wash />
                        <div class="flex flex-col gap-1.5">
                            <h2 class="text-sm font-medium">{PLAN.name}</h2>
                            <p class="text-muted-foreground text-[13px]">{PLAN.description}</p>
                        </div>
                        <p class="flex items-baseline gap-1.5">
                            <span class="text-4xl font-semibold tabular-nums">{seat_price}</span>
                            <span class="text-muted-foreground text-[13px]">
                                "per seat, per month"
                            </span>
                        </p>
                        <div class="flex items-center justify-between gap-4">
                            <span id="marketing-03-seats" class="text-[13px] font-medium">
                                "Seats"
                            </span>
                            <div
                                role="group"
                                aria-labelledby="marketing-03-seats"
                                class="bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] dark:ring-foreground/15 inline-flex items-center gap-1 rounded-full p-0.5 shadow-[0_1px_2px_rgb(0_0_0/0.05)]"
                            >
                                <Button
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::IconSm
                                    class="rounded-full"
                                    attr:aria-label="Remove a seat"
                                    disabled=is_remove_disabled
                                    focusable_when_disabled=true
                                    on_click=remove_seat
                                >
                                    <MinusIcon />
                                </Button>
                                <MotionNumber
                                    value=seats_value
                                    class="min-w-6 justify-center text-[13px] font-medium"
                                />
                                <Button
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::IconSm
                                    class="rounded-full"
                                    attr:aria-label="Add a seat"
                                    disabled=is_add_disabled
                                    focusable_when_disabled=true
                                    on_click=add_seat
                                >
                                    <PlusIcon />
                                </Button>
                            </div>
                        </div>
                        <div
                            aria-live="polite"
                            class="bg-foreground/[0.03] flex items-baseline justify-between gap-3 rounded-lg px-3 py-2.5"
                        >
                            <span class="text-muted-foreground text-[13px]">"Total per month"</span>
                            <span class="flex items-baseline gap-1.5 text-sm">
                                <MotionNumber
                                    value=total_value
                                    format=PRICE_FORMAT
                                    class="font-semibold"
                                />
                                <WordRoll
                                    text=seats_text
                                    value=seats_value
                                    class="text-muted-foreground text-xs"
                                />
                            </span>
                        </div>
                        <Button size=ButtonSize::Lg href="#">
                            {PLAN.action}
                        </Button>
                        <p class="text-muted-foreground text-xs">{PLAN.footnote}</p>
                    </article>
                    <FeatureTable />
                </div>
            </div>
        </section>
    }
}
