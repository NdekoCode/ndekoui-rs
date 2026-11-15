//! The seat stepper of ndekoui's Word Roll page, as
//! `app/docs/word-roll/word-roll-seats.tsx` draws it: a monthly price whose
//! figure and seat label both roll as seats are added or removed.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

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
pub fn WordRollSeats() -> Element {
    let mut seats = use_signal(|| OPENING_SEATS);
    let shown_seats = seats();
    let total = total_of(shown_seats);
    let seats_label = seats_label_of(shown_seats);
    let seats_value = f64::from(shown_seats);
    let cannot_remove_seat = shown_seats <= MIN_SEATS;
    let cannot_add_seat = shown_seats >= MAX_SEATS;

    let remove_seat = move |_| {
        let fewer = fewer_seats_of(seats());
        seats.set(fewer);
    };

    let add_seat = move |_| {
        let more = more_seats_of(seats());
        seats.set(more);
    };

    rsx! {
        div { class: "bg-card hairline-ring ring-border flex w-full max-w-xs flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-center justify-between gap-4",
                span { id: "word-roll-seats", class: "text-[13px] font-medium", "Seats" }
                div {
                    role: "group",
                    "aria-labelledby": "word-roll-seats",
                    class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        disabled: cannot_remove_seat,
                        focusable_when_disabled: true,
                        onclick: remove_seat,
                        aria_label: "Remove a seat",
                        MinusIcon {}
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        disabled: cannot_add_seat,
                        focusable_when_disabled: true,
                        onclick: add_seat,
                        aria_label: "Add a seat",
                        PlusIcon {}
                    }
                }
            }
            p {
                "aria-live": "polite",
                class: "bg-foreground/[0.03] flex items-baseline justify-between gap-3 rounded-lg px-3 py-2.5",
                span { class: "text-muted-foreground text-[13px]", "Per month" }
                span { class: "flex items-baseline gap-1.5 text-sm",
                    MotionNumber {
                        value: total,
                        format: PRICE_FORMAT,
                        class: "font-semibold",
                    }
                    WordRoll {
                        text: seats_label,
                        value: seats_value,
                        class: "text-muted-foreground text-xs",
                    }
                }
            }
        }
    }
}
