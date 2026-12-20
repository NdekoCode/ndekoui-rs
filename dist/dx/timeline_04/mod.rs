use dioxus::prelude::*;

use self::parts::ago_time::AgoTime;
use self::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::timeline::{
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

fn review_step_of(review_step: &'static ReviewStep, step: u32) -> Element {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    rsx! {
        TimelineItem {
            key: "{review_step.title}",
            step,
            role: "listitem",
            aria_current: current,
            TimelineHeader {
                TimelineIndicator {}
                TimelineSeparator {}
                TimelineTitle { class: "-mt-0.5",
                    "{review_step.title}"
                    StepStateNote { state }
                }
            }
            TimelineContent {
                "{review_step.detail}"
                if let Some(at) = review_step.at {
                    AgoTime { at, class: "mt-2" }
                }
            }
        }
    }
}

/// A code review's steps, each done one saying how long ago it happened.
#[component]
pub fn Timeline04() -> Element {
    rsx! {
        Timeline {
            default_value: DONE_COUNT,
            role: "list",
            aria_label: "Review of pull request 418",
            for (review_step, step) in REVIEW.iter().zip(1u32..) {
                {review_step_of(review_step, step)}
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
