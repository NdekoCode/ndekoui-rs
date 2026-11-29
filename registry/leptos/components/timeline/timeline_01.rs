use leptos::prelude::*;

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

fn item_of(item: &'static Item) -> impl IntoView + use<> {
    let number_value = item.id;
    let text = item.title;
    view! {
        <TimelineItem step=number_value>
            <TimelineHeader>
                <TimelineSeparator class="bg-foreground/10" />
                <TimelineTitle class="-mt-0.5">{text}</TimelineTitle>
                <TimelineIndicator class=DOT />
            </TimelineHeader>
        </TimelineItem>
    }
}

/// Milestone titles on a vertical line, the first three done.
#[component]
pub fn Timeline01() -> impl IntoView {
    let items = move || {
        let items = ITEMS.iter().map(item_of);
        items.collect_view()
    };
    let number_value = 3u32;
    view! { <Timeline default_value=number_value>{items}</Timeline> }
}
