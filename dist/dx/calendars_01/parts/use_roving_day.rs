//! One tab stop for a grid of days: the arrow keys move by day and week,
//! Home and End go to the ends of the week, Page Up and Page Down move by
//! month, and focus follows.

use dioxus::prelude::*;

use super::calendar_time::{Moment, add_days, add_months, day_of, is_same_day, start_of};
use super::constants::WEEK_STARTS_ON;
use super::navigation::day_key_of;

const KEY_SLOT: &str = "__KEY__";

const FOCUS_DAY: &str = "document.querySelector('[data-day=\"__KEY__\"]')?.focus();";

fn moved_day_of(day: Moment, key: &Key) -> Option<Moment> {
    match key {
        Key::ArrowLeft => Some(add_days(day, -1)),
        Key::ArrowRight => Some(add_days(day, 1)),
        Key::ArrowUp => Some(add_days(day, -7)),
        Key::ArrowDown => Some(add_days(day, 7)),
        Key::Home => {
            let week_start = day_of(day).start_of_week(WEEK_STARTS_ON);
            Some(start_of(week_start))
        }
        Key::End => {
            let week_end = day_of(day).end_of_week(WEEK_STARTS_ON);
            Some(start_of(week_end))
        }
        Key::PageUp => Some(add_months(day, -1)),
        Key::PageDown => Some(add_months(day, 1)),
        _ => None,
    }
}

fn clamped_day_of(day: Moment, first_day: Moment, last_day: Moment) -> Moment {
    if day < first_day {
        return first_day;
    }
    if day > last_day {
        return last_day;
    }
    day
}

fn is_within_range(day: Moment, first_day: Moment, last_day: Moment) -> bool {
    let is_before_range = day < first_day;
    let is_after_range = day > last_day;
    !is_before_range && !is_after_range
}

/// The day that holds the tab stop of a grid of days.
#[derive(Clone, Copy, PartialEq)]
pub struct RovingDay {
    stored_day: Signal<Option<Moment>>,
    should_focus: Signal<bool>,
    default_day: Moment,
    first_day: Moment,
    last_day: Moment,
}

impl RovingDay {
    /// The day that holds the tab stop: the remembered one while it lies in the grid.
    pub fn active_day(&self) -> Moment {
        let default_day = clamped_day_of(self.default_day, self.first_day, self.last_day);
        let stored_day = self.stored_day;
        let Some(stored_day) = stored_day() else {
            return default_day;
        };
        if !is_within_range(stored_day, self.first_day, self.last_day) {
            return default_day;
        }
        stored_day
    }

    pub fn tab_index_of(&self, day: Moment) -> i32 {
        if is_same_day(day, self.active_day()) {
            return 0;
        }
        -1
    }

    pub fn remember_day(&self, day: Moment) {
        let mut stored_day = self.stored_day;
        stored_day.set(Some(day));
    }

    /// Moves the tab stop with the key pressed on a day button.
    pub fn handle_key_down(&self, key_event: KeyboardEvent) {
        let active_day = self.active_day();
        let key = key_event.key();
        let Some(moved_day) = moved_day_of(active_day, &key) else {
            return;
        };
        key_event.prevent_default();
        let next_day = clamped_day_of(moved_day, self.first_day, self.last_day);
        if is_same_day(next_day, active_day) {
            return;
        }
        let mut should_focus = self.should_focus;
        let mut stored_day = self.stored_day;
        should_focus.set(true);
        stored_day.set(Some(next_day));
    }
}

pub fn use_roving_day(default_day: Moment, first_day: Moment, last_day: Moment) -> RovingDay {
    let stored_day = use_signal(|| None);
    let mut should_focus = use_signal(|| false);
    // Effects run after the page has drawn the new tab stop.
    use_effect(move || {
        let Some(day) = stored_day() else {
            return;
        };
        if !*should_focus.peek() {
            return;
        }
        should_focus.set(false);
        let key = day_key_of(day);
        let script = FOCUS_DAY.replace(KEY_SLOT, &key);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    });
    RovingDay {
        stored_day,
        should_focus,
        default_day,
        first_day,
        last_day,
    }
}
