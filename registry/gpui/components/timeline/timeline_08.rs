use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

#[derive(Clone)]
struct Item {
    id: u32,
    date: &'static str,
    title: &'static str,
}

const ITEMS: [Item; 6] = [
    Item {
        id: 1,
        date: "Mar 15, 2024",
        title: "Project kickoff",
    },
    Item {
        id: 2,
        date: "Mar 22, 2024",
        title: "Design phase",
    },
    Item {
        id: 3,
        date: "Apr 5, 2024",
        title: "Development sprint",
    },
    Item {
        id: 4,
        date: "Apr 19, 2024",
        title: "Testing and deployment",
    },
    Item {
        id: 5,
        date: "May 3, 2024",
        title: "User training",
    },
    Item {
        id: 6,
        date: "May 17, 2024",
        title: "Project handover",
    },
];

fn dot_look() -> Look {
    Look::new()
        .border_color(theme().foreground.opacity(0.15))
        .scale(0.75)
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong)
        .group_data("timeline-item", "completed", |look| {
            look.border_color(theme().primary)
                .bg(theme().primary)
                .scale(1.0)
                .transition_duration(300)
        })
}

fn alternating_item_look() -> Look {
    Look::new()
        .w_calc(0.5, px(-24.0))
        .odd(|look| look.ml_auto())
        .even(|look| {
            look.text_right()
                .group_data("timeline", "orientation=vertical", |look| {
                    look.ml_0()
                        .mr_8()
                        .descendants("slot=timeline-indicator", |look| {
                            look.right_neg_6().left_auto().translate_x(relative(0.5))
                        })
                        .descendants("slot=timeline-separator", |look| {
                            look.right_neg_6().left_auto().translate_x(relative(0.5))
                        })
                })
        })
}

pub struct Timeline08 {
    key: Key,
}

component!(Timeline08);
ndekoui_gpui::default_new!(Timeline08);

#[allow(dead_code)]
impl Timeline08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let number_value = 3u32;
        Timeline::new()
            .look(Look::new().w_full())
            .default_value(number_value)
            .children(ITEMS.iter().map(|item| {
                TimelineItem::new()
                    .key(item.id.to_string())
                    .look(alternating_item_look())
                    .step(item.id)
                    .child(
                        TimelineHeader::new()
                            .child(
                                TimelineSeparator::new()
                                    .look(Look::new().bg(theme().foreground.opacity(0.1))),
                            )
                            .child(TimelineDate::new().child(item.date))
                            .child(TimelineTitle::new().child(item.title))
                            .child(TimelineIndicator::new().look(dot_look())),
                    )
            }))
    }
}
