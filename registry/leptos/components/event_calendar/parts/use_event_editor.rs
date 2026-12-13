//! The state behind the event dialog: which event is open, and what saving
//! and deleting do, each confirmed by a toast. Deleting can be undone from the toast.

use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions, ToastPosition};

use super::calendar_time::{HOUR_MS, Moment, compact_clock_label, short_weekday_month_day};
use super::constants::DEFAULT_EVENT_COLOR;
use super::types::CalendarEvent;
use super::use_event_list::EventList;
use super::utils::snap_to_quarter_hour;

static NEXT_EVENT_NUMBER: AtomicU64 = AtomicU64::new(1);

/// The dialog's state: open or not, the event it shows, and a number that
/// changes on every opening so the form starts from that event.
#[derive(Clone, Copy)]
pub struct EventEditor {
    pub list: EventList,
    pub is_open: RwSignal<bool>,
    pub event: RwSignal<Option<CalendarEvent>>,
    pub session: RwSignal<u64>,
}

fn new_event_id() -> String {
    let number = NEXT_EVENT_NUMBER.fetch_add(1, Ordering::Relaxed);
    format!("event-{number}")
}

fn draft_at(start_time: Moment) -> CalendarEvent {
    let start = snap_to_quarter_hour(start_time);
    let end = start + HOUR_MS;
    CalendarEvent {
        id: String::new(),
        title: String::new(),
        description: String::new(),
        start,
        end,
        all_day: false,
        color: DEFAULT_EVENT_COLOR,
        location: String::new(),
    }
}

fn when_of(event: &CalendarEvent) -> String {
    let day = short_weekday_month_day(event.start);
    if event.all_day {
        return day;
    }
    let clock = compact_clock_label(event.start);
    format!("{day}, {clock}")
}

fn notify(message: String, event: &CalendarEvent, undo: Option<ToastAction>) {
    let mut options = ToastOptions::new()
        .description(when_of(event))
        .position(ToastPosition::BottomLeft);
    if let Some(undo) = undo {
        options = options.action(undo);
    }
    toast::message(message, options);
}

impl EventEditor {
    fn open(&self, event: Option<CalendarEvent>) {
        self.event.set(event);
        self.session.update(|session| *session += 1);
        self.is_open.set(true);
    }

    pub fn close(&self) {
        self.is_open.set(false);
    }

    pub fn open_event(&self, event: CalendarEvent) {
        self.open(Some(event));
    }

    pub fn open_new_event(&self, start_time: Moment) {
        let draft = draft_at(start_time);
        self.open(Some(draft));
    }

    pub fn save(&self, event: CalendarEvent) {
        if event.id.is_empty() {
            let message = format!("Added \"{}\"", event.title);
            let added = CalendarEvent {
                id: new_event_id(),
                ..event.clone()
            };
            self.list.add.run(added);
            notify(message, &event, None);
            self.close();
            return;
        }
        let message = format!("Saved \"{}\"", event.title);
        self.list.update.run(event.clone());
        notify(message, &event, None);
        self.close();
    }

    pub fn remove(&self, event_id: &str) {
        let deleted_event = self
            .list
            .events
            .with_untracked(|events| events.iter().find(|event| event.id == event_id).cloned());
        self.list.delete.run(event_id.to_string());
        self.close();
        let Some(deleted_event) = deleted_event else {
            return;
        };
        let message = format!("Deleted \"{}\"", deleted_event.title);
        let list = self.list;
        let restored = deleted_event.clone();
        let undo = ToastAction::new("Undo", move |_| list.add.run(restored.clone()));
        notify(message, &deleted_event, Some(undo));
    }
}

pub fn use_event_editor(list: EventList) -> EventEditor {
    EventEditor {
        list,
        is_open: RwSignal::new(false),
        event: RwSignal::new(None),
        session: RwSignal::new(0),
    }
}
