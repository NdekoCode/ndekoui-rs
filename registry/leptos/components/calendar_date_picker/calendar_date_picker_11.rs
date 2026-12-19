use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{
    CaptionDropdowns, DayPickerMode, DayPickerPart, DaySelection, DropdownNavProps, DropdownOption,
    DropdownProps,
};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::select::{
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
fn emit_change(on_change: Callback<i32>, value: Option<String>) {
    let Some(text) = value else {
        return;
    };
    let Ok(number) = text.parse::<i32>() else {
        return;
    };
    on_change.run(number);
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

fn option_item(option: DropdownOption) -> impl IntoView {
    let value = option.value.to_string();

    view! {
        <SelectItem value=value disabled=option.disabled>
            {option.label}
        </SelectItem>
    }
}

/// A caption's month or year as a select; `grow` lets it take the room
/// left.
fn calendar_select(props: DropdownProps, grow: bool) -> AnyView {
    let DropdownProps {
        value,
        options,
        aria_label,
        on_change,
    } = props;
    let items = Signal::derive(move || options.with(|options| item_labels_of(options)));
    let selected_value = Signal::derive(move || {
        let number = value.get();
        Some(number.to_string())
    });
    let change = move |next: Option<String>| emit_change(on_change, next);
    let growing = growing_of(grow);
    let trigger_class = cn(&[TRIGGER, growing]);
    let choices = move || {
        let options = options.get();
        options.into_iter().map(option_item).collect_view()
    };

    view! {
        <Select items=items value=selected_value on_value_change=change>
            <SelectTrigger attr:aria-label=aria_label class=trigger_class>
                <SelectValue />
            </SelectTrigger>
            <SelectContent class=SELECT_CONTENT>{choices}</SelectContent>
        </Select>
    }
    .into_any()
}

/// The month's select, which takes the room the year's leaves.
fn month_select(props: DropdownProps) -> AnyView {
    calendar_select(props, true)
}

fn year_select(props: DropdownProps) -> AnyView {
    calendar_select(props, false)
}

/// The two selects side by side.
fn selects_nav(props: DropdownNavProps) -> AnyView {
    let children = props.children;

    view! { <div class=SELECTS_NAV>{children()}</div> }.into_any()
}

fn month_and_year_selects() -> CaptionDropdowns {
    CaptionDropdowns {
        nav: selects_nav,
        months: Some(month_select),
        years: Some(year_select),
    }
}

/// A month to pick one day whose caption is a month select and a year
/// select, from July 1980 to the end of this year.
#[component]
pub fn CalendarDatePicker11() -> impl IntoView {
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(Some(today)));

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Single
            selected=date
            on_select=move |next| date.set(next)
            class=CARD
            class_names=caption_edge_to_edge()
            default_month=today
            start_month=first_month()
            hide_navigation=true
            caption_dropdowns=month_and_year_selects()
        />
    }
}
