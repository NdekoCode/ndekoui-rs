use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

use super::parts::dates::day_label_of;
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};

#[derive(Clone)]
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

fn row_beside_its_date_look() -> Look {
    Look::new().at_container(px(448.0), |look| {
        look.group_data("timeline", "orientation=vertical", |look| {
            look.ml(rems(9.0))
        })
    })
}

fn date_in_the_column_look() -> Look {
    Look::new().at_container(px(448.0), |look| {
        look.absolute()
            .right_full()
            .mr_12()
            .mb_0()
            .w_24()
            .text_right()
    })
}

fn milestone_of(milestone: &'static Milestone, step: u32) -> AnyElement {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let day_label = day_label_of(milestone.day);
    TimelineItem::new()
        .key(milestone.day)
        .look(row_beside_its_date_look())
        .step(step)
        .role(Role::ListItem)
        .when_some(current, |parent, text| parent.aria_current(text))
        .child(
            TimelineHeader::new()
                .child(TimelineIndicator::new())
                .child(TimelineSeparator::new())
                .child(
                    TimelineDate::new()
                        .look(date_in_the_column_look())
                        .child(day_label),
                )
                .child(
                    TimelineTitle::new()
                        .look(Look::new().at_container(px(448.0), |look| look.mt_neg_0p5()))
                        .child(milestone.title)
                        .child(StepStateNote::new(state)),
                ),
        )
        .child(TimelineContent::new().child(milestone.note))
        .into_any_element()
}

pub struct Timeline02 {
    key: Key,
}

component!(Timeline02);
ndekoui_gpui::default_new!(Timeline02);

#[allow(dead_code)]
impl Timeline02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Timeline::new()
            .look(Look::new().container().w_full())
            .default_value(DONE_COUNT)
            .role(Role::List)
            .aria_label("Wrenfield autumn release")
            .children(
                RELEASE
                    .iter()
                    .zip(1u32..)
                    .map(|(milestone, step)| milestone_of(milestone, step)),
            )
    }
}
