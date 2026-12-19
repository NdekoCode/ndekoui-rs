use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{
    CaptionDropdowns, DayPickerMode, DaySelection, DropdownNavProps, DropdownOption, DropdownProps,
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

const SELECT_CONTENT: &str = "max-h-[min(26rem,var(--available-height))]";

const YEAR_NAV: &str =
    "flex w-full items-center justify-center gap-3 [&>span]:text-[13px] [&>span]:font-medium";

fn first_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(FIRST_MONTH_DAYS)
}

/// Hands the picker the year picked.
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

/// The labels the trigger shows for the years.
fn item_labels_of(options: &[DropdownOption]) -> Vec<ItemLabel> {
    options.iter().map(item_label_of).collect()
}

fn option_item(option: DropdownOption) -> impl IntoView {
    let value = option.value.to_string();

    view! {
        <SelectItem value=value disabled=option.disabled>
            {option.label}
        </SelectItem>
    }
}

/// The caption's year as a select.
fn year_select(props: DropdownProps) -> AnyView {
    let DropdownProps {
        value,
        options,
        aria_label,
        on_change,
    } = props;
    let items = Signal::derive(move || options.with(|options| item_labels_of(options)));
    let selected_year = Signal::derive(move || {
        let year = value.get();
        Some(year.to_string())
    });
    let change = move |next: Option<String>| emit_change(on_change, next);
    let choices = move || {
        let options = options.get();
        options.into_iter().map(option_item).collect_view()
    };

    view! {
        <Select items=items value=selected_year on_value_change=change>
            <SelectTrigger attr:aria-label=aria_label class=TRIGGER>
                <SelectValue />
            </SelectTrigger>
            <SelectContent class=SELECT_CONTENT>{choices}</SelectContent>
        </Select>
    }
    .into_any()
}

/// The month's name beside the year's select, centred.
fn year_nav(props: DropdownNavProps) -> AnyView {
    let children = props.children;

    view! { <div class=YEAR_NAV>{children()}</div> }.into_any()
}

fn year_select_caption() -> CaptionDropdowns {
    CaptionDropdowns {
        nav: year_nav,
        months: None,
        years: Some(year_select),
    }
}

/// A month to pick one day whose caption holds a year select, from 1980 to
/// this year.
#[component]
pub fn CalendarDatePicker12() -> impl IntoView {
    let today = clock_today();
    let date = RwSignal::new(DaySelection::Single(Some(today)));

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Single
            selected=date
            on_select=move |next| date.set(next)
            class=CARD
            default_month=today
            start_month=first_month()
            caption_dropdowns=year_select_caption()
        />
    }
}
