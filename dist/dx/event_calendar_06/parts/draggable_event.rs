use dioxus::prelude::*;

use super::event_item::EventItem;
use super::types::{CalendarEvent, CalendarView};

fn height_style_of(height: Option<f64>) -> String {
    let Some(height) = height else {
        return "height:auto".to_string();
    };
    format!("height:{height}px")
}

#[component]
pub fn DraggableEvent(
    event: CalendarEvent,
    view: CalendarView,
    #[props(default)] show_time: bool,
    on_click: EventHandler<MouseEvent>,
    height: Option<f64>,
    #[props(default = true)] is_first_day: bool,
    #[props(default = true)] is_last_day: bool,
) -> Element {
    let style = height_style_of(height);
    rsx! {
        div { style, class: "touch-none",
            EventItem {
                event,
                view,
                show_time,
                is_first_day,
                is_last_day,
                on_click,
            }
        }
    }
}
