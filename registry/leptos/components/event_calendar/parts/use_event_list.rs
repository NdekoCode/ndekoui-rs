use leptos::prelude::*;

use super::types::CalendarEvent;

#[derive(Clone, Copy)]
pub struct EventList {
    pub events: Signal<Vec<CalendarEvent>>,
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
    let events = RwSignal::new(initial_events());
    let add = Callback::new(move |event: CalendarEvent| {
        events.update(|events| events.push(event));
    });
    let update = Callback::new(move |updated_event: CalendarEvent| {
        events.update(|events| replace_event(events, updated_event));
    });
    let delete = Callback::new(move |event_id: String| {
        events.update(|events| events.retain(|event| event.id != event_id));
    });
    EventList {
        events: events.into(),
        add,
        update,
        delete,
    }
}
