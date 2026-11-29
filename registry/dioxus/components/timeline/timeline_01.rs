use dioxus::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator, TimelineTitle,
};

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

const DOT: &str = concat!(
    "border-foreground/15 scale-75 transition-[background-color,border-color,scale] duration-200 ease-out-strong ",
    "group-data-completed/timeline-item:border-primary group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:scale-100 group-data-completed/timeline-item:duration-300",
);

/// Milestone titles on a vertical line, the first three done.
#[component]
pub fn Timeline01() -> Element {
    let number_value = 3u32;
    rsx! {
        Timeline { default_value: number_value,
            for item in ITEMS.iter() {
                TimelineItem { key: "{item.id}", step: item.id,
                    TimelineHeader {
                        TimelineSeparator { class: "bg-foreground/10" }
                        TimelineTitle { class: "-mt-0.5", "{item.title}" }
                        TimelineIndicator { class: DOT }
                    }
                }
            }
        }
    }
}
