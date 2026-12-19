use leptos::prelude::*;
use ndekoui_leptos::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_leptos::aria_date_field::Label;
use ndekoui_leptos::aria_date_picker::{
    Button, DateRangePicker, Dialog, FieldError, Group, Popover,
};
use ndekoui_leptos::cn;
use ndekoui_leptos::date::use_today;
use ndekoui_leptos::icons::CalendarIcon;

use crate::components::ui::calendar_rac::RangeCalendar;
use crate::components::ui::datefield_rac::{DATE_INPUT_STYLE, DateInput};
use crate::components::ui::label::LABEL_RECIPE;

const CALENDAR_BUTTON: &str = "text-muted-foreground data-hovered:bg-foreground/5 data-hovered:text-foreground data-focus-visible:ring-ring/25 absolute inset-y-0 end-1 z-10 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] data-focus-visible:ring-[3px]";

const POPOVER: &str = "surface-raised z-50 origin-(--trigger-anchor-point) rounded-xl p-2 outline-none transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-entering:scale-95 data-entering:opacity-0 data-exiting:scale-95 data-exiting:opacity-0 data-exiting:duration-100";

const RANGE_ERROR: &str = "text-destructive-ink text-xs transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-0.5 starting:opacity-0";

const UNAVAILABLE_MESSAGE: &str = "This range includes booked days. Pick dates around them.";

/// The stays already booked, counted from `now`.
fn booked_ranges_from(now: CalendarDate) -> [CalendarRange; 3] {
    [
        CalendarRange {
            start: now,
            end: now.add_days(5),
        },
        CalendarRange {
            start: now.add_days(14),
            end: now.add_days(16),
        },
        CalendarRange {
            start: now.add_days(23),
            end: now.add_days(24),
        },
    ]
}

/// Whether two ranges share a day.
fn ranges_overlap(first: CalendarRange, second: CalendarRange) -> bool {
    let ends_after_start = first.end >= second.start;
    let starts_before_end = first.start <= second.end;
    ends_after_start && starts_before_end
}

/// Whether `date` falls on a Saturday or a Sunday.
fn is_weekend(date: CalendarDate) -> bool {
    let weekday = date.weekday();
    let is_sunday = weekday == 0;
    let is_saturday = weekday == 6;
    is_sunday || is_saturday
}

/// Whether `date` is booked or on a weekend, once today is known.
fn is_date_unavailable(date: CalendarDate, now: Option<CalendarDate>) -> bool {
    let Some(now) = now else {
        return false;
    };
    let booked_ranges = booked_ranges_from(now);
    let is_booked = booked_ranges.iter().any(|range| range.contains(date));
    let is_on_weekend = is_weekend(date);
    is_booked || is_on_weekend
}

/// The error of a range that takes in a booked stay.
fn validate_range(range: CalendarRange, now: Option<CalendarDate>) -> Option<String> {
    let now = now?;
    let booked_ranges = booked_ranges_from(now);
    let overlaps_booking = booked_ranges
        .iter()
        .any(|booked| ranges_overlap(range, *booked));
    if overlaps_booking {
        return Some(UNAVAILABLE_MESSAGE.to_string());
    }
    None
}

/// A range of days around booked stays and weekends: a range that takes
/// one in shows why below the field.
#[component]
pub fn Input43() -> impl IntoView {
    let today = use_today();
    let unavailable = Callback::new(move |date: CalendarDate| {
        let now = today.get_untracked();
        is_date_unavailable(date, now)
    });
    let validate = Callback::new(move |range: CalendarRange| {
        let now = today.get_untracked();
        validate_range(range, now)
    });
    let group = cn(&[DATE_INPUT_STYLE, "pe-8"]);
    view! {
        <DateRangePicker
            class="flex w-full max-w-xs flex-col gap-1.5"
            is_date_unavailable=unavailable
            validate=validate
        >
            <Label class=LABEL_RECIPE>"Stay dates"</Label>
            <Group class=group>
                <DateInput field_slot="start" unstyled=true />
                <span aria-hidden="true" class="text-muted-foreground/75 px-1.5">
                    "–"
                </span>
                <DateInput field_slot="end" unstyled=true />
                <Button class=CALENDAR_BUTTON>
                    <CalendarIcon class="size-4" />
                </Button>
            </Group>
            <FieldError class=RANGE_ERROR />
            <Popover class=POPOVER offset=6.0>
                <Dialog class="max-h-[inherit] overflow-auto outline-none">
                    <RangeCalendar min_value=today is_date_unavailable=unavailable />
                </Dialog>
            </Popover>
        </DateRangePicker>
    }
}
