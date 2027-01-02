use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

use super::parts::dates::day_label_of;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};

#[derive(Clone)]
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

fn claim_step_of(claim_step: &'static ClaimStep, step: u32) -> AnyElement {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day_label = day_label_of(claim_step.day);
    TimelineItem::new()
        .key(claim_step.day)
        .step(step)
        .role(Role::ListItem)
        .when_some(current, |parent, text| parent.aria_current(text))
        .child(
            TimelineHeader::new()
                .child(TimelineIndicator::new())
                .child(TimelineSeparator::new())
                .child(TimelineDate::new().child(day_label))
                .child(
                    TimelineTitle::new()
                        .child(claim_step.title)
                        .child(StepStateNote::new(state)),
                ),
        )
        .child(TimelineContent::new().child(claim_step.detail))
        .into_any_element()
}

pub struct Timeline03 {
    key: Key,
}

component!(Timeline03);
ndekoui_gpui::default_new!(Timeline03);

#[allow(dead_code)]
impl Timeline03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Timeline::new()
            .default_value(DONE_COUNT)
            .role(Role::List)
            .aria_label("Calder Freight claim CF-48213")
            .children(
                CLAIM
                    .iter()
                    .zip(1u32..)
                    .map(|(claim_step, step)| claim_step_of(claim_step, step)),
            )
    }
}
