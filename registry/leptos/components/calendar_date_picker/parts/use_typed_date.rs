//! The state of a field that reads a typed date: the text, the date it
//! holds, a preview of the reading and the error to show.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use leptos::web_sys::js_sys;
use leptos::web_sys::js_sys::{Array, Date, Intl, Object, Reflect};
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::label_weekday;

use super::typed_date::{
    TypedDate, TypedDateOptions, TypedDateReading, describe_typed_date, format_typed_date,
    read_typed_date,
};

pub const UNREADABLE_MESSAGE: &str = "Can’t read that. Try “next fri” or “14 nov”";

const SHORT_MONTH_LABELS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// 13 November 2026, a day whose number cannot be a month, to see which
/// comes first in the page's language.
const SAMPLE_YEAR: u32 = 2026;

const SAMPLE_MONTH_INDEX: i32 = 10;

const SAMPLE_DAY: i32 = 13;

/// The days a field accepts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayLimits {
    pub min: Option<CalendarDate>,
    pub max: Option<CalendarDate>,
    /// Days of the week that cannot be picked, 0 for Sunday.
    pub disabled_weekdays: Vec<u32>,
}

/// What the text reads as, to show under the field.
#[derive(Clone, Debug, PartialEq)]
pub struct TypedDatePreview {
    pub text: String,
    /// The text typed so far reads as nothing yet, so this is the last date
    /// it did read as.
    pub is_stale: bool,
}

/// `d MMM`: `14 Nov`.
fn day_and_month_label_of(date: CalendarDate) -> String {
    let day = date.day();
    let month_index = date.month() - 1;
    let month = SHORT_MONTH_LABELS[month_index as usize];
    format!("{day} {month}")
}

/// Why `date` cannot be picked, none when it can.
pub fn blocked_reason_of(date: CalendarDate, limits: &DayLimits) -> Option<String> {
    if let Some(min) = limits.min {
        let is_too_early = date < min;
        if is_too_early {
            let first = day_and_month_label_of(min);
            return Some(format!("Pick a day from {first}"));
        }
    }
    if let Some(max) = limits.max {
        let is_too_late = date > max;
        if is_too_late {
            let last = day_and_month_label_of(max);
            return Some(format!("Pick a day up to {last}"));
        }
    }
    let weekday = date.weekday();
    let is_weekday_closed = limits.disabled_weekdays.contains(&weekday);
    if is_weekday_closed {
        let weekday_name = label_weekday(date);
        return Some(format!("{weekday_name}s are not available"));
    }
    None
}

fn part_type_of(part: JsValue) -> Option<String> {
    let key = JsValue::from_str("type");
    let kind = Reflect::get(&part, &key).ok()?;
    kind.as_string()
}

/// Whether the page's language writes the day before the month, as
/// `Intl.DateTimeFormat` orders a sample date. Browser only.
fn locale_is_day_first() -> bool {
    let global = js_sys::global();
    let navigator_key = JsValue::from_str("navigator");
    let Ok(navigator) = Reflect::get(&global, &navigator_key) else {
        return false;
    };
    let language_key = JsValue::from_str("language");
    let Ok(language) = Reflect::get(&navigator, &language_key) else {
        return false;
    };
    let locales = Array::of1(&language);
    let options = Object::new();
    let format = Intl::DateTimeFormat::new(&locales, &options);
    let sample = Date::new_with_year_month_day(SAMPLE_YEAR, SAMPLE_MONTH_INDEX, SAMPLE_DAY);
    let parts = format.format_to_parts(&sample);
    let order: Vec<String> = parts.iter().filter_map(part_type_of).collect();
    let day_place = order.iter().position(|kind| kind == "day");
    let month_place = order.iter().position(|kind| kind == "month");
    day_place < month_place
}

/// The last date the text read as: kept while it reads as nothing, gone
/// once it is empty.
fn last_ready_after(reading: TypedDateReading, kept: Option<TypedDate>) -> Option<TypedDate> {
    match reading {
        TypedDateReading::Ready(value) => Some(value),
        TypedDateReading::Empty => None,
        TypedDateReading::Unreadable => kept,
    }
}

fn reading_blocked_reason(reading: TypedDateReading, limits: &DayLimits) -> Option<String> {
    let TypedDateReading::Ready(value) = reading else {
        return None;
    };
    blocked_reason_of(value.date, limits)
}

fn error_of(
    blocked_reason: Option<String>,
    is_touched: bool,
    reading: TypedDateReading,
) -> Option<String> {
    if blocked_reason.is_some() {
        return blocked_reason;
    }
    let is_unreadable = reading == TypedDateReading::Unreadable;
    let shows_unreadable = is_touched && is_unreadable;
    if shows_unreadable {
        return Some(UNREADABLE_MESSAGE.to_string());
    }
    None
}

/// A typed date field's state, as `useTypedDate` returns it.
#[derive(Clone, Copy)]
pub struct TypedDatePicker {
    pub text: RwSignal<String>,
    pub value: RwSignal<Option<TypedDate>>,
    last_ready: Memo<Option<TypedDate>>,
    touched_text: RwSignal<Option<String>>,
    reading: Memo<TypedDateReading>,
    limits: Signal<DayLimits>,
    today: Signal<Option<CalendarDate>>,
}

impl TypedDatePicker {
    pub fn change_text(self, next: String) {
        self.text.set(next);
    }

    /// What the text reads as, or the last date it read as while it reads
    /// as nothing.
    pub fn preview(self) -> Option<TypedDatePreview> {
        let today = self.today.get()?;
        let reading = self.reading.get();
        if let TypedDateReading::Ready(value) = reading {
            let text = describe_typed_date(value, today);
            return Some(TypedDatePreview {
                text,
                is_stale: false,
            });
        }
        let is_unreadable = reading == TypedDateReading::Unreadable;
        if !is_unreadable {
            return None;
        }
        let last_ready = self.last_ready.get()?;
        let text = describe_typed_date(last_ready, today);
        Some(TypedDatePreview {
            text,
            is_stale: true,
        })
    }

    /// The day out of the limits, or the text that could not be read once
    /// it was committed.
    pub fn error(self) -> Option<String> {
        let reading = self.reading.get();
        let blocked_reason = self
            .limits
            .with(|limits| reading_blocked_reason(reading, limits));
        let text = self.text.get();
        let is_touched = self
            .touched_text
            .with(|touched| touched.as_ref() == Some(&text));
        error_of(blocked_reason, is_touched, reading)
    }

    fn touch(self) {
        let text = self.text.get_untracked();
        self.touched_text.set(Some(text));
    }

    /// Takes the reading as the field's date and writes it back in full;
    /// none when the text is empty, unreadable or out of the limits.
    pub fn commit(self) -> Option<TypedDate> {
        let reading = self.reading.get_untracked();
        let is_empty = reading == TypedDateReading::Empty;
        if is_empty {
            self.value.set(None);
            return None;
        }
        let blocked_reason = self
            .limits
            .with_untracked(|limits| reading_blocked_reason(reading, limits));
        let TypedDateReading::Ready(value) = reading else {
            self.touch();
            return None;
        };
        if blocked_reason.is_some() {
            self.touch();
            return None;
        }
        self.value.set(Some(value));
        let written = format_typed_date(value);
        self.text.set(written);
        Some(value)
    }

    /// Picks `date`, keeping the time already read; none when the day is
    /// out of the limits, though the text still shows it.
    pub fn pick_day(self, date: CalendarDate) -> Option<TypedDate> {
        let value = self.value.get_untracked();
        let last_ready = self.last_ready.get_untracked();
        let source = value.or(last_ready);
        let clock = source.and_then(|source| source.clock);
        let next = TypedDate { date, clock };
        let reason = self
            .limits
            .with_untracked(|limits| blocked_reason_of(date, limits));
        let written = format_typed_date(next);
        self.text.set(written);
        if reason.is_some() {
            return None;
        }
        self.value.set(Some(next));
        Some(next)
    }

    /// Back to `next_text`, with no date and nothing touched.
    pub fn reset(self, next_text: &str) {
        self.text.set(next_text.to_string());
        self.value.set(None);
        self.touched_text.set(None);
    }
}

/// `useTypedDate`: `today` is none until the page is live, since the day is
/// only known in the browser.
pub fn use_typed_date(
    today: Signal<Option<CalendarDate>>,
    limits: Signal<DayLimits>,
    with_time: bool,
    initial_text: &str,
) -> TypedDatePicker {
    let text = RwSignal::new(initial_text.to_string());
    let value = RwSignal::new(None::<TypedDate>);
    let touched_text = RwSignal::new(None::<String>);
    let is_day_first = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let found = locale_is_day_first();
        is_day_first.set(found);
    });
    let reading = Memo::new(move |_| {
        let Some(today) = today.get() else {
            return TypedDateReading::Empty;
        };
        let options = TypedDateOptions {
            today,
            with_time,
            is_day_first: is_day_first.get(),
            looks_back: false,
        };
        text.with(|text| read_typed_date(text, options))
    });
    let last_ready = Memo::new(move |previous: Option<&Option<TypedDate>>| {
        let kept = previous.copied().flatten();
        let current = reading.get();
        last_ready_after(current, kept)
    });
    TypedDatePicker {
        text,
        value,
        last_ready,
        touched_text,
        reading,
        limits,
        today,
    }
}
