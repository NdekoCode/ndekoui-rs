use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::label_weekday;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

use super::typed_date::{
    TypedDate, TypedDateOptions, TypedDateReading, describe_typed_date, format_typed_date,
    read_typed_date,
};

pub const UNREADABLE_MESSAGE: &str = "Can’t read that. Try “next fri” or “14 nov”";

const SHORT_MONTH_LABELS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayLimits {
    pub min: Option<CalendarDate>,
    pub max: Option<CalendarDate>,
    pub disabled_weekdays: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypedDatePreview {
    pub text: String,
    pub is_stale: bool,
}

fn day_and_month_label_of(date: CalendarDate) -> String {
    let day = date.day();
    let month_index = date.month() - 1;
    let month = SHORT_MONTH_LABELS[month_index as usize];
    format!("{day} {month}")
}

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
        let text = self.text;
        text.set(next);
    }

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
        let touched_text = self.touched_text;
        let text = self.text.peek().clone();
        touched_text.set(Some(text));
    }

    pub fn commit(self) -> Option<TypedDate> {
        let value = self.value;
        let text = self.text;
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

    pub fn pick_day(self, date: CalendarDate) -> Option<TypedDate> {
        let value = self.value;
        let text = self.text;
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

    pub fn reset(self, next_text: &str) {
        let text = self.text;
        let value = self.value;
        let touched_text = self.touched_text;
        text.set(next_text.to_string());
        value.set(None);
        touched_text.set(None);
    }
}

#[track_caller]
pub fn use_typed_date(
    window: &mut Window,
    cx: &mut App,
    today: Signal<Option<CalendarDate>>,
    limits: Memo<DayLimits>,
    with_time: bool,
    initial_text: &str,
) -> TypedDatePicker {
    let text = use_signal(window, cx, || initial_text.to_string());
    let value = use_signal(window, cx, || None::<TypedDate>);
    let touched_text = use_signal(window, cx, || None::<String>);
    let is_day_first = use_signal(window, cx, || false);
    use_effect(window, cx, {
        let is_day_first = is_day_first.clone();
        move || {
            spawn({
                let is_day_first = is_day_first.clone();
                async move {
                    let script = locale_order_script();
                    let Ok(found) = script.recv::<bool>().await else {
                        return;
                    };
                    is_day_first.set(found);
                }
            });
        }
    });
    let reading = use_memo(window, cx, {
        let text = text.clone();
        let today = today.clone();
        move || {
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
        }
    });
    let kept = use_hook(window, cx, || CopyValue::new(None::<TypedDate>));
    let last_ready = use_memo(window, cx, {
        let reading = reading.clone();
        move || {
            let current = reading();
            let previous = *kept.peek();
            let next = last_ready_after(current, previous);
            kept.set(next);
            next
        }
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

/// The machine writes the day before the month, except for American English.
fn locale_order_script() -> Script {
    Script::run(|item| async move {
        let locale = std::env::var("LANG").unwrap_or_default();
        let _ = item.send(!locale.starts_with("en_US"));
    })
}
