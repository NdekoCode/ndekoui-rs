use std::sync::atomic::{AtomicU64, Ordering};

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{ToastAction, ToastOptions, ToastPosition};

use super::calendar_time::{HOUR_MS, Moment, compact_clock_label, short_weekday_month_day};
use super::constants::DEFAULT_EVENT_COLOR;
use super::types::CalendarEvent;
use super::use_event_list::EventList;
use super::utils::snap_to_quarter_hour;

static NEXT_EVENT_NUMBER: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, PartialEq)]
pub struct EventEditor {
    pub list: EventList,
    pub is_open: Signal<bool>,
    pub event: Signal<Option<CalendarEvent>>,
    pub session: Signal<u64>,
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
        let shown_event = self.event;
        let session = self.session;
        let is_open = self.is_open;
        shown_event.set(event);
        let next_session = *session.peek() + 1;
        session.set(next_session);
        is_open.set(true);
    }

    pub fn close(&self) {
        let is_open = self.is_open;
        is_open.set(false);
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
            self.list.add.call(added);
            notify(message, &event, None);
            self.close();
            return;
        }
        let message = format!("Saved \"{}\"", event.title);
        self.list.update.call(event.clone());
        notify(message, &event, None);
        self.close();
    }

    pub fn remove(&self, event_id: &str) {
        let events = self.list.events;
        let deleted_event = events
            .peek()
            .iter()
            .find(|event| event.id == event_id)
            .cloned();
        self.list.delete.call(event_id.to_string());
        self.close();
        let Some(deleted_event) = deleted_event else {
            return;
        };
        let message = format!("Deleted \"{}\"", deleted_event.title);
        let list = self.list.clone();
        let restored = deleted_event.clone();
        let undo = ToastAction::new("Undo", move |_| list.add.call(restored.clone()));
        notify(message, &deleted_event, Some(undo));
    }
}

#[track_caller]
pub fn use_event_editor(window: &mut Window, cx: &mut App, list: EventList) -> EventEditor {
    EventEditor {
        list,
        is_open: use_signal(window, cx, || false),
        event: use_signal(window, cx, || None),
        session: use_signal(window, cx, || 0),
    }
}
