use dioxus::prelude::*;

use self::parts::dates::day_label_of;
use self::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

struct ClaimStep {
    day: &'static str,
    title: &'static str,
    detail: &'static str,
}

const CLAIM: [ClaimStep; 4] = [
    ClaimStep {
        day: "2026-10-28",
        title: "Claim opened",
        detail: "Pinecrest reported two crushed cartons on delivery CF-48213 and sent six photos.",
    },
    ClaimStep {
        day: "2026-10-30",
        title: "Carrier statement",
        detail: "The driver and the depot scan both show the pallet leaving Leeds intact.",
    },
    ClaimStep {
        day: "2026-11-04",
        title: "Damage assessed",
        detail: "An assessor valued the loss at 412.60 EUR, inside the cover of the shipment.",
    },
    ClaimStep {
        day: "2026-11-13",
        title: "Payout",
        detail: "The amount is paid to the account on file once Pinecrest signs the settlement.",
    },
];

const DONE_COUNT: u32 = 3;

fn claim_step_of(claim_step: &'static ClaimStep, step: u32) -> Element {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day_label = day_label_of(claim_step.day);
    rsx! {
        TimelineItem {
            key: "{claim_step.day}",
            step,
            role: "listitem",
            aria_current: current,
            TimelineHeader {
                TimelineIndicator {}
                TimelineSeparator {}
                TimelineDate { "datetime": claim_step.day, "{day_label}" }
                TimelineTitle {
                    "{claim_step.title}"
                    StepStateNote { state }
                }
            }
            TimelineContent { "{claim_step.detail}" }
        }
    }
}

/// A claim's steps with their dates, three done and the payout to come.
#[component]
pub fn Timeline03() -> Element {
    rsx! {
        Timeline {
            default_value: DONE_COUNT,
            role: "list",
            aria_label: "Calder Freight claim CF-48213",
            for (claim_step, step) in CLAIM.iter().zip(1u32..) {
                {claim_step_of(claim_step, step)}
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
