use dioxus::prelude::*;

use super::types::CalendarEvent;

#[derive(Clone, Copy, PartialEq)]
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

pub fn use_event_list(initial_events: fn() -> Vec<CalendarEvent>) -> EventList {
    let mut events = use_signal(initial_events);
    let read_events = use_hook(|| ReadSignal::from(events));
    let add = use_callback(move |event: CalendarEvent| {
        events.write().push(event);
    });
    let update = use_callback(move |updated_event: CalendarEvent| {
        replace_event(&mut events.write(), updated_event);
    });
    let delete = use_callback(move |event_id: String| {
        events.write().retain(|event| event.id != event_id);
    });
    EventList {
        events: read_events,
        add,
        update,
        delete,
    }
}
