//! Twelve compact months. Days with events are tinted by how busy they are; today is filled.

use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;

use super::calendar_time::{
    Moment, add_days, add_months, day_number, day_of, is_same_day, is_today, month_name,
    month_year, narrow_weekday_name, start_of, weekday_month_day,
};
use super::constants::WEEK_STARTS_ON;
use super::navigation::day_key_of;
use super::types::CalendarEvent;
use super::use_roving_day::{RovingDay, use_roving_day};
use super::utils::{aria_current_date_of, event_count_label_of, event_day_counts_of, flag_of};

const YEAR_DAY: &str = concat!(
    "mx-auto flex aspect-square w-full max-w-8 cursor-pointer items-center justify-center rounded-full text-[11px] tabular-nums text-foreground outline-none @4xl:text-xs ",
    "transition-[background-color,scale,box-shadow] duration-150 ease-(--ease-out-strong) active:scale-90 ",
    "not-data-today:hover:bg-foreground/[0.07] focus-visible:ring-[3px] focus-visible:ring-ring/25 ",
    "data-today:bg-primary data-today:font-medium data-today:text-primary-foreground ",
    "data-selected:ring-[1.5px] data-selected:ring-primary-ink",
);

/// Busier days take a deeper tint of the brand: one event, two, three or more.
const DENSITY_CLASSES: [&str; 4] = [
    "",
    "bg-primary/[0.09]",
    "bg-primary/[0.18]",
    "bg-primary/[0.3]",
];

const LEGEND: [(&str, &str); 4] = [
    ("1 event", "bg-primary/[0.09]"),
    ("2 events", "bg-primary/[0.18]"),
    ("3 or more", "bg-primary/[0.3]"),
    ("Today", "bg-primary"),
];

const MONTHS_PER_YEAR: i32 = 12;

/// 4 January 1970, a Sunday.
const REFERENCE_SUNDAY_DAYS: i64 = 3;

fn density_class_of(count: usize) -> &'static str {
    let level = count.min(DENSITY_CLASSES.len() - 1);
    DENSITY_CLASSES[level]
}

fn day_label_of(day: Moment, count: usize) -> String {
    let date = weekday_month_day(day);
    if count == 0 {
        return date;
    }
    let count_label = event_count_label_of(count);
    format!("{date}, {count_label}")
}

fn leading_blanks_of(month: Moment) -> u32 {
    let weekday = day_of(month).weekday();
    (weekday + 7 - WEEK_STARTS_ON) % 7
}

fn is_selected_day(day: Moment, selected_day: Option<Moment>) -> bool {
    let Some(selected_day) = selected_day else {
        return false;
    };
    is_same_day(day, selected_day)
}

fn aria_pressed_of(is_selectable: bool, is_selected: bool) -> Option<&'static str> {
    if !is_selectable {
        return None;
    }
    if is_selected {
        return Some("true");
    }
    Some("false")
}

fn weekday_initial_of(index: i64) -> &'static str {
    let reference_sunday = start_of(CalendarDate::from_days_since_epoch(REFERENCE_SUNDAY_DAYS));
    let weekday = add_days(reference_sunday, index + i64::from(WEEK_STARTS_ON));
    narrow_weekday_name(weekday)
}

/// What a day of the year needs to draw itself.
#[derive(Clone, Copy)]
struct YearDayContext {
    roving: RovingDay,
    selected_day: Option<Moment>,
    on_day_select: EventHandler<Moment>,
}

fn year_day(day: Moment, count: usize, context: YearDayContext) -> Element {
    let YearDayContext {
        roving,
        selected_day,
        on_day_select,
    } = context;
    let is_today_day = is_today(day);
    let is_selectable = selected_day.is_some();
    let is_selected = is_selected_day(day, selected_day);
    let classes = cn(&[YEAR_DAY, density_class_of(count)]);
    let select_day = move |_: MouseEvent| {
        roving.remember_day(day);
        on_day_select.call(day);
    };
    let key = day_key_of(day);
    let label = day_label_of(day, count);
    let number = day_number(day);
    rsx! {
        button {
            key: "{key}",
            r#type: "button",
            class: classes,
            "data-day": "{key}",
            "data-today": flag_of(is_today_day),
            "data-selected": flag_of(is_selected),
            tabindex: roving.tab_index_of(day),
            aria_label: label,
            aria_current: aria_current_date_of(is_today_day),
            aria_pressed: aria_pressed_of(is_selectable, is_selected),
            onclick: select_day,
            onfocus: move |_| roving.remember_day(day),
            onkeydown: move |key_event| roving.handle_key_down(key_event),
            "{number}"
        }
    }
}

fn month_heading(month: Moment, on_month_select: Option<EventHandler<Moment>>) -> Element {
    let name = month_name(month);
    let Some(on_month_select) = on_month_select else {
        return rsx! {
            h3 { class: "px-1 text-[13px] font-medium", "{name}" }
        };
    };
    let label = format!("Open {}", month_year(month));
    rsx! {
        h3 { class: "flex",
            button {
                r#type: "button",
                class: "hover:bg-foreground/5 focus-visible:ring-ring/25 cursor-pointer rounded-md px-1 text-[13px] font-medium transition-colors duration-150 outline-none focus-visible:ring-[3px]",
                aria_label: label,
                onclick: move |_| on_month_select.call(month),
                "{name}"
            }
        }
    }
}

fn year_month(
    month: Moment,
    counts: &HashMap<String, usize>,
    context: YearDayContext,
    on_month_select: Option<EventHandler<Moment>>,
) -> Element {
    let month_day = day_of(month);
    let day_total = month_day.end_of_month().day();
    let blanks = leading_blanks_of(month);
    let label = month_year(month);
    let key = day_key_of(month);
    let days = (0..i64::from(day_total))
        .map(|index| {
            let day = add_days(month, index);
            let day_key = day_key_of(day);
            let count = counts.get(&day_key).copied().unwrap_or(0);
            (day, count)
        })
        .collect::<Vec<(Moment, usize)>>();
    rsx! {
        section {
            key: "{key}",
            aria_label: "{label}",
            class: "flex min-w-0 flex-col gap-1.5",
            {month_heading(month, on_month_select)}
            div { class: "grid grid-cols-7", aria_hidden: "true",
                for index in 0..7 {
                    span {
                        key: "{index}",
                        class: "text-muted-foreground text-center text-[10px] @4xl:text-[11px]",
                        {weekday_initial_of(index)}
                    }
                }
            }
            div { class: "grid grid-cols-7 gap-y-0.5",
                for blank in 0..blanks {
                    span { key: "blank-{blank}", aria_hidden: "true" }
                }
                for (day, count) in days {
                    {year_day(day, count, context)}
                }
            }
        }
    }
}

fn year_legend() -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            class: "text-muted-foreground flex flex-wrap items-center justify-end gap-x-4 gap-y-1 px-4 pb-4 text-xs @xl/year:px-5",
            for (label, class) in LEGEND {
                span { key: "{label}", class: "flex items-center gap-1.5",
                    span { class: cn(&["size-3 rounded-full", class]) }
                    "{label}"
                }
            }
        }
    }
}

/// Twelve compact months. Days with events are tinted by how busy they are; today is filled.
#[component]
pub fn YearView(
    current_date: Moment,
    events: Vec<CalendarEvent>,
    /// Picks a day: the all-in-one calendar opens it in the day view.
    on_day_select: EventHandler<Moment>,
    /// Opens a month from its name. Without it the names are plain headings.
    on_month_select: Option<EventHandler<Moment>>,
    /// The picked day, ringed. Left out when picking a day leaves the year view.
    selected_day: Option<Moment>,
) -> Element {
    let year_start = start_of(day_of(current_date).start_of_year());
    let next_year = add_months(year_start, MONTHS_PER_YEAR);
    let year_end = add_days(next_year, -1);
    let counts = event_day_counts_of(&events);
    let roving = use_roving_day(current_date, year_start, year_end);
    let context = YearDayContext {
        roving,
        selected_day,
        on_day_select,
    };
    rsx! {
        div {
            "data-slot": "year-view",
            class: "@container/year min-h-0 flex-1 overflow-y-auto",
            div { class: "grid grid-cols-2 gap-x-5 gap-y-5 p-4 @xl/year:grid-cols-3 @xl/year:gap-x-8 @xl/year:p-5 @4xl/year:grid-cols-4",
                for index in 0..MONTHS_PER_YEAR {
                    {year_month(add_months(year_start, index), &counts, context, on_month_select)}
                }
            }
            {year_legend()}
        }
    }
}
