use ndekoui_gpui::prelude::*;

use super::types::CalendarEvent;

#[derive(Clone, PartialEq)]
pub struct EventList {
    pub events: ReadSignal<Vec<CalendarEvent>>,
    pub add: Callback<CalendarEvent>,
    pub update: Callback<CalendarEvent>,
    pub delete: Callback<String>,
}

fn replace_event(events: &mut [CalendarEvent], updated_event: CalendarEvent) {
    for event in events.iter_mut() {
        if event.id == updated_event.id {
            *event = updated_event.clone();
        }
    }
}

#[track_caller]
pub fn use_event_list(
    window: &mut Window,
    cx: &mut App,
    initial_events: fn() -> Vec<CalendarEvent>,
) -> EventList {
    let events = use_signal(window, cx, initial_events);
    let read_events = use_hook(window, cx, || ReadSignal::from(events));
    let add = use_callback(window, cx, {
        let events = events.clone();
        move |event: CalendarEvent| {
            events.write().push(event);
        }
    });
    let update = use_callback(window, cx, {
        let events = events.clone();
        move |updated_event: CalendarEvent| {
            replace_event(&mut events.write(), updated_event);
        }
    });
    let delete = use_callback(window, cx, move |event_id: String| {
        events.write().retain(|event| event.id != event_id);
    });
    EventList {
        events: read_events,
        add,
        update,
        delete,
    }
}
