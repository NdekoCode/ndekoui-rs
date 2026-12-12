use leptos::prelude::*;
use ndekoui_leptos::Orientation;

use super::parts::by_width::ByWidth;
use super::parts::dates::day_label_of;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

struct Stage {
    day: &'static str,
    title: &'static str,
    note: &'static str,
}

const CLINIC_OPENING: [Stage; 4] = [
    Stage {
        day: "2026-08-31",
        title: "Lease signed",
        note: "Ground floor, Mill Street",
    },
    Stage {
        day: "2026-09-28",
        title: "Fit-out",
        note: "Six rooms and a small lab",
    },
    Stage {
        day: "2026-10-26",
        title: "Team trained",
        note: "Front desk and nurses",
    },
    Stage {
        day: "2026-11-23",
        title: "First patients",
        note: "Booking opens online",
    },
];

const DONE_COUNT: u32 = 3;

/// Along the line the date takes the first row: the rail and its dots run
/// under it, and the title starts under the rail.
const ROW: &str = concat!(
    "group-data-[orientation=horizontal]/timeline:mt-0 ",
    "group-data-[orientation=vertical]/timeline:not-last:pb-6",
);

const UNDER_THE_DATE: &str = "group-data-[orientation=horizontal]/timeline:top-8";

const DATE_ABOVE_THE_RAIL: &str = "group-data-[orientation=horizontal]/timeline:mb-10";

fn stage_of(stage: &'static Stage, step: u32) -> impl IntoView + use<> {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day = stage.day;
    let day_label = day_label_of(day);
    let title = stage.title;
    let note = stage.note;
    view! {
        <TimelineItem
            step=step
            attr:role="listitem"
            attr:aria-current=current
            class=ROW
        >
            <TimelineHeader>
                <TimelineIndicator class=UNDER_THE_DATE />
                <TimelineSeparator class=UNDER_THE_DATE />
                <TimelineDate attr:datetime=day class=DATE_ABOVE_THE_RAIL>
                    {day_label}
                </TimelineDate>
                <TimelineTitle>
                    {title}
                    <StepStateNote state=state />
                </TimelineTitle>
            </TimelineHeader>
            <TimelineContent>{note}</TimelineContent>
        </TimelineItem>
    }
}

#[component]
fn OpeningPlan(orientation: Orientation) -> impl IntoView {
    let stages = move || {
        let stages = CLINIC_OPENING.iter().zip(1u32..);
        let stages = stages.map(|(stage, step)| stage_of(stage, step));
        stages.collect_view()
    };
    view! {
        <Timeline
            default_value=DONE_COUNT
            orientation=orientation
            attr:role="list"
            attr:aria-label="Juniper Health clinic opening"
        >
            {stages}
        </Timeline>
    }
}

/// A clinic opening plan that lies along a line when its piece is wide and
/// stacks when it is narrow.
#[component]
pub fn Timeline12() -> impl IntoView {
    let narrow = move || view! { <OpeningPlan orientation=Orientation::Vertical /> };
    let wide = move || view! { <OpeningPlan orientation=Orientation::Horizontal /> };
    view! { <ByWidth narrow=narrow wide=wide /> }
}
