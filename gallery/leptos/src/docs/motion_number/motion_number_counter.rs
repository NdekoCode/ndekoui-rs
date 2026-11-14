//! The counter of ndekoui's Motion Number page, as
//! `app/docs/motion-number/motion-number-counter.tsx` draws it: a seat count
//! changed with two buttons.

use leptos::prelude::*;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};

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
pub fn MotionNumberCounter() -> impl IntoView {
    let seats = RwSignal::new(OPENING_SEATS);
    let value = Signal::derive(move || f64::from(seats.get()));
    let is_at_minimum = move || seats.get() <= MIN_SEATS;
    let is_at_maximum = move || seats.get() >= MAX_SEATS;
    let seats_label = move || seats_label_of(seats.get());

    let remove_seat = move |_| {
        let fewer = fewer_seats_of(seats.get_untracked());
        seats.set(fewer);
    };

    let add_seat = move |_| {
        let more = more_seats_of(seats.get_untracked());
        seats.set(more);
    };

    view! {
        <div class="flex flex-col items-center gap-3">
            <div class="flex items-center gap-4">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    disabled=is_at_minimum
                    on_click=remove_seat
                    attr:aria-label="Remove a seat"
                >
                    <MinusIcon />
                </Button>
                <output
                    aria-live="polite"
                    class="text-foreground flex min-w-[3ch] justify-center text-4xl font-semibold"
                >
                    <MotionNumber value=value />
                </output>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    disabled=is_at_maximum
                    on_click=add_seat
                    attr:aria-label="Add a seat"
                >
                    <PlusIcon />
                </Button>
            </div>
            <p class="text-muted-foreground text-xs">{seats_label}</p>
        </div>
    }
}
