use leptos::prelude::*;

use super::parts::dates::day_label_of;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::ui::timeline::{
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

fn claim_step_of(claim_step: &'static ClaimStep, step: u32) -> impl IntoView + use<> {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day = claim_step.day;
    let day_label = day_label_of(day);
    let title = claim_step.title;
    let detail = claim_step.detail;
    view! {
        <TimelineItem step=step attr:role="listitem" attr:aria-current=current>
            <TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineDate attr:datetime=day>{day_label}</TimelineDate>
                <TimelineTitle>
                    {title}
                    <StepStateNote state=state />
                </TimelineTitle>
            </TimelineHeader>
            <TimelineContent>{detail}</TimelineContent>
        </TimelineItem>
    }
}

/// A claim's steps with their dates, three done and the payout to come.
#[component]
pub fn Timeline03() -> impl IntoView {
    let claim_steps = move || {
        let claim_steps = CLAIM.iter().zip(1u32..);
        let claim_steps = claim_steps.map(|(claim_step, step)| claim_step_of(claim_step, step));
        claim_steps.collect_view()
    };
    view! {
        <Timeline
            default_value=DONE_COUNT
            attr:role="list"
            attr:aria-label="Calder Freight claim CF-48213"
        >
            {claim_steps}
        </Timeline>
    }
}
