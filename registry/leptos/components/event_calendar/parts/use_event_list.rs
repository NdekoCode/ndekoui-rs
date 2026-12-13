//! The events kept in local state.

use leptos::prelude::*;

use super::types::CalendarEvent;

/// Events kept in local state, with the three changes the calendar makes.
#[derive(Clone, Copy)]
pub struct EventList {
    pub events: RwSignal<Vec<CalendarEvent>>,
}

impl EventList {
    pub fn add(&self, event: CalendarEvent) {
        self.events.update(|events| events.push(event));
    }

    pub fn update(&self, updated_event: CalendarEvent) {
        self.events.update(|events| {
            for event in events.iter_mut() {
                if event.id == updated_event.id {
                    *event = updated_event.clone();
                }
            }
        });
    }

    pub fn delete(&self, event_id: &str) {
        self.events
            .update(|events| events.retain(|event| event.id != event_id));
    }
}

/// The events `initial_events` builds, kept in local state.
pub fn use_event_list(initial_events: fn() -> Vec<CalendarEvent>) -> EventList {
    let events = RwSignal::new(initial_events());
    EventList { events }
}
