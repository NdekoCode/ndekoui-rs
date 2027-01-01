use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use super::calendar_time::{Moment, add_days, add_months, day_of, is_same_day, start_of};
use super::constants::WEEK_STARTS_ON;
use super::navigation::day_key_of;

fn moved_day_of(day: Moment, key: &WebKey) -> Option<Moment> {
    match key {
        WebKey::ArrowLeft => Some(add_days(day, -1)),
        WebKey::ArrowRight => Some(add_days(day, 1)),
        WebKey::ArrowUp => Some(add_days(day, -7)),
        WebKey::ArrowDown => Some(add_days(day, 7)),
        WebKey::Home => {
            let week_start = day_of(day).start_of_week(WEEK_STARTS_ON);
            Some(start_of(week_start))
        }
        WebKey::End => {
            let week_end = day_of(day).end_of_week(WEEK_STARTS_ON);
            Some(start_of(week_end))
        }
        WebKey::PageUp => Some(add_months(day, -1)),
        WebKey::PageDown => Some(add_months(day, 1)),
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

#[derive(Clone, Copy, PartialEq)]
pub struct RovingDay {
    stored_day: Signal<Option<Moment>>,
    should_focus: Signal<bool>,
    default_day: Moment,
    first_day: Moment,
    last_day: Moment,
}

impl RovingDay {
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
        let stored_day = self.stored_day;
        stored_day.set(Some(day));
    }

    pub fn handle_key_down(&self, key_event: KeyDownEvent) {
        let active_day = self.active_day();
        let key = html::key_of(&key_event);
        let Some(moved_day) = moved_day_of(active_day, &key) else {
            return;
        };
        prevent_default();
        let next_day = clamped_day_of(moved_day, self.first_day, self.last_day);
        if is_same_day(next_day, active_day) {
            return;
        }
        let should_focus = self.should_focus;
        let stored_day = self.stored_day;
        should_focus.set(true);
        stored_day.set(Some(next_day));
    }
}

#[track_caller]
pub fn use_roving_day(
    window: &mut Window,
    cx: &mut App,
    default_day: Moment,
    first_day: Moment,
    last_day: Moment,
) -> RovingDay {
    let stored_day = use_signal(window, cx, || None);
    let should_focus = use_signal(window, cx, || false);
    use_effect(window, cx, {
        let should_focus = should_focus.clone();
        let stored_day = stored_day.clone();
        move || {
            let Some(day) = stored_day() else {
                return;
            };
            if !*should_focus.peek() {
                return;
            }
            should_focus.set(false);
            let key = day_key_of(day);
            page::focus_on(&format!("[data-day=\"{key}\"]"));
        }
    });
    RovingDay {
        stored_day,
        should_focus,
        default_day,
        first_day,
        last_day,
    }
}
