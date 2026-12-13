//! The events kept in local state.

use dioxus::prelude::*;

use super::types::CalendarEvent;

/// Events kept in local state, with the three changes the calendar makes.
#[derive(Clone, Copy, PartialEq)]
pub struct EventList {
    pub events: Signal<Vec<CalendarEvent>>,
}

impl EventList {
    pub fn add(&self, event: CalendarEvent) {
        let mut events = self.events;
        events.write().push(event);
    }

    pub fn update(&self, updated_event: CalendarEvent) {
        let mut events = self.events;
        for event in events.write().iter_mut() {
            if event.id == updated_event.id {
                *event = updated_event.clone();
            }
        }
    }

    pub fn delete(&self, event_id: &str) {
        let mut events = self.events;
        events.write().retain(|event| event.id != event_id);
    }
}

/// The events `initial_events` builds, kept in local state.
pub fn use_event_list(initial_events: fn() -> Vec<CalendarEvent>) -> EventList {
    let events = use_signal(initial_events);
    EventList { events }
}
