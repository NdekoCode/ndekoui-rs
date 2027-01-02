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

fn row_look() -> Look {
    Look::new()
        .group_data("timeline", "orientation=horizontal", |look| look.mt_0())
        .group_data("timeline", "orientation=vertical", |look| {
            look.not_last(|look| look.pb_6())
        })
}

fn under_the_date_look() -> Look {
    Look::new().group_data("timeline", "orientation=horizontal", |look| look.top_8())
}

fn date_above_the_rail_look() -> Look {
    Look::new().group_data("timeline", "orientation=horizontal", |look| look.mb_10())
}

fn stage_of(stage: &'static Stage, step: u32) -> AnyElement {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day_label = day_label_of(stage.day);
    TimelineItem::new()
        .key(stage.day)
        .look(row_look())
        .step(step)
        .role(Role::ListItem)
        .when_some(current, |parent, text| parent.aria_current(text))
        .child(
            TimelineHeader::new()
                .child(TimelineIndicator::new().look(under_the_date_look()))
                .child(TimelineSeparator::new().look(under_the_date_look()))
                .child(
                    TimelineDate::new()
                        .look(date_above_the_rail_look())
                        .child(day_label),
                )
                .child(
                    TimelineTitle::new()
                        .child(stage.title)
                        .child(StepStateNote::new(state)),
                ),
        )
        .child(TimelineContent::new().child(stage.note))
        .into_any_element()
}

struct OpeningPlan {
    key: Key,
    orientation: Orientation,
}

component!(OpeningPlan);

impl OpeningPlan {
    #[track_caller]
    pub fn new(orientation: Orientation) -> Self {
        Self {
            key: Key::here(),
            orientation,
        }
    }
}

impl RenderOnce for OpeningPlan {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { orientation, .. } = self;

        Timeline::new()
            .default_value(DONE_COUNT)
            .orientation(orientation)
            .role(Role::List)
            .aria_label("Juniper Health clinic opening")
            .children(
                CLINIC_OPENING
                    .iter()
                    .zip(1u32..)
                    .map(|(stage, step)| stage_of(stage, step)),
            )
    }
}

pub struct Timeline12 {
    key: Key,
}

component!(Timeline12);
ndekoui_gpui::default_new!(Timeline12);

#[allow(dead_code)]
impl Timeline12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ByWidth::new()
            .narrow(OpeningPlan::new(Orientation::Vertical).into_any_element())
            .wide(OpeningPlan::new(Orientation::Horizontal).into_any_element())
    }
}
