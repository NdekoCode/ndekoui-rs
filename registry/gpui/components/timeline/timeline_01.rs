use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator, TimelineTitle,
};

#[derive(Clone)]
struct Item {
    id: u32,
    title: &'static str,
}

const ITEMS: [Item; 4] = [
    Item {
        id: 1,
        title: "Project kickoff",
    },
    Item {
        id: 2,
        title: "Design phase",
    },
    Item {
        id: 3,
        title: "Development sprint",
    },
    Item {
        id: 4,
        title: "Testing and deployment",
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

pub struct Timeline01 {
    key: Key,
}

component!(Timeline01);
ndekoui_gpui::default_new!(Timeline01);

#[allow(dead_code)]
impl Timeline01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let number_value = 3u32;
        Timeline::new()
            .default_value(number_value)
            .children(ITEMS.iter().map(|item| {
                TimelineItem::new()
                    .key(item.id.to_string())
                    .step(item.id)
                    .child(
                        TimelineHeader::new()
                            .child(
                                TimelineSeparator::new()
                                    .look(Look::new().bg(theme().foreground.opacity(0.1))),
                            )
                            .child(
                                TimelineTitle::new()
                                    .look(Look::new().mt_neg_0p5())
                                    .child(item.title),
                            )
                            .child(TimelineIndicator::new().look(dot_look())),
                    )
            }))
    }
}
