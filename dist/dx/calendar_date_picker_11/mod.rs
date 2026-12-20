use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{
    CaptionDropdowns, DayPickerMode, DayPickerPart, DaySelection, Dropdown, DropdownNav,
    DropdownNavProps, DropdownOption, DropdownProps,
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

const GROWING_TRIGGER: &str = "grow";

const SELECT_CONTENT: &str = "max-h-[min(26rem,var(--available-height))]";

const SELECTS_NAV: &str = "flex w-full items-center gap-2";

fn first_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(FIRST_MONTH_DAYS)
}

/// The caption as wide as the card.
fn caption_edge_to_edge() -> Vec<(DayPickerPart, String)> {
    vec![(DayPickerPart::MonthCaption, "mx-0".to_string())]
}

/// Hands the picker the month's index or the year picked.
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

/// The labels the trigger shows for the choices.
fn item_labels_of(options: &[DropdownOption]) -> Vec<ItemLabel> {
    options.iter().map(item_label_of).collect()
}

fn growing_of(grow: bool) -> &'static str {
    if grow {
        return GROWING_TRIGGER;
    }
    ""
}

/// A caption's month or year as a select; `grow` lets it take the room
/// left.
fn calendar_select(props: DropdownProps, grow: bool) -> Element {
    let DropdownProps {
        value,
        options,
        aria_label,
        on_change,
    } = props;
    let items = item_labels_of(&options);
    let value_text = value.to_string();
    let selected_value = Some(value_text);
    let growing = growing_of(grow);
    let trigger_class = cn(&[TRIGGER, growing]);

    rsx! {
        Select {
            items,
            value: selected_value,
            on_value_change: move |next: Option<String>| emit_change(on_change, next),
            SelectTrigger { aria_label, class: trigger_class, SelectValue {} }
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

/// The month's select, which takes the room the year's leaves.
fn month_select(props: DropdownProps) -> Element {
    calendar_select(props, true)
}

fn year_select(props: DropdownProps) -> Element {
    calendar_select(props, false)
}

/// The two selects side by side.
fn selects_nav(props: DropdownNavProps) -> Element {
    rsx! {
        div { class: SELECTS_NAV, {props.children} }
    }
}

fn month_and_year_selects() -> CaptionDropdowns {
    CaptionDropdowns {
        nav: DropdownNav(selects_nav),
        months: Some(Dropdown(month_select)),
        years: Some(Dropdown(year_select)),
    }
}

/// A month to pick one day whose caption is a month select and a year
/// select, from July 1980 to the end of this year.
#[component]
pub fn CalendarDatePicker11() -> Element {
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Single,
            selected: date(),
            on_select: move |next| date.set(next),
            class: CARD,
            class_names: caption_edge_to_edge(),
            default_month: today,
            start_month: first_month(),
            hide_navigation: true,
            caption_dropdowns: month_and_year_selects(),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
