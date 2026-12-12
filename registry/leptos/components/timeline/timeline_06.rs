use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, HomeIcon, Icon, IconProps, ReceiptIcon, RouteIcon};

use super::parts::ago_time::AgoTime;
use super::parts::markers::{MARKER, MARKER_RAIL, MARKER_ROW};
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

struct OrderEvent {
    title: &'static str,
    detail: &'static str,
    icon: Icon,
    at: Option<&'static str>,
}

const ORDER: [OrderEvent; 4] = [
    OrderEvent {
        title: "Order placed",
        detail: "Order OF-20931: two bags of oat granola and a tin of cocoa, 31.50 EUR.",
        icon: ReceiptIcon,
        at: Some("2026-11-11T13:00:00"),
    },
    OrderEvent {
        title: "Packed",
        detail: "Packed in the Oatfield kitchen and sealed in a paper box.",
        icon: BoxIcon,
        at: Some("2026-11-11T19:00:00"),
    },
    OrderEvent {
        title: "Out for delivery",
        detail: "On the van since this afternoon, eleven stops before yours.",
        icon: RouteIcon,
        at: Some("2026-11-12T14:10:00"),
    },
    OrderEvent {
        title: "Delivered",
        detail: "Expected today between 15:30 and 17:30, left with a neighbour if nobody is in.",
        icon: HomeIcon,
        at: None,
    },
];

const DONE_COUNT: u32 = 3;

const ICON_TILE_LOOK: &str = concat!(
    "bg-foreground/[0.06] text-muted-foreground scale-90 border-none ",
    "group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:text-primary-foreground group-data-completed/timeline-item:scale-100",
);

fn icon_tile_classes() -> String {
    format!("{MARKER} {ICON_TILE_LOOK}")
}

fn order_event_of(order_event: &'static OrderEvent, step: u32) -> impl IntoView + use<> {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let glyph = (order_event.icon)(IconProps::builder().class("size-3.5").build());
    let title = order_event.title;
    let detail = order_event.detail;
    let ago = order_event
        .at
        .map(|at| view! { <AgoTime at=at class="mt-2" /> });
    view! {
        <TimelineItem
            step=step
            attr:role="listitem"
            attr:aria-current=current
            class=MARKER_ROW
        >
            <TimelineHeader>
                <TimelineIndicator class=icon_tile_classes()>{glyph}</TimelineIndicator>
                <TimelineSeparator class=MARKER_RAIL />
                <TimelineTitle class="mt-0.5">
                    {title}
                    <StepStateNote state=state />
                </TimelineTitle>
            </TimelineHeader>
            <TimelineContent>{detail} {ago}</TimelineContent>
        </TimelineItem>
    }
}

/// An order's journey with an icon per step, three steps done.
#[component]
pub fn Timeline06() -> impl IntoView {
    let order_events = move || {
        let order_events = ORDER.iter().zip(1u32..);
        let order_events =
            order_events.map(|(order_event, step)| order_event_of(order_event, step));
        order_events.collect_view()
    };
    view! {
        <Timeline
            default_value=DONE_COUNT
            attr:role="list"
            attr:aria-label="Oatfield order OF-20931"
            class="[--marker:1.5rem]"
        >
            {order_events}
        </Timeline>
    }
}
