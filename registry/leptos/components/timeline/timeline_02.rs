use leptos::prelude::*;

use super::parts::dates::day_label_of;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

struct Milestone {
    day: &'static str,
    title: &'static str,
    note: &'static str,
}

const RELEASE: [Milestone; 4] = [
    Milestone {
        day: "2026-10-06",
        title: "Feature freeze",
        note: "The last changes land on the release branch. From here only fixes go in.",
    },
    Milestone {
        day: "2026-10-20",
        title: "Beta with design partners",
        note: "A handful of teams run the beta on their own projects and report what breaks.",
    },
    Milestone {
        day: "2026-11-03",
        title: "Release candidate",
        note: "Docs, changelog and migration notes are frozen with the build.",
    },
    Milestone {
        day: "2026-11-17",
        title: "General availability",
        note: "The release reaches every workspace over two days, then the old runner is retired.",
    },
];

const DONE_COUNT: u32 = 3;

/// From 448px of its own width the piece gives the dates a column: each
/// row moves over and its date hangs to the left of the rail.
const ROW_BESIDE_ITS_DATE: &str = "@md:group-data-[orientation=vertical]/timeline:ms-36";

const DATE_IN_THE_COLUMN: &str =
    "@md:absolute @md:end-full @md:me-12 @md:mb-0 @md:w-24 @md:text-end";

fn milestone_of(milestone: &'static Milestone, step: u32) -> impl IntoView + use<> {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day = milestone.day;
    let day_label = day_label_of(day);
    let title = milestone.title;
    let note = milestone.note;
    view! {
        <TimelineItem
            step=step
            attr:role="listitem"
            attr:aria-current=current
            class=ROW_BESIDE_ITS_DATE
        >
            <TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineDate attr:datetime=day class=DATE_IN_THE_COLUMN>
                    {day_label}
                </TimelineDate>
                <TimelineTitle class="@md:-mt-0.5">
                    {title}
                    <StepStateNote state=state />
                </TimelineTitle>
            </TimelineHeader>
            <TimelineContent>{note}</TimelineContent>
        </TimelineItem>
    }
}

/// A release plan whose dates hang in a column beside the rail once the
/// piece is wide enough, three milestones done.
#[component]
pub fn Timeline02() -> impl IntoView {
    let milestones = move || {
        let milestones = RELEASE.iter().zip(1u32..);
        let milestones = milestones.map(|(milestone, step)| milestone_of(milestone, step));
        milestones.collect_view()
    };
    view! {
        <Timeline
            default_value=DONE_COUNT
            attr:role="list"
            attr:aria-label="Wrenfield autumn release"
            class="@container w-full"
        >
            {milestones}
        </Timeline>
    }
}
