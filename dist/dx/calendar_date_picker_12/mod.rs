use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{
    CaptionDropdowns, DayPickerMode, DaySelection, Dropdown, DropdownNav, DropdownNavProps,
    DropdownOption, DropdownProps,
};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// 1 July 1980, in days since 1970-01-01.
const FIRST_MONTH_DAYS: i64 = 3834;

const TRIGGER: &str = "w-fit font-medium";

const SELECT_CONTENT: &str = "max-h-[min(26rem,var(--available-height))]";

const YEAR_NAV: &str =
    "flex w-full items-center justify-center gap-3 [&>span]:text-[13px] [&>span]:font-medium";

fn first_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(FIRST_MONTH_DAYS)
}

/// Hands the picker the year picked.
fn emit_change(on_change: EventHandler<i32>, value: Option<String>) {
    let Some(text) = value else {
        return;
    };
    let Ok(number) = text.parse::<i32>() else {
        return;
    };
    on_change.call(number);
}

fn item_label_of(option: &DropdownOption) -> ItemLabel {
    let value = option.value.to_string();
    let label = option.label.clone();
    ItemLabel::new(value, label)
}

/// The labels the trigger shows for the years.
fn item_labels_of(options: &[DropdownOption]) -> Vec<ItemLabel> {
    options.iter().map(item_label_of).collect()
}

/// The caption's year as a select.
fn year_select(props: DropdownProps) -> Element {
    let DropdownProps {
        value,
        options,
        aria_label,
        on_change,
    } = props;
    let items = item_labels_of(&options);
    let year_text = value.to_string();
    let selected_year = Some(year_text);

    rsx! {
        Select {
            items,
            value: selected_year,
            on_value_change: move |next: Option<String>| emit_change(on_change, next),
            SelectTrigger { aria_label, class: TRIGGER, SelectValue {} }
            SelectContent { class: SELECT_CONTENT,
                for option in options {
                    SelectItem {
                        key: "{option.value}",
                        value: "{option.value}",
                        disabled: option.disabled,
                        "{option.label}"
                    }
                }
            }
        }
    }
}

/// The month's name beside the year's select, centred.
fn year_nav(props: DropdownNavProps) -> Element {
    rsx! {
        div { class: YEAR_NAV, {props.children} }
    }
}

fn year_select_caption() -> CaptionDropdowns {
    CaptionDropdowns {
        nav: DropdownNav(year_nav),
        months: None,
        years: Some(Dropdown(year_select)),
    }
}

/// A month to pick one day whose caption holds a year select, from 1980 to
/// this year.
#[component]
pub fn CalendarDatePicker12() -> Element {
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Single,
            selected: date(),
            on_select: move |next| date.set(next),
            class: CARD,
            default_month: today,
            start_month: first_month(),
            caption_dropdowns: year_select_caption(),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
