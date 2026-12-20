//! The examples whose motion item is ported, in ndekoui's order.
//! Written by tools/translate/motion.py: run it again, never edit it.

#[path = "motion_number/motion_number_price.rs"]
mod motion_number_price;
#[path = "motion_number/motion_number_counter.rs"]
mod motion_number_counter;
#[path = "motion_number/motion_number_change.rs"]
mod motion_number_change;
#[path = "word_roll/word_roll_billing.rs"]
mod word_roll_billing;
#[path = "word_roll/word_roll_seats.rs"]
mod word_roll_seats;
#[path = "word_roll/word_roll_clock.rs"]
mod word_roll_clock;
#[path = "word_roll/word_roll_status.rs"]
mod word_roll_status;

use dioxus::prelude::*;

use self::motion_number_change::MotionNumberChange;
use self::motion_number_counter::MotionNumberCounter;
use self::motion_number_price::MotionNumberPrice;
use self::word_roll_billing::WordRollBilling;
use self::word_roll_clock::WordRollClock;
use self::word_roll_seats::WordRollSeats;
use self::word_roll_status::WordRollStatus;
use super::DocsExample;

/// The examples whose motion item is ported, in ndekoui's order.
pub const DOCS_EXAMPLES: &[DocsExample] = &[
    DocsExample {
        slug: "motion-number",
        example: "motion-number-price",
        title: "Price with a plan switch",
        page_title: "Motion Number",
        anchor: "price-with-a-plan-switch",
        demo: motion_number_price_demo,
    },
    DocsExample {
        slug: "motion-number",
        example: "motion-number-counter",
        title: "Counter",
        page_title: "Motion Number",
        anchor: "counter",
        demo: motion_number_counter_demo,
    },
    DocsExample {
        slug: "motion-number",
        example: "motion-number-change",
        title: "Signed percent change",
        page_title: "Motion Number",
        anchor: "signed-percent-change",
        demo: motion_number_change_demo,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-billing",
        title: "Billing period switch",
        page_title: "Word Roll",
        anchor: "billing-period-switch",
        demo: word_roll_billing_demo,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-seats",
        title: "Seat stepper",
        page_title: "Word Roll",
        anchor: "seat-stepper",
        demo: word_roll_seats_demo,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-clock",
        title: "City clock",
        page_title: "Word Roll",
        anchor: "city-clock",
        demo: word_roll_clock_demo,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-status",
        title: "Status label",
        page_title: "Word Roll",
        anchor: "status-label",
        demo: word_roll_status_demo,
    },
];

fn motion_number_price_demo() -> Element {
    rsx! {
        MotionNumberPrice {}
    }
}

fn motion_number_counter_demo() -> Element {
    rsx! {
        MotionNumberCounter {}
    }
}

fn motion_number_change_demo() -> Element {
    rsx! {
        MotionNumberChange {}
    }
}

fn word_roll_billing_demo() -> Element {
    rsx! {
        WordRollBilling {}
    }
}

fn word_roll_seats_demo() -> Element {
    rsx! {
        WordRollSeats {}
    }
}

fn word_roll_clock_demo() -> Element {
    rsx! {
        WordRollClock {}
    }
}

fn word_roll_status_demo() -> Element {
    rsx! {
        WordRollStatus {}
    }
}
