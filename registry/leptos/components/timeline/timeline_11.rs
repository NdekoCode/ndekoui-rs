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
            class=CLOSER_ROWS_WHEN_STACKED
        >
            <TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineDate attr:datetime=day>{day_label}</TimelineDate>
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
fn Schedule(orientation: Orientation) -> impl IntoView {
    let stages = move || {
        let stages = BOOK_LAUNCH.iter().zip(1u32..);
        let stages = stages.map(|(stage, step)| stage_of(stage, step));
        stages.collect_view()
    };
    view! {
        <Timeline
            default_value=DONE_COUNT
            orientation=orientation
            attr:role="list"
            attr:aria-label="Solway Books launch schedule"
        >
            {stages}
        </Timeline>
    }
}

/// A launch schedule that lies along a line when its piece is wide and
/// stacks when it is narrow.
#[component]
pub fn Timeline11() -> impl IntoView {
    let narrow = move || view! { <Schedule orientation=Orientation::Vertical /> };
    let wide = move || view! { <Schedule orientation=Orientation::Horizontal /> };
    view! { <ByWidth narrow=narrow wide=wide /> }
}
