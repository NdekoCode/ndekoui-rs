//! Twelve compact months. Days with events are tinted by how busy they are; today is filled.

use std::collections::HashMap;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::CalendarDate;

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

fn is_selected_day(day: Moment, selected_day: Option<Signal<Moment>>) -> bool {
    let Some(selected_day) = selected_day else {
        return false;
    };
    is_same_day(day, selected_day.get())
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

/// The weekday initials of a week, from the day it starts on.
fn weekday_initials() -> impl IntoView {
    let reference_sunday = start_of(CalendarDate::from_days_since_epoch(REFERENCE_SUNDAY_DAYS));
    (0..7)
        .map(|index| {
            let weekday = add_days(reference_sunday, index + i64::from(WEEK_STARTS_ON));
            view! {
                <span class="text-muted-foreground text-center text-[10px] @4xl:text-[11px]">
                    {narrow_weekday_name(weekday)}
                </span>
            }
        })
        .collect_view()
}

/// What a day of the year needs to draw itself.
#[derive(Clone, Copy)]
struct YearDayContext {
    roving: RovingDay,
    selected_day: Option<Signal<Moment>>,
    on_day_select: Callback<Moment>,
}

fn year_day(day: Moment, count: usize, context: YearDayContext) -> impl IntoView {
    let YearDayContext {
        roving,
        selected_day,
        on_day_select,
    } = context;
    let is_today_day = is_today(day);
    let is_selectable = selected_day.is_some();
    let is_selected = move || is_selected_day(day, selected_day);
    let classes = cn(&[YEAR_DAY, density_class_of(count)]);
    let select_day = move |_: ev::MouseEvent| {
        roving.remember_day(day);
        on_day_select.run(day);
    };
    view! {
        <button
            type="button"
            class=classes
            data-day=day_key_of(day)
            data-today=flag_of(is_today_day)
            data-selected=move || flag_of(is_selected())
            tabindex=move || roving.tab_index_of(day)
            aria-label=day_label_of(day, count)
            aria-current=aria_current_date_of(is_today_day)
            aria-pressed=move || aria_pressed_of(is_selectable, is_selected())
            on:click=select_day
            on:focus=move |_| roving.remember_day(day)
            on:keydown=move |key_event| roving.handle_key_down(key_event)
        >
            {day_number(day)}
        </button>
    }
}

fn month_heading(month: Moment, on_month_select: Option<Callback<Moment>>) -> AnyView {
    let name = month_name(month);
    let Some(on_month_select) = on_month_select else {
        return view! { <h3 class="px-1 text-[13px] font-medium">{name}</h3> }.into_any();
    };
    let label = format!("Open {}", month_year(month));
    view! {
        <h3 class="flex">
            <button
                type="button"
                class="hover:bg-foreground/5 focus-visible:ring-ring/25 cursor-pointer rounded-md px-1 text-[13px] font-medium transition-colors duration-150 outline-none focus-visible:ring-[3px]"
                aria-label=label
                on:click=move |_| on_month_select.run(month)
            >
                {name}
            </button>
        </h3>
    }
    .into_any()
}

fn year_month(
    month: Moment,
    counts: &HashMap<String, usize>,
    context: YearDayContext,
    on_month_select: Option<Callback<Moment>>,
) -> impl IntoView + use<> {
    let month_day = day_of(month);
    let day_total = month_day.end_of_month().day();
    let blanks = (0..leading_blanks_of(month))
        .map(|_| view! { <span aria-hidden="true"></span> })
        .collect_view();
    let days = (0..i64::from(day_total))
        .map(|index| {
            let day = add_days(month, index);
            let key = day_key_of(day);
            let count = counts.get(&key).copied().unwrap_or(0);
            year_day(day, count, context)
        })
        .collect_view();
    view! {
        <section aria-label=month_year(month) class="flex min-w-0 flex-col gap-1.5">
            {month_heading(month, on_month_select)}
            <div class="grid grid-cols-7" aria-hidden="true">
                {weekday_initials()}
            </div>
            <div class="grid grid-cols-7 gap-y-0.5">{blanks}{days}</div>
        </section>
    }
}

fn year_legend() -> impl IntoView {
    let entries = LEGEND
        .iter()
        .map(|(label, class)| {
            let swatch_class = cn(&["size-3 rounded-full", class]);
            view! {
                <span class="flex items-center gap-1.5">
                    <span class=swatch_class></span>
                    {*label}
                </span>
            }
        })
        .collect_view();
    view! {
        <div
            aria-hidden="true"
            class="text-muted-foreground flex flex-wrap items-center justify-end gap-x-4 gap-y-1 px-4 pb-4 text-xs @xl/year:px-5"
        >
            {entries}
        </div>
    }
}

/// Twelve compact months. Days with events are tinted by how busy they are; today is filled.
#[component]
pub fn YearView(
    #[prop(into)] current_date: Signal<Moment>,
    #[prop(into)] events: Signal<Vec<CalendarEvent>>,
    /// Picks a day: the all-in-one calendar opens it in the day view.
    #[prop(into)]
    on_day_select: Callback<Moment>,
    /// Opens a month from its name. Without it the names are plain headings.
    #[prop(default = None)]
    on_month_select: Option<Callback<Moment>>,
    /// The picked day, ringed. Left out when picking a day leaves the year view.
    #[prop(default = None)]
    selected_day: Option<Signal<Moment>>,
) -> impl IntoView {
    let year_start = Memo::new(move |_| {
        let year_start = day_of(current_date.get()).start_of_year();
        start_of(year_start)
    });
    let year_end = Memo::new(move |_| {
        let next_year = add_months(year_start.get(), MONTHS_PER_YEAR);
        add_days(next_year, -1)
    });
    let counts = Memo::new(move |_| events.with(|events| event_day_counts_of(events)));
    let roving = use_roving_day(current_date, year_start.into(), year_end.into());
    let context = YearDayContext {
        roving,
        selected_day,
        on_day_select,
    };
    let months = move || {
        let year_start = year_start.get();
        counts.with(|counts| {
            (0..MONTHS_PER_YEAR)
                .map(|index| {
                    let month = add_months(year_start, index);
                    year_month(month, counts, context, on_month_select)
                })
                .collect_view()
        })
    };
    view! {
        <div data-slot="year-view" class="@container/year min-h-0 flex-1 overflow-y-auto">
            <div class="grid grid-cols-2 gap-x-5 gap-y-5 p-4 @xl/year:grid-cols-3 @xl/year:gap-x-8 @xl/year:p-5 @4xl/year:grid-cols-4">
                {months}
            </div>
            {year_legend()}
        </div>
    }
    .into_any()
}
