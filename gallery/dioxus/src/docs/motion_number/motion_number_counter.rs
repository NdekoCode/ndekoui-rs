//! The counter of ndekoui's Motion Number page, as
//! `app/docs/motion-number/motion-number-counter.tsx` draws it: a seat count
//! changed with two buttons.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MIN_SEATS: u32 = 1;

const MAX_SEATS: u32 = 120;

/// The count the example opens on.
const OPENING_SEATS: u32 = 9;

fn seats_label_of(seats: u32) -> String {
    if seats == 1 {
        return "1 seat on the Studio plan".to_string();
    }
    format!("{seats} seats on the Studio plan")
}

fn fewer_seats_of(seats: u32) -> u32 {
    let fewer = seats.saturating_sub(1);
    fewer.max(MIN_SEATS)
}

fn more_seats_of(seats: u32) -> u32 {
    let more = seats + 1;
    more.min(MAX_SEATS)
}

#[component]
pub fn MotionNumberCounter() -> Element {
    let mut seats = use_signal(|| OPENING_SEATS);
    let shown_seats = seats();
    let value = f64::from(shown_seats);
    let is_at_minimum = shown_seats <= MIN_SEATS;
    let is_at_maximum = shown_seats >= MAX_SEATS;
    let seats_label = seats_label_of(shown_seats);

    let remove_seat = move |_| {
        let fewer = fewer_seats_of(seats());
        seats.set(fewer);
    };

    let add_seat = move |_| {
        let more = more_seats_of(seats());
        seats.set(more);
    };

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            div { class: "flex items-center gap-4",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    disabled: is_at_minimum,
                    onclick: remove_seat,
                    aria_label: "Remove a seat",
                    MinusIcon {}
                }
                output {
                    "aria-live": "polite",
                    class: "text-foreground flex min-w-[3ch] justify-center text-4xl font-semibold",
                    MotionNumber { value }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    disabled: is_at_maximum,
                    onclick: add_seat,
                    aria_label: "Add a seat",
                    PlusIcon {}
                }
            }
            p { class: "text-muted-foreground text-xs", "{seats_label}" }
        }
    }
}
