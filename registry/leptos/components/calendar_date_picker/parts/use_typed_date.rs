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

const SAMPLE_YEAR: u32 = 2026;

const SAMPLE_MONTH_INDEX: i32 = 10;

const SAMPLE_DAY: i32 = 13;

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

fn part_type_of(part: JsValue) -> Option<String> {
    let key = JsValue::from_str("type");
    let kind = Reflect::get(&part, &key).ok()?;
    kind.as_string()
}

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

    pub fn reset(self, next_text: &str) {
        self.text.set(next_text.to_string());
        self.value.set(None);
        self.touched_text.set(None);
    }
}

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
