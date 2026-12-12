use leptos::prelude::*;

use super::parts::ago_time::AgoTime;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

struct ReviewStep {
    title: &'static str,
    detail: &'static str,
    at: Option<&'static str>,
}

const REVIEW: [ReviewStep; 4] = [
    ReviewStep {
        title: "Pull request opened",
        detail: "Mira opened #418, which keeps cart totals in whole cents.",
        at: Some("2026-11-12T14:18:00"),
    },
    ReviewStep {
        title: "Checks finished",
        detail: "Type check, lint and 212 tests ran on the first push.",
        at: Some("2026-11-12T14:25:00"),
    },
    ReviewStep {
        title: "Changes requested",
        detail: "Idris asked for a rounding test on carts that mix two currencies.",
        at: Some("2026-11-12T14:42:00"),
    },
    ReviewStep {
        title: "Fix pushed",
        detail: "One commit adds the rounding test. The pull request waits for a second look.",
        at: None,
    },
];

const DONE_COUNT: u32 = 3;

fn review_step_of(review_step: &'static ReviewStep, step: u32) -> impl IntoView + use<> {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let title = review_step.title;
    let detail = review_step.detail;
    let ago = review_step
        .at
        .map(|at| view! { <AgoTime at=at class="mt-2" /> });
    view! {
        <TimelineItem step=step attr:role="listitem" attr:aria-current=current>
            <TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineTitle class="-mt-0.5">
                    {title}
                    <StepStateNote state=state />
                </TimelineTitle>
            </TimelineHeader>
            <TimelineContent>{detail} {ago}</TimelineContent>
        </TimelineItem>
    }
}

/// A code review's steps, each done one saying how long ago it happened.
#[component]
pub fn Timeline04() -> impl IntoView {
    let review_steps = move || {
        let review_steps = REVIEW.iter().zip(1u32..);
        let review_steps =
            review_steps.map(|(review_step, step)| review_step_of(review_step, step));
        review_steps.collect_view()
    };
    view! {
        <Timeline
            default_value=DONE_COUNT
            attr:role="list"
            attr:aria-label="Review of pull request 418"
        >
            {review_steps}
        </Timeline>
    }
}
