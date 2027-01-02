use gpui::Role;
use ndekoui_gpui::icons::{BoxIcon, HomeIcon, Icon, ReceiptIcon, RouteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

use super::parts::ago_time::AgoTime;
use super::parts::markers::{marker_look, marker_rail_look, marker_row_look};
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};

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

fn icon_tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
        .scale(0.9)
        .border_0()
        .group_data("timeline-item", "completed", |look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
                .scale(1.0)
        })
}

fn icon_tile_looks() -> Look {
    cn([marker_look(), icon_tile_look()])
}

fn order_event_of(order_event: &'static OrderEvent, step: u32) -> AnyElement {
    let state = step_state_of(step, DONE_COUNT);
    let current = current_step_of(state);
    let glyph = (order_event.icon)
        .draw()
        .look(Look::new().size_3p5())
        .into_any_element();
    TimelineItem::new()
        .key(order_event.title)
        .look(marker_row_look())
        .step(step)
        .role(Role::ListItem)
        .when_some(current, |parent, text| parent.aria_current(text))
        .child(
            TimelineHeader::new()
                .child(
                    TimelineIndicator::new()
                        .look(icon_tile_looks())
                        .child(glyph),
                )
                .child(TimelineSeparator::new().look(marker_rail_look()))
                .child(
                    TimelineTitle::new()
                        .look(Look::new().mt_0p5())
                        .child(order_event.title)
                        .child(StepStateNote::new(state)),
                ),
        )
        .child(
            TimelineContent::new()
                .child(order_event.detail)
                .when_some(order_event.at, |parent, at| {
                    parent.child(AgoTime::new().look(Look::new().mt_2()).at(at))
                }),
        )
        .into_any_element()
}

pub struct Timeline06 {
    key: Key,
}

component!(Timeline06);
ndekoui_gpui::default_new!(Timeline06);

#[allow(dead_code)]
impl Timeline06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Timeline::new()
            .look(Look::new().var("marker", rems(1.5)))
            .default_value(DONE_COUNT)
            .role(Role::List)
            .aria_label("Oatfield order OF-20931")
            .children(
                ORDER
                    .iter()
                    .zip(1u32..)
                    .map(|(order_event, step)| order_event_of(order_event, step)),
            )
    }
}
