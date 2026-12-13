//! An event block in a grid slot. Moving it by dragging is not drawn: a click opens it.

use leptos::ev;
use leptos::prelude::*;

use super::event_item::EventItem;
use super::types::{CalendarEvent, CalendarView};

fn height_style_of(height: Option<f64>) -> String {
    let Some(height) = height else {
        return "height:auto".to_string();
    };
    format!("height:{height}px")
}

/// An event block in a grid slot, at a fixed height on the hour grid.
#[component]
pub fn DraggableEvent(
    event: CalendarEvent,
    view: CalendarView,
    #[prop(optional)] show_time: bool,
    #[prop(into)] on_click: Callback<ev::MouseEvent>,
    #[prop(optional)] height: Option<f64>,
    #[prop(default = true)] is_first_day: bool,
    #[prop(default = true)] is_last_day: bool,
) -> impl IntoView {
    let style = height_style_of(height);
    view! {
        <div style=style class="touch-none">
            <EventItem
                event=event
                view=view
                show_time=show_time
                is_first_day=is_first_day
                is_last_day=is_last_day
                on_click=on_click
            />
        </div>
    }
}
