//! The state of a field that reads a typed date: the text, the date it
//! holds, a preview of the reading and the error to show.

use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::label_weekday;

use super::typed_date::{
    TypedDate, TypedDateOptions, TypedDateReading, describe_typed_date, format_typed_date,
    read_typed_date,
};

pub const UNREADABLE_MESSAGE: &str = "Can’t read that. Try “next fri” or “14 nov”";

const SHORT_MONTH_LABELS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Whether the page's language writes the day before the month, as
/// `Intl.DateTimeFormat` orders 13 November 2026, a day whose number
/// cannot be a month.
const LOCALE_ORDER: &str = r#"
const sample = new Date(2026, 10, 13);
const parts = new Intl.DateTimeFormat(navigator.language).formatToParts(sample);
const order = parts.map((part) => part.type);
dioxus.send(order.indexOf("day") < order.indexOf("month"));
"#;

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
#[derive(Clone, Copy, PartialEq)]
pub struct TypedDatePicker {
    pub text: Signal<String>,
    pub value: Signal<Option<TypedDate>>,
    last_ready: Memo<Option<TypedDate>>,
    touched_text: Signal<Option<String>>,
    reading: Memo<TypedDateReading>,
    limits: Memo<DayLimits>,
    today: Signal<Option<CalendarDate>>,
}

impl TypedDatePicker {
    pub fn change_text(self, next: String) {
        let mut text = self.text;
        text.set(next);
    }

    /// What the text reads as, or the last date it read as while it reads
    /// as nothing.
    pub fn preview(self) -> Option<TypedDatePreview> {
        let today = (self.today)()?;
        let reading = (self.reading)();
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
        let last_ready = (self.last_ready)()?;
        let text = describe_typed_date(last_ready, today);
        Some(TypedDatePreview {
            text,
            is_stale: true,
        })
    }

    /// The day out of the limits, or the text that could not be read once
    /// it was committed.
    pub fn error(self) -> Option<String> {
        let reading = (self.reading)();
        let limits = self.limits.read();
        let blocked_reason = reading_blocked_reason(reading, &limits);
        let text = self.text.read();
        let touched = self.touched_text.read();
        let touched_text = touched.as_deref();
        let is_touched = touched_text == Some(text.as_str());
        error_of(blocked_reason, is_touched, reading)
    }

    fn touch(self) {
        let mut touched_text = self.touched_text;
        let text = self.text.peek().clone();
        touched_text.set(Some(text));
    }

    /// Takes the reading as the field's date and writes it back in full;
    /// none when the text is empty, unreadable or out of the limits.
    pub fn commit(self) -> Option<TypedDate> {
        let mut value = self.value;
        let mut text = self.text;
        let reading = *self.reading.peek();
        let is_empty = reading == TypedDateReading::Empty;
        if is_empty {
            value.set(None);
            return None;
        }
        let limits = self.limits.peek().clone();
        let blocked_reason = reading_blocked_reason(reading, &limits);
        let TypedDateReading::Ready(ready) = reading else {
            self.touch();
            return None;
        };
        if blocked_reason.is_some() {
            self.touch();
            return None;
        }
        value.set(Some(ready));
        let written = format_typed_date(ready);
        text.set(written);
        Some(ready)
    }

    /// Picks `date`, keeping the time already read; none when the day is
    /// out of the limits, though the text still shows it.
    pub fn pick_day(self, date: CalendarDate) -> Option<TypedDate> {
        let mut value = self.value;
        let mut text = self.text;
        let current = *value.peek();
        let last_ready = *self.last_ready.peek();
        let source = current.or(last_ready);
        let clock = source.and_then(|source| source.clock);
        let next = TypedDate { date, clock };
        let limits = self.limits.peek().clone();
        let reason = blocked_reason_of(date, &limits);
        let written = format_typed_date(next);
        text.set(written);
        if reason.is_some() {
            return None;
        }
        value.set(Some(next));
        Some(next)
    }

    /// Back to `next_text`, with no date and nothing touched.
    pub fn reset(self, next_text: &str) {
        let mut text = self.text;
        let mut value = self.value;
        let mut touched_text = self.touched_text;
        text.set(next_text.to_string());
        value.set(None);
        touched_text.set(None);
    }
}

/// `useTypedDate`: `today` is none until the page is live, since the day is
/// only known in the browser.
pub fn use_typed_date(
    today: Signal<Option<CalendarDate>>,
    limits: Memo<DayLimits>,
    with_time: bool,
    initial_text: &str,
) -> TypedDatePicker {
    let text = use_signal(|| initial_text.to_string());
    let value = use_signal(|| None::<TypedDate>);
    let touched_text = use_signal(|| None::<String>);
    let mut is_day_first = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        spawn(async move {
            let mut script = document::eval(LOCALE_ORDER);
            let Ok(found) = script.recv::<bool>().await else {
                return;
            };
            is_day_first.set(found);
        });
    });
    let reading = use_memo(move || {
        let Some(today) = today() else {
            return TypedDateReading::Empty;
        };
        let options = TypedDateOptions {
            today,
            with_time,
            is_day_first: is_day_first(),
            looks_back: false,
        };
        read_typed_date(&text.read(), options)
    });
    // The memo keeps the last date read while the text reads as nothing.
    let mut kept = use_hook(|| CopyValue::new(None::<TypedDate>));
    let last_ready = use_memo(move || {
        let current = reading();
        let previous = *kept.peek();
        let next = last_ready_after(current, previous);
        kept.set(next);
        next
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
