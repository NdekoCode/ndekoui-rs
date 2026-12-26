use dioxus::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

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

#[component]
pub fn TimelineDemo() -> Element {
    rsx! {
        Timeline { default_value: 2, class: "w-full max-w-sm",
            for milestone in MILESTONES.iter() {
                TimelineItem { key: "{milestone.step}", step: milestone.step,
                    TimelineHeader {
                        TimelineSeparator {}
                        TimelineDate { "{milestone.date}" }
                        TimelineTitle { "{milestone.title}" }
                        TimelineIndicator {}
                    }
                    TimelineContent { "{milestone.description}" }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        TimelineDemo {}
    }
}
