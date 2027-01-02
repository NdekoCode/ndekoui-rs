use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

use super::parts::ago_time::AgoTime;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};

#[derive(Clone)]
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

fn review_step_of(review_step: &'static ReviewStep, step: u32) -> AnyElement {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    TimelineItem::new()
        .key(review_step.title)
        .step(step)
        .role(Role::ListItem)
        .when_some(current, |parent, text| parent.aria_current(text))
        .child(
            TimelineHeader::new()
                .child(TimelineIndicator::new())
                .child(TimelineSeparator::new())
                .child(
                    TimelineTitle::new()
                        .look(Look::new().mt_neg_0p5())
                        .child(review_step.title)
                        .child(StepStateNote::new(state)),
                ),
        )
        .child(
            TimelineContent::new()
                .child(review_step.detail)
                .when_some(review_step.at, |parent, at| {
                    parent.child(AgoTime::new().look(Look::new().mt_2()).at(at))
                }),
        )
        .into_any_element()
}

pub struct Timeline04 {
    key: Key,
}

component!(Timeline04);
ndekoui_gpui::default_new!(Timeline04);

#[allow(dead_code)]
impl Timeline04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Timeline::new()
            .default_value(DONE_COUNT)
            .role(Role::List)
            .aria_label("Review of pull request 418")
            .children(
                REVIEW
                    .iter()
                    .zip(1u32..)
                    .map(|(review_step, step)| review_step_of(review_step, step)),
            )
    }
}
