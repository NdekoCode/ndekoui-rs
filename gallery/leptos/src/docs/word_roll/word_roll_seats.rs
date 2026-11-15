//! The seat stepper of ndekoui's Word Roll page, as
//! `app/docs/word-roll/word-roll-seats.tsx` draws it: a monthly price whose
//! figure and seat label both roll as seats are added or removed.

use leptos::prelude::*;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const PRICE_PER_SEAT: u32 = 18;

const MIN_SEATS: u32 = 1;

const MAX_SEATS: u32 = 40;

/// The count the example opens on.
const OPENING_SEATS: u32 = 3;

/// Whole dollars, as `{ style: 'currency', currency: 'USD',
/// maximumFractionDigits: 0 }`.
const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn seats_label_of(seats: u32) -> String {
    if seats == 1 {
        return "for 1 seat".to_string();
    }
    format!("for {seats} seats")
}

fn more_seats_of(seats: u32) -> u32 {
    let next = seats + 1;
    next.min(MAX_SEATS)
}

fn fewer_seats_of(seats: u32) -> u32 {
    let next = seats.saturating_sub(1);
    next.max(MIN_SEATS)
}

fn total_of(seats: u32) -> f64 {
    let total = seats * PRICE_PER_SEAT;
    f64::from(total)
}

#[component]
pub fn WordRollSeats() -> impl IntoView {
    let seats = RwSignal::new(OPENING_SEATS);
    let total = Signal::derive(move || total_of(seats.get()));
    let seats_label = Signal::derive(move || seats_label_of(seats.get()));
    let seats_value = Signal::derive(move || f64::from(seats.get()));
    let cannot_remove_seat = move || seats.get() <= MIN_SEATS;
    let cannot_add_seat = move || seats.get() >= MAX_SEATS;

    let remove_seat = move |_| {
        let fewer = fewer_seats_of(seats.get_untracked());
        seats.set(fewer);
    };

    let add_seat = move |_| {
        let more = more_seats_of(seats.get_untracked());
        seats.set(more);
    };

    view! {
        <div class="bg-card hairline-ring ring-border flex w-full max-w-xs flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex items-center justify-between gap-4">
                <span id="word-roll-seats" class="text-[13px] font-medium">
                    "Seats"
                </span>
                <div role="group" aria-labelledby="word-roll-seats" class="flex items-center gap-1">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        disabled=cannot_remove_seat
                        focusable_when_disabled=true
                        on_click=remove_seat
                        attr:aria-label="Remove a seat"
                    >
                        <MinusIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        disabled=cannot_add_seat
                        focusable_when_disabled=true
                        on_click=add_seat
                        attr:aria-label="Add a seat"
                    >
                        <PlusIcon />
                    </Button>
                </div>
            </div>
            <p
                aria-live="polite"
                class="bg-foreground/[0.03] flex items-baseline justify-between gap-3 rounded-lg px-3 py-2.5"
            >
                <span class="text-muted-foreground text-[13px]">"Per month"</span>
                <span class="flex items-baseline gap-1.5 text-sm">
                    <MotionNumber value=total format=PRICE_FORMAT class="font-semibold" />
                    <WordRoll
                        text=seats_label
                        value=seats_value
                        class="text-muted-foreground text-xs"
                    />
                </span>
            </p>
        </div>
    }
}
