//! Motion Number with worst-case values: from zero to thirteen digits and
//! below zero, euros from nothing to millions, compact notation up to
//! billions, and a long prefix and suffix.

use leptos::prelude::*;
use ndekoui_leptos::number_format::{
    Currency, Notation, NumberFormatOptions, NumberLocale, NumberStyle,
};

use super::{WorstCase, WorstCasePage, next_step_of};
use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const COUNTS: [f64; 4] = [0.0, 1_234_567_890_123.0, -987_654_321.0, 9.0];

const AMOUNTS: [f64; 3] = [0.0, 1_234_567.89, 0.5];

const TOTALS: [f64; 3] = [999.0, 1_500_000_000.0, 1_200_000.0];

const BALANCES: [f64; 3] = [0.0, 1_000_000.0, 42.0];

const EURO_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Eur),
    ..NumberFormatOptions::new()
};

const COMPACT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    notation: Notation::Compact,
    ..NumberFormatOptions::new()
};

#[component]
fn ManyDigits() -> impl IntoView {
    let step = RwSignal::new(0);
    let count = Signal::derive(move || COUNTS[step.get()]);

    let show_next_count = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, COUNTS.len());
        step.set(next);
    };

    view! {
        <WorstCase label="From zero to thirteen digits, then below zero">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_count>
                "Next count"
            </Button>
            <output aria-live="polite" class="text-foreground flex text-4xl font-semibold">
                <MotionNumber value=count />
            </output>
        </WorstCase>
    }
}

#[component]
fn EuroAmounts() -> impl IntoView {
    let step = RwSignal::new(0);
    let amount = Signal::derive(move || AMOUNTS[step.get()]);

    let show_next_amount = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, AMOUNTS.len());
        step.set(next);
    };

    view! {
        <WorstCase label="Euros, from nothing to millions with cents">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_amount>
                "Next amount"
            </Button>
            <output aria-live="polite" class="text-foreground flex text-2xl font-semibold">
                <MotionNumber value=amount locale=NumberLocale::EnIe format=EURO_FORMAT />
            </output>
        </WorstCase>
    }
}

#[component]
fn CompactTotals() -> impl IntoView {
    let step = RwSignal::new(0);
    let total = Signal::derive(move || TOTALS[step.get()]);

    let show_next_total = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, TOTALS.len());
        step.set(next);
    };

    view! {
        <WorstCase label="Compact notation, from hundreds to billions">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_total>
                "Next total"
            </Button>
            <output aria-live="polite" class="text-foreground flex text-2xl font-semibold">
                <MotionNumber value=total format=COMPACT_FORMAT />
            </output>
        </WorstCase>
    }
}

#[component]
fn LongPrefixAndSuffix() -> impl IntoView {
    let step = RwSignal::new(0);
    let balance = Signal::derive(move || BALANCES[step.get()]);

    let show_next_balance = move |_| {
        let current = step.get_untracked();
        let next = next_step_of(current, BALANCES.len());
        step.set(next);
    };

    view! {
        <WorstCase label="A long prefix and suffix">
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_next_balance>
                "Next balance"
            </Button>
            <output aria-live="polite" class="text-foreground flex text-[13px] font-medium">
                <MotionNumber value=balance prefix="Balance: " suffix=" credits left this month" />
            </output>
        </WorstCase>
    }
}

#[component]
pub fn MotionNumberCases() -> impl IntoView {
    view! {
        <WorstCasePage title="Motion Number, worst cases">
            <ManyDigits />
            <EuroAmounts />
            <CompactTotals />
            <LongPrefixAndSuffix />
        </WorstCasePage>
    }
}
