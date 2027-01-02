use gpui::Role;
use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

use super::parts::by_width::ByWidth;
use super::parts::dates::day_label_of;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};

#[derive(Clone)]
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

fn closer_rows_when_stacked_look() -> Look {
    Look::new().group_data("timeline", "orientation=vertical", |look| {
        look.not_last(|look| look.pb_6())
    })
}

fn stage_of(stage: &'static Stage, step: u32) -> AnyElement {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day_label = day_label_of(stage.day);
    TimelineItem::new()
        .key(stage.day)
        .look(closer_rows_when_stacked_look())
        .step(step)
        .role(Role::ListItem)
        .when_some(current, |parent, text| parent.aria_current(text))
        .child(
            TimelineHeader::new()
                .child(TimelineIndicator::new())
                .child(TimelineSeparator::new())
                .child(TimelineDate::new().child(day_label))
                .child(
                    TimelineTitle::new()
                        .child(stage.title)
                        .child(StepStateNote::new(state)),
                ),
        )
        .child(TimelineContent::new().child(stage.note))
        .into_any_element()
}

struct Schedule {
    key: Key,
    orientation: Orientation,
}

component!(Schedule);

impl Schedule {
    #[track_caller]
    pub fn new(orientation: Orientation) -> Self {
        Self {
            key: Key::here(),
            orientation,
        }
    }
}

impl RenderOnce for Schedule {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { orientation, .. } = self;

        Timeline::new()
            .default_value(DONE_COUNT)
            .orientation(orientation)
            .role(Role::List)
            .aria_label("Solway Books launch schedule")
            .children(
                BOOK_LAUNCH
                    .iter()
                    .zip(1u32..)
                    .map(|(stage, step)| stage_of(stage, step)),
            )
    }
}

pub struct Timeline11 {
    key: Key,
}

component!(Timeline11);
ndekoui_gpui::default_new!(Timeline11);

#[allow(dead_code)]
impl Timeline11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ByWidth::new()
            .narrow(Schedule::new(Orientation::Vertical).into_any_element())
            .wide(Schedule::new(Orientation::Horizontal).into_any_element())
    }
}
