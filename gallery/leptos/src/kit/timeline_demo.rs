//! The timeline's demo, as `app/kit/_demos/data-display-demos.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

/// One event of the demo's timeline.
struct Milestone {
    step: u32,
    date: &'static str,
    title: &'static str,
    description: &'static str,
}

/// `MILESTONES`.
static MILESTONES: [Milestone; 4] = [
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

/// One event, done once the timeline reaches its step.
fn milestone_view(milestone: &'static Milestone) -> impl IntoView {
    view! {
        <TimelineItem step=milestone.step>
            <TimelineHeader>
                <TimelineSeparator />
                <TimelineDate>{milestone.date}</TimelineDate>
                <TimelineTitle>{milestone.title}</TimelineTitle>
                <TimelineIndicator />
            </TimelineHeader>
            <TimelineContent>{milestone.description}</TimelineContent>
        </TimelineItem>
    }
}

/// A project's four milestones, the second one reached. The events are
/// drawn inside the timeline, which they read.
#[component]
pub fn TimelineDemo() -> impl IntoView {
    view! {
        <Timeline default_value=2 class="w-full max-w-sm">
            {MILESTONES.iter().map(milestone_view).collect_view()}
        </Timeline>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <TimelineDemo /> }.into_any()
}
