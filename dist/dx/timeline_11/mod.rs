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

const BOOK_LAUNCH: [Stage; 4] = [
    Stage {
        day: "2026-09-14",
        title: "Final manuscript",
        note: "Edits signed off",
    },
    Stage {
        day: "2026-10-05",
        title: "Proofs",
        note: "Two rounds read",
    },
    Stage {
        day: "2026-10-26",
        title: "Printing",
        note: "First run on press",
    },
    Stage {
        day: "2026-11-19",
        title: "Launch night",
        note: "Reading at the shop",
    },
];

const DONE_COUNT: u32 = 3;

const CLOSER_ROWS_WHEN_STACKED: &str = "group-data-[orientation=vertical]/timeline:not-last:pb-6";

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
            class: CLOSER_ROWS_WHEN_STACKED,
            TimelineHeader {
                TimelineIndicator {}
                TimelineSeparator {}
                TimelineDate { "datetime": stage.day, "{day_label}" }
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
fn Schedule(orientation: Orientation) -> Element {
    rsx! {
        Timeline {
            default_value: DONE_COUNT,
            orientation,
            role: "list",
            aria_label: "Solway Books launch schedule",
            for (stage, step) in BOOK_LAUNCH.iter().zip(1u32..) {
                {stage_of(stage, step)}
            }
        }
    }
}

/// A launch schedule that lies along a line when its piece is wide and
/// stacks when it is narrow.
#[component]
pub fn Timeline11() -> Element {
    rsx! {
        ByWidth {
            narrow: rsx! {
                Schedule { orientation: Orientation::Vertical }
            },
            wide: rsx! {
                Schedule { orientation: Orientation::Horizontal }
            },
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
