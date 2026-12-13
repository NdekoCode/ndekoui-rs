//! The calendar primitive with the date pickers' micro-interactions: a
//! picked day settles in, a range grows from its start to its end, a new
//! month slides in from the side it comes from and the card resizes to the
//! number of weeks.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{
    CaptionDropdowns, CaptionLabel, DayButtonContent, DayPickerMode, DayPickerPart, DaySelection,
    Matcher, MonthFrameProps, MonthGrid, WeekNumberContent,
};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::calendar::Calendar;

const MONTH_SHIFT_PX: f64 = 12.0;

const RANGE_STEP_MS: i64 = 12;

const RANGE_GROWTH_MAX_MS: i64 = 240;

const MONTH_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const MONTH_AT_REST: Target = Target {
    opacity: Some(1.0),
    x: Some(0.0),
    ..Target::NONE
};

/// A month that is turned away goes at once, as motion's keyed element
/// does outside `AnimatePresence`.
const MONTH_GONE: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SETTLING_DAY_BUTTON: &str = concat!(
    "transition-[color,background-color,border-radius,box-shadow,scale] ease-(--ease-out-strong) active:scale-90 ",
    "group-[.range-middle]:[transition-delay:var(--range-delay),var(--range-delay),0ms,0ms,0ms]",
);

/// The month a frame shows and the way the last turn went: -1 back, 1 on,
/// 0 for the first month.
#[derive(Clone, Copy, PartialEq)]
struct ShownMonth {
    time: i64,
    direction: i64,
}

/// The frame's month once it shows the month starting `time` days after
/// the epoch.
fn shown_after(previous: Option<&ShownMonth>, time: i64) -> ShownMonth {
    let Some(previous) = previous else {
        return ShownMonth { time, direction: 0 };
    };
    let is_same = previous.time == time;
    if is_same {
        return *previous;
    }
    let step = time - previous.time;
    let direction = step.signum();
    ShownMonth { time, direction }
}

fn time_of(shown: &ShownMonth) -> i64 {
    shown.time
}

/// A new month comes from the side it was turned from; with reduced
/// motion it only fades in.
fn month_enter_of(direction: i64, should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return MONTH_GONE;
    }
    let offset = direction as f64 * MONTH_SHIFT_PX;
    Target {
        opacity: Some(0.0),
        x: Some(offset),
        ..Target::NONE
    }
}

fn month_motion_of(direction: i64, should_reduce_motion: bool) -> PresenceMotion {
    let enter = month_enter_of(direction, should_reduce_motion);
    PresenceMotion {
        initial: enter,
        animate: MONTH_AT_REST,
        exit: MONTH_GONE,
        transition: MONTH_TRANSITION,
        delay: 0.0,
        exit_transition: Transition::Instant,
        exit_delay: 0.0,
    }
}

/// The range's first day, none for a day or several days.
fn range_start_of(selected: Option<&DaySelection>) -> Option<CalendarDate> {
    let Some(DaySelection::Range(Some(range))) = selected else {
        return None;
    };
    range.from
}

/// How long a day of the range waits before it takes the range's look:
/// 12ms per day from the range's start, at most 240ms.
fn range_delay_of(day: CalendarDate, range_start: Option<CalendarDate>) -> i64 {
    let Some(range_start) = range_start else {
        return 0;
    };
    let step = day.days_since(range_start);
    let delay = step * RANGE_STEP_MS;
    let capped_delay = delay.min(RANGE_GROWTH_MAX_MS);
    capped_delay.max(0)
}

/// Each day's `--range-delay`, so a range grows from its start to its end.
fn range_delay_style(day: CalendarDate, selected: Option<&DaySelection>) -> Option<String> {
    let range_start = range_start_of(selected);
    let delay = range_delay_of(day, range_start);
    Some(format!("--range-delay:{delay}ms"))
}

/// The caller's classes with the settling press on the day buttons, before
/// the caller's own day button classes.
fn with_settling_days(overrides: &[(DayPickerPart, String)]) -> Vec<(DayPickerPart, String)> {
    let mut names = Vec::new();
    let mut caller_day_button = String::new();
    for (part, value) in overrides {
        let is_day_button = *part == DayPickerPart::DayButton;
        if is_day_button {
            caller_day_button = value.clone();
            continue;
        }
        names.push((*part, value.clone()));
    }
    let day_button = cn(&[SETTLING_DAY_BUTTON, &caller_day_button]);
    names.push((DayPickerPart::DayButton, day_button));
    names
}

/// A month in a card that eases to its size, sliding in from the side it
/// is turned from: the calendar's `Month`.
fn sliding_month(props: MonthFrameProps) -> AnyView {
    let MonthFrameProps {
        month,
        display_index,
        class,
        children,
    } = props;
    let shown = Memo::new(move |previous: Option<&ShownMonth>| {
        let first_day = month.get();
        let time = first_day.days_since_epoch();
        shown_after(previous, time)
    });
    let swap = use_swap(shown, time_of);
    let should_reduce_motion = use_prefers_reduced_motion();
    let index_text = display_index.to_string();

    view! {
        <div data-display-index=index_text class=class>
            <AnimatedSize>
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <MonthSlide
                        shown=row.item
                        live=shown
                        presence=row.presence
                        should_reduce_motion=should_reduce_motion
                        content=children.clone()
                    />
                </For>
            </AnimatedSize>
        </div>
    }
    .into_any()
}

/// One month of the frame: it draws the month while it is the one on show,
/// and nothing once it is turned away.
#[component]
fn MonthSlide(
    shown: ShownMonth,
    live: Memo<ShownMonth>,
    presence: PresenceRow,
    should_reduce_motion: Signal<bool>,
    content: ChildrenFn,
) -> impl IntoView {
    let motion = Signal::derive(move || {
        let reduces = should_reduce_motion.get();
        month_motion_of(shown.direction, reduces)
    });
    let presence = use_row_presence(presence, motion);
    let own_time = shown.time;
    let inside = move || {
        let is_on_show = live.with(|live| live.time == own_time);
        if !is_on_show {
            return None;
        }
        Some(content())
    };

    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {inside}
        </div>
    }
}

/// The calendar with the date pickers' micro-interactions: a picked day
/// settles in, a range grows from its start to its end, a new month slides
/// in from the side it comes from and the card resizes to the number of
/// weeks. `today` is the day the server draws the month around.
#[component]
pub fn AnimatedCalendar(
    today: CalendarDate,
    #[prop(into, optional)] mode: MaybeProp<DayPickerMode>,
    #[prop(into, optional)] selected: MaybeProp<DaySelection>,
    #[prop(into, optional)] on_select: Option<Callback<DaySelection>>,
    #[prop(into, optional)] month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] default_month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] on_month_change: Option<Callback<CalendarDate>>,
    #[prop(into, optional)] number_of_months: MaybeProp<u32>,
    #[prop(into, optional)] paged_navigation: Signal<bool>,
    #[prop(into, optional)] hide_navigation: Signal<bool>,
    #[prop(into, optional)] start_month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] end_month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] show_outside_days: MaybeProp<bool>,
    #[prop(into, optional)] fixed_weeks: Signal<bool>,
    #[prop(into, optional)] show_week_number: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<Vec<Matcher>>,
    #[prop(into, optional)] exclude_disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] class_names: Signal<Vec<(DayPickerPart, String)>>,
    #[prop(optional)] caption_label: Option<CaptionLabel>,
    #[prop(optional)] month_grid: Option<MonthGrid>,
    #[prop(optional)] day_button_content: Option<DayButtonContent>,
    #[prop(optional)] week_number_content: Option<WeekNumberContent>,
    #[prop(optional)] caption_dropdowns: Option<CaptionDropdowns>,
) -> impl IntoView {
    let names = Signal::derive(move || class_names.with(|overrides| with_settling_days(overrides)));

    view! {
        <Calendar
            today=today
            mode=mode
            selected=selected
            nostrip:on_select=on_select
            month=month
            default_month=default_month
            nostrip:on_month_change=on_month_change
            number_of_months=number_of_months
            paged_navigation=paged_navigation
            hide_navigation=hide_navigation
            start_month=start_month
            end_month=end_month
            show_outside_days=show_outside_days
            fixed_weeks=fixed_weeks
            show_week_number=show_week_number
            disabled=disabled
            exclude_disabled=exclude_disabled
            class=class
            class_names=names
            month_frame=sliding_month
            day_style=range_delay_style
            nostrip:caption_label=caption_label
            nostrip:month_grid=month_grid
            nostrip:day_button_content=day_button_content
            nostrip:week_number_content=week_number_content
            nostrip:caption_dropdowns=caption_dropdowns
        />
    }
}
