use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

#[derive(Clone)]
struct Milestone {
    step: u32,
    date: &'static str,
    title: &'static str,
    description: &'static str,
}

const MILESTONES: [Milestone; 4] = [
    Milestone {
        step: 1,
        date: "Mar 3",
        title: "Kickoff",
        description: "Scope, owners and the first milestones agreed.",
    },
    Milestone {
        step: 2,
        date: "Mar 17",
        title: "Design review",
        description: "Wireframes and the new pricing page signed off.",
    },
    Milestone {
        step: 3,
        date: "Apr 7",
        title: "Beta release",
        description: "Fifty workspaces try the new pages behind a switch.",
    },
    Milestone {
        step: 4,
        date: "Apr 28",
        title: "Public launch",
        description: "The redesign ships to every workspace.",
    },
];

pub struct TimelineDemo {
    key: Key,
}

component!(TimelineDemo);
ndekoui_gpui::default_new!(TimelineDemo);

#[allow(dead_code)]
impl TimelineDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimelineDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Timeline::new()
            .look(Look::new().w_full().max_w_96())
            .default_value(2)
            .children(MILESTONES.iter().map(|milestone| {
                TimelineItem::new()
                    .key(milestone.step.to_string())
                    .step(milestone.step)
                    .child(
                        TimelineHeader::new()
                            .child(TimelineSeparator::new())
                            .child(TimelineDate::new().child(milestone.date))
                            .child(TimelineTitle::new().child(milestone.title))
                            .child(TimelineIndicator::new()),
                    )
                    .child(TimelineContent::new().child(milestone.description))
            }))
    }
}
