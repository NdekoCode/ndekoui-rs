use leptos::prelude::*;
use ndekoui_leptos::aria_calendar::{
    Calendar as CalendarRac, CalendarButton as ButtonRac, CalendarCellDay, CalendarDate,
    CalendarGrid as CalendarGridRac, CalendarHeading as HeadingRac, CalendarRange, CalendarSlot,
    RangeCalendar as RangeCalendarRac, WeekdayIndex,
};
use ndekoui_leptos::aria_date_picker::DatePickerState;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

const NAV_BUTTON: &str = "flex size-8 items-center justify-center rounded-full text-muted-foreground outline-none transition-[color,background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) data-hovered:bg-foreground/5 data-hovered:text-foreground data-pressed:scale-[0.97] data-focus-visible:ring-[3px] data-focus-visible:ring-ring/25";

#[component]
fn CalendarHeader() -> impl IntoView {
    view! {
        <header class="flex w-full items-center gap-1 pb-1">
            <ButtonRac which=CalendarSlot::Previous class=NAV_BUTTON>
                <ChevronLeftIcon class="size-4" />
            </ButtonRac>
            <HeadingRac class="grow text-center text-[13px] font-medium" />
            <ButtonRac which=CalendarSlot::Next class=NAV_BUTTON>
                <ChevronRightIcon class="size-4" />
            </ButtonRac>
        </header>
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
fn CalendarGrid(#[prop(optional)] is_range: bool) -> impl IntoView {
    let class_of_day = Callback::new(move |day: CalendarCellDay| cell_class(is_range, day));

    view! {
        <CalendarGridRac
            header_cell_class="text-muted-foreground size-9 rounded-md p-0 text-xs font-medium"
            body_class="[&_td]:px-0 [&_td]:py-px"
            cell_class=class_of_day
        />
    }
}

/// The root's class: `w-fit`, then the caller's.
fn root_class(class: MaybeProp<String>) -> Signal<String> {
    Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["w-fit", &caller_classes])
    })
}

/// A month grid to choose one day, with the buttons that turn the month.
/// Inside a date picker it shows the picker's day, and a choice closes it.
#[component]
pub fn Calendar(
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] value: Option<Signal<Option<CalendarDate>>>,
    #[prop(optional)] default_value: Option<CalendarDate>,
    #[prop(into, optional)] on_change: Option<Callback<CalendarDate>>,
    #[prop(into, optional)] min_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] max_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] is_disabled: Signal<bool>,
    #[prop(into, optional)] is_read_only: Signal<bool>,
    #[prop(into, optional)] is_invalid: Signal<bool>,
    #[prop(optional)] first_day_of_week: Option<WeekdayIndex>,
    #[prop(into, optional)] is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] today: Option<CalendarDate>,
) -> impl IntoView {
    let picker = use_context::<DatePickerState>();
    let value = picker.map(|picker| picker.day_value()).or(value);
    let on_change = picker.map(|picker| picker.day_change()).or(on_change);
    let picker_invalid = picker.map(|picker| picker.invalid());
    let is_invalid = picker_invalid.unwrap_or(is_invalid);
    view! {
        <CalendarRac
            aria_label=aria_label
            nostrip:value=value
            nostrip:default_value=default_value
            nostrip:on_change=on_change
            min_value=min_value
            max_value=max_value
            is_disabled=is_disabled
            is_read_only=is_read_only
            is_invalid=is_invalid
            nostrip:first_day_of_week=first_day_of_week
            nostrip:is_date_unavailable=is_date_unavailable
            class=root_class(class)
            nostrip:today=today
        >
            <CalendarHeader />
            <CalendarGrid />
        </CalendarRac>
    }
}

/// A month grid to choose a range of days, with the buttons that turn the
/// month. Inside a range picker it shows the picker's range, and a choice
/// closes it.
#[component]
pub fn RangeCalendar(
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] value: Option<Signal<Option<CalendarRange>>>,
    #[prop(optional)] default_value: Option<CalendarRange>,
    #[prop(into, optional)] on_change: Option<Callback<CalendarRange>>,
    #[prop(into, optional)] min_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] max_value: MaybeProp<CalendarDate>,
    #[prop(into, optional)] is_disabled: Signal<bool>,
    #[prop(into, optional)] is_read_only: Signal<bool>,
    #[prop(into, optional)] is_invalid: Signal<bool>,
    #[prop(optional)] first_day_of_week: Option<WeekdayIndex>,
    #[prop(into, optional)] is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] today: Option<CalendarDate>,
) -> impl IntoView {
    let picker = use_context::<DatePickerState>();
    let value = picker.map(|picker| picker.range_value()).or(value);
    let on_change = picker.map(|picker| picker.range_change()).or(on_change);
    let picker_invalid = picker.map(|picker| picker.invalid());
    let is_invalid = picker_invalid.unwrap_or(is_invalid);
    view! {
        <RangeCalendarRac
            aria_label=aria_label
            nostrip:value=value
            nostrip:default_value=default_value
            nostrip:on_change=on_change
            min_value=min_value
            max_value=max_value
            is_disabled=is_disabled
            is_read_only=is_read_only
            is_invalid=is_invalid
            nostrip:first_day_of_week=first_day_of_week
            nostrip:is_date_unavailable=is_date_unavailable
            class=root_class(class)
            nostrip:today=today
        >
            <CalendarHeader />
            <CalendarGrid is_range=true />
        </RangeCalendarRac>
    }
}
