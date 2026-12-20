use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;

use self::parts::by_width::ByWidth;
use self::parts::dates::day_label_of;
use self::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::timeline::{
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

fn stage_of(stage: &'static Stage, step: u32) -> Element {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day_label = day_label_of(stage.day);
    rsx! {
        TimelineItem {
            key: "{stage.day}",
            step,
            role: "listitem",
            aria_current: current,
            class: ROW,
            TimelineHeader {
                TimelineIndicator { class: UNDER_THE_DATE }
                TimelineSeparator { class: UNDER_THE_DATE }
                TimelineDate { "datetime": stage.day, class: DATE_ABOVE_THE_RAIL, "{day_label}" }
                TimelineTitle {
                    "{stage.title}"
                    StepStateNote { state }
                }
            }
            TimelineContent { "{stage.note}" }
        }
    }
}

#[component]
fn OpeningPlan(orientation: Orientation) -> Element {
    rsx! {
        Timeline {
            default_value: DONE_COUNT,
            orientation,
            role: "list",
            aria_label: "Juniper Health clinic opening",
            for (stage, step) in CLINIC_OPENING.iter().zip(1u32..) {
                {stage_of(stage, step)}
            }
        }
    }
}

/// A clinic opening plan that lies along a line when its piece is wide and
/// stacks when it is narrow.
#[component]
pub fn Timeline12() -> Element {
    rsx! {
        ByWidth {
            narrow: rsx! {
                OpeningPlan { orientation: Orientation::Vertical }
            },
            wide: rsx! {
                OpeningPlan { orientation: Orientation::Horizontal }
            },
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
