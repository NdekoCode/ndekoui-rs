use dioxus::prelude::*;

use crate::components::ui::number_field::{
    Currency, NumberField, NumberFormatOptions, NumberStyle,
};

const CARD: &str = "bg-card hairline-ring ring-border grid w-full min-w-0 max-w-2xl gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:grid-cols-[13rem_1fr]";

const BAR: &str = "flex min-w-0 flex-1 origin-bottom flex-col justify-end gap-px transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const FIRST_AMOUNT: f64 = 18_000.0;

const FIRST_RATE: f64 = 4.5;

const FIRST_YEARS: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Year {
    number: u32,
    interest: f64,
    capital: f64,
}

fn currency_format() -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    }
}

fn monthly_of(amount: f64, rate: f64, years: f64) -> f64 {
    let months = years * 12.0;
    let monthly_rate = rate / 1200.0;
    if monthly_rate == 0.0 {
        return amount / months;
    }
    let growth = (1.0 + monthly_rate).powf(-months);
    amount * monthly_rate / (1.0 - growth)
}

fn schedule_of(amount: f64, rate: f64, years: f64) -> Vec<Year> {
    let payment = monthly_of(amount, rate, years);
    let monthly_rate = rate / 1200.0;
    let mut left = amount;
    let mut schedule = Vec::new();
    for number in 1..=years as u32 {
        let mut interest = 0.0;
        for _ in 0..12 {
            let due = left * monthly_rate;
            interest += due;
            left -= payment - due;
        }
        schedule.push(Year {
            number,
            interest,
            capital: payment * 12.0 - interest,
        });
    }
    schedule
}

fn money_of(amount: f64) -> String {
    let whole = amount.round() as u64;
    let thousands = whole / 1000;
    let rest = whole % 1000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn part_style_of(part: f64, whole: f64) -> String {
    let share = part / whole * 100.0;
    format!("height:{share:.1}%")
}

#[component]
pub fn NumberField03() -> Element {
    let mut amount = use_signal(|| FIRST_AMOUNT);
    let mut rate = use_signal(|| FIRST_RATE);
    let mut years = use_signal(|| FIRST_YEARS);
    let monthly = monthly_of(amount(), rate(), years());
    let schedule = schedule_of(amount(), rate(), years());
    let interest: f64 = schedule.iter().map(|year| year.interest).sum();
    let yearly = monthly * 12.0;
    rsx! {
        section { aria_label: "Loan calculator", class: CARD,
            div { class: "flex flex-col gap-4",
                NumberField {
                    label: "Amount to borrow",
                    value: amount(),
                    min: 1_000.0,
                    max: 90_000.0,
                    step: 500.0,
                    format: currency_format(),
                    on_value_change: move |next: Option<f64>| amount.set(next.unwrap_or(FIRST_AMOUNT)),
                }
                NumberField {
                    label: "Yearly rate, in percent",
                    value: rate(),
                    min: 0.0,
                    max: 15.0,
                    step: 0.1,
                    on_value_change: move |next: Option<f64>| rate.set(next.unwrap_or(FIRST_RATE)),
                }
                NumberField {
                    label: "Years to pay back",
                    description: "Drag a label sideways to try values quickly.",
                    value: years(),
                    min: 1.0,
                    max: 15.0,
                    on_value_change: move |next: Option<f64>| years.set(next.unwrap_or(FIRST_YEARS).round()),
                }
            }
            div { class: "flex min-w-0 flex-col gap-4",
                div {
                    p { class: "text-muted-foreground text-xs", "Each month, illustrative" }
                    p { "aria-live": "polite", class: "text-2xl font-semibold tabular-nums", "{money_of(monthly)}" }
                    p { class: "text-muted-foreground text-xs tabular-nums", "{money_of(interest)} of interest in total" }
                }
                div {
                    role: "img",
                    aria_label: "Interest and capital paid each year",
                    class: "flex h-36 items-end gap-1",
                    for year in schedule {
                        div { key: "{year.number}", class: "flex h-full min-w-0 flex-1 flex-col gap-1",
                            div { class: BAR,
                                span { class: "rounded-t-xs bg-(--series-3)", style: part_style_of(year.interest, yearly) }
                                span { class: "rounded-b-xs bg-(--series-1)", style: part_style_of(year.capital, yearly) }
                            }
                            span { class: "text-muted-foreground text-center text-[11px] tabular-nums", "{year.number}" }
                        }
                    }
                }
                div { class: "text-muted-foreground flex gap-4 text-xs",
                    span { class: "flex items-center gap-1.5",
                        span { class: "size-2 rounded-full", style: "background:var(--series-3)" }
                        "Interest"
                    }
                    span { class: "flex items-center gap-1.5",
                        span { class: "size-2 rounded-full", style: "background:var(--series-1)" }
                        "Capital"
                    }
                }
            }
        }
    }
}
