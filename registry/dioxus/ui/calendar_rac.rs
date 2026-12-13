use dioxus::prelude::*;
use ndekoui_dioxus::aria_calendar::{
    Calendar as CalendarRac, CalendarButton as ButtonRac, CalendarCellDay, CalendarDate,
    CalendarGrid as CalendarGridRac, CalendarHeading as HeadingRac, CalendarRange, CalendarSlot,
    RangeCalendar as RangeCalendarRac, WeekdayIndex,
};
use ndekoui_dioxus::aria_date_picker::DatePickerState;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};

const NAV_BUTTON: &str = "flex size-8 items-center justify-center rounded-full text-muted-foreground outline-none transition-[color,background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) data-hovered:bg-foreground/5 data-hovered:text-foreground data-pressed:scale-[0.97] data-focus-visible:ring-[3px] data-focus-visible:ring-ring/25";

#[component]
fn CalendarHeader() -> Element {
    rsx! {
        header { class: "flex w-full items-center gap-1 pb-1",
            ButtonRac { which: CalendarSlot::Previous, class: NAV_BUTTON,
                ChevronLeftIcon { class: "size-4" }
            }
            HeadingRac { class: "grow text-center text-[13px] font-medium" }
            ButtonRac { which: CalendarSlot::Next, class: NAV_BUTTON,
                ChevronRightIcon { class: "size-4" }
            }
        }
    }
}

const CELL: &str = concat!(
    "relative flex size-9 items-center justify-center whitespace-nowrap rounded-md p-0 text-[13px] font-normal tabular-nums text-foreground outline-none ",
    "transition-[color,background-color,border-radius,box-shadow,scale] duration-150 ease-(--ease-out-strong) data-pressed:scale-90 ",
    "data-hovered:bg-foreground/5 data-selected:bg-primary data-selected:text-primary-foreground ",
    "data-focus-visible:z-10 data-focus-visible:ring-[3px] data-focus-visible:ring-ring/25 ",
    "data-disabled:pointer-events-none data-disabled:opacity-30 ",
    "data-unavailable:pointer-events-none data-unavailable:line-through data-unavailable:opacity-30",
);

const RANGE_CELL: &str = concat!(
    "data-selected:rounded-none data-selected:bg-primary/[0.08] data-selected:text-foreground ",
    "data-selection-start:rounded-s-md data-selection-start:bg-primary data-selection-start:text-primary-foreground ",
    "data-selection-end:rounded-e-md data-selection-end:bg-primary data-selection-end:text-primary-foreground ",
    "data-invalid:bg-destructive/10 data-invalid:data-selection-start:bg-destructive data-invalid:data-selection-end:bg-destructive",
);

const TODAY_DOT: &str = "after:pointer-events-none after:absolute after:start-1/2 after:bottom-1 after:z-10 after:size-[3px] after:-translate-x-1/2 after:rounded-full after:bg-primary";

const TODAY_DOT_ON_SELECTION: &str = "data-selected:after:bg-primary-foreground";

const TODAY_DOT_ON_RANGE_EDGE: &str = "data-selection-end:after:bg-primary-foreground data-selection-start:after:bg-primary-foreground";

fn today_dot_of(is_range: bool) -> String {
    if is_range {
        return cn(&[TODAY_DOT, TODAY_DOT_ON_RANGE_EDGE]);
    }
    cn(&[TODAY_DOT, TODAY_DOT_ON_SELECTION])
}

/// A day's class: the cell's own, a range's, then today's dot.
fn cell_class(is_range: bool, day: CalendarCellDay) -> String {
    let today_dot = today_dot_of(is_range);
    let mut classes = vec![CELL];
    if is_range {
        classes.push(RANGE_CELL);
    }
    if day.is_today {
        classes.push(&today_dot);
    }
    cn(&classes)
}

#[component]
fn CalendarGrid(#[props(default)] is_range: bool) -> Element {
    let class_of_day = use_callback(move |day: CalendarCellDay| cell_class(is_range, day));
    rsx! {
        CalendarGridRac {
            header_cell_class: "text-muted-foreground size-9 rounded-md p-0 text-xs font-medium",
            body_class: "[&_td]:px-0 [&_td]:py-px",
            cell_class: class_of_day,
        }
    }
}

/// The root's class: `w-fit`, then the caller's.
fn root_class(class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&["w-fit", &caller_classes])
}

/// A month grid to choose one day, with the buttons that turn the month.
/// Inside a date picker it shows the picker's day, and a choice closes it.
#[component]
pub fn Calendar(
    aria_label: Option<String>,
    value: Option<ReadSignal<Option<CalendarDate>>>,
    default_value: Option<CalendarDate>,
    on_change: Option<EventHandler<CalendarDate>>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_read_only: bool,
    #[props(default)] is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    class: Option<String>,
    today: Option<CalendarDate>,
) -> Element {
    let picker = try_use_context::<DatePickerState>();
    let value = picker.map(|picker| picker.day_value()).or(value);
    let on_change = picker.map(|picker| picker.day_change()).or(on_change);
    let picker_invalid = picker.map(|picker| picker.is_invalid());
    let is_invalid = picker_invalid.unwrap_or(is_invalid);
    rsx! {
        CalendarRac {
            aria_label,
            value,
            default_value,
            on_change,
            min_value,
            max_value,
            is_disabled,
            is_read_only,
            is_invalid,
            first_day_of_week,
            is_date_unavailable,
            class: root_class(class),
            today,
            CalendarHeader {}
            CalendarGrid {}
        }
    }
}

/// A month grid to choose a range of days, with the buttons that turn the
/// month. Inside a range picker it shows the picker's range, and a choice
/// closes it.
#[component]
pub fn RangeCalendar(
    aria_label: Option<String>,
    value: Option<ReadSignal<Option<CalendarRange>>>,
    default_value: Option<CalendarRange>,
    on_change: Option<EventHandler<CalendarRange>>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_read_only: bool,
    #[props(default)] is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    class: Option<String>,
    today: Option<CalendarDate>,
) -> Element {
    let picker = try_use_context::<DatePickerState>();
    let value = picker.map(|picker| picker.range_value()).or(value);
    let on_change = picker.map(|picker| picker.range_change()).or(on_change);
    let picker_invalid = picker.map(|picker| picker.is_invalid());
    let is_invalid = picker_invalid.unwrap_or(is_invalid);
    rsx! {
        RangeCalendarRac {
            aria_label,
            value,
            default_value,
            on_change,
            min_value,
            max_value,
            is_disabled,
            is_read_only,
            is_invalid,
            first_day_of_week,
            is_date_unavailable,
            class: root_class(class),
            today,
            CalendarHeader {}
            CalendarGrid { is_range: true }
        }
    }
}
