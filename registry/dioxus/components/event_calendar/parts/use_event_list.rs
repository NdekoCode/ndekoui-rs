//! The events kept in local state.

use dioxus::prelude::*;

use super::types::CalendarEvent;

/// Events and the three changes the calendar makes to them. `use_event_list`
/// keeps them in local state; a parent that filters them passes its own.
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

/// The events `initial_events` builds, kept in local state.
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
