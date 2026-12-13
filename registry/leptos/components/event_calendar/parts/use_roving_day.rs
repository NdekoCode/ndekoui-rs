//! One tab stop for a grid of days: the arrow keys move by day and week,
//! Home and End go to the ends of the week, Page Up and Page Down move by
//! month, and focus follows.

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

use super::calendar_time::{Moment, add_days, add_months, day_of, is_same_day, start_of};
use super::constants::WEEK_STARTS_ON;
use super::navigation::day_key_of;

fn moved_day_of(day: Moment, key: &str) -> Option<Moment> {
    match key {
        "ArrowLeft" => Some(add_days(day, -1)),
        "ArrowRight" => Some(add_days(day, 1)),
        "ArrowUp" => Some(add_days(day, -7)),
        "ArrowDown" => Some(add_days(day, 7)),
        "Home" => {
            let week_start = day_of(day).start_of_week(WEEK_STARTS_ON);
            Some(start_of(week_start))
        }
        "End" => {
            let week_end = day_of(day).end_of_week(WEEK_STARTS_ON);
            Some(start_of(week_end))
        }
        "PageUp" => Some(add_months(day, -1)),
        "PageDown" => Some(add_months(day, 1)),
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

/// Moves focus to the day button of `day`, once the grid shows it.
fn focus_day(day: Moment) {
    let key = day_key_of(day);
    let selector = format!("[data-day=\"{key}\"]");
    let found = document().query_selector(&selector);
    let Some(target) = found.ok().flatten() else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// The day that holds the tab stop of a grid of days.
#[derive(Clone, Copy)]
pub struct RovingDay {
    stored_day: RwSignal<Option<Moment>>,
    should_focus: StoredValue<bool>,
    default_day: Signal<Moment>,
    first_day: Signal<Moment>,
    last_day: Signal<Moment>,
}

impl RovingDay {
    /// The day that holds the tab stop: the remembered one while it lies in the grid.
    pub fn active_day(&self) -> Moment {
        let first_day = self.first_day.get();
        let last_day = self.last_day.get();
        let default_day = clamped_day_of(self.default_day.get(), first_day, last_day);
        let Some(stored_day) = self.stored_day.get() else {
            return default_day;
        };
        if !is_within_range(stored_day, first_day, last_day) {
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
        self.stored_day.set(Some(day));
    }

    /// Moves the tab stop with the key pressed on a day button.
    pub fn handle_key_down(&self, key_event: ev::KeyboardEvent) {
        let active_day = self.active_day();
        let key = key_event.key();
        let Some(moved_day) = moved_day_of(active_day, &key) else {
            return;
        };
        key_event.prevent_default();
        let next_day = clamped_day_of(moved_day, self.first_day.get(), self.last_day.get());
        if is_same_day(next_day, active_day) {
            return;
        }
        self.should_focus.set_value(true);
        self.stored_day.set(Some(next_day));
    }
}

pub fn use_roving_day(
    default_day: Signal<Moment>,
    first_day: Signal<Moment>,
    last_day: Signal<Moment>,
) -> RovingDay {
    let roving = RovingDay {
        stored_day: RwSignal::new(None),
        should_focus: StoredValue::new(false),
        default_day,
        first_day,
        last_day,
    };
    // Effects run after the page has drawn the new tab stop.
    Effect::new(move |_| {
        let active_day = roving.active_day();
        if !roving.should_focus.get_value() {
            return;
        }
        roving.should_focus.set_value(false);
        focus_day(active_day);
    });
    roving
}
