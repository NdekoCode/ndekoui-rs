use leptos::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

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

const DOT: &str = concat!(
    "border-foreground/15 scale-75 transition-[background-color,border-color,scale] duration-200 ease-out-strong ",
    "group-data-completed/timeline-item:border-primary group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:scale-100 group-data-completed/timeline-item:duration-300",
);

const ALTERNATING_ITEM: &str = concat!(
    "w-[calc(50%-1.5rem)] odd:ms-auto even:text-right ",
    "even:group-data-[orientation=vertical]/timeline:ms-0 even:group-data-[orientation=vertical]/timeline:me-8 ",
    "even:group-data-[orientation=vertical]/timeline:[&_[data-slot=timeline-indicator]]:-right-6 even:group-data-[orientation=vertical]/timeline:[&_[data-slot=timeline-indicator]]:left-auto even:group-data-[orientation=vertical]/timeline:[&_[data-slot=timeline-indicator]]:translate-x-1/2 ",
    "even:group-data-[orientation=vertical]/timeline:[&_[data-slot=timeline-separator]]:-right-6 even:group-data-[orientation=vertical]/timeline:[&_[data-slot=timeline-separator]]:left-auto even:group-data-[orientation=vertical]/timeline:[&_[data-slot=timeline-separator]]:translate-x-1/2",
);

fn item_of(item: &'static Item) -> impl IntoView + use<> {
    let number_value = item.id;
    let text = item.date;
    let text_2 = item.title;
    view! {
        <TimelineItem step=number_value class=ALTERNATING_ITEM>
            <TimelineHeader>
                <TimelineSeparator class="bg-foreground/10" />
                <TimelineDate>{text}</TimelineDate>
                <TimelineTitle>{text_2}</TimelineTitle>
                <TimelineIndicator class=DOT />
            </TimelineHeader>
        </TimelineItem>
    }
}

/// Milestones on both sides of a centred line.
#[component]
pub fn Timeline08() -> impl IntoView {
    let items = move || {
        let items = ITEMS.iter().map(item_of);
        items.collect_view()
    };
    let number_value = 3u32;
    view! { <Timeline default_value=number_value class="w-full">{items}</Timeline> }
}
