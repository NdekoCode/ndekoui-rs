//! The calendar primitive with the date pickers' micro-interactions: a
//! picked day settles in, a range grows from its start to its end, a new
//! month slides in from the side it comes from and the card resizes to the
//! number of weeks.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{
    CaptionDropdowns, CaptionLabel, DayButtonContent, DayPickerMode, DayPickerPart, DaySelection,
    DayStyle, Matcher, MonthFrame, MonthFrameProps, MonthGrid, WeekNumberContent,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceItem, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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
fn shown_after(previous: ShownMonth, time: i64) -> ShownMonth {
    let is_same = previous.time == time;
    if is_same {
        return previous;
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

/// The calendar's `Month`: the picker draws it while it draws, so the
/// frame with its state is a component.
fn sliding_month(props: MonthFrameProps) -> Element {
    rsx! {
        SlidingMonth {
            month: props.month,
            display_index: props.display_index,
            class: props.class,
            children: props.children,
        }
    }
}

/// The month's content while it is the one on show, nothing once it is
/// turned away.
fn content_of(is_on_show: bool, children: &Element) -> Element {
    if is_on_show {
        return children.clone();
    }
    rsx! {}
}

fn month_slide(
    row: PresenceItem<i64, ShownMonth>,
    live_time: i64,
    should_reduce_motion: bool,
    children: &Element,
) -> Element {
    let is_on_show = row.key == live_time;
    let content = content_of(is_on_show, children);
    let motion = month_motion_of(row.item.direction, should_reduce_motion);
    rsx! {
        MonthSlide { key: "{row.key}", presence: row.presence, motion, {content} }
    }
}

/// A month in a card that eases to its size, sliding in from the side it
/// is turned from.
#[component]
fn SlidingMonth(
    month: CalendarDate,
    display_index: usize,
    class: String,
    children: Element,
) -> Element {
    let time = month.days_since_epoch();
    // A value no one listens to: the frame keeps the way the last turn went
    // without drawing again.
    let mut held = use_hook(|| CopyValue::new(ShownMonth { time, direction: 0 }));
    let previous = held.cloned();
    let shown = shown_after(previous, time);
    held.set(shown);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces = should_reduce_motion();
    let swap = use_swap(&shown, time_of);
    let rows = swap.rows();
    let slides = rows
        .into_iter()
        .map(|row| month_slide(row, time, reduces, &children));
    let index_text = display_index.to_string();

    rsx! {
        div { "data-display-index": index_text, class,
            AnimatedSize { {slides} }
        }
    }
}

/// One month of the frame, entering from its side and going at once.
#[component]
fn MonthSlide(presence: PresenceRow, motion: PresenceMotion, children: Element) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// The calendar with the date pickers' micro-interactions: a picked day
/// settles in, a range grows from its start to its end, a new month slides
/// in from the side it comes from and the card resizes to the number of
/// weeks. `today` is the day the server draws the month around.
#[component]
pub fn AnimatedCalendar(
    today: CalendarDate,
    mode: Option<DayPickerMode>,
    selected: Option<DaySelection>,
    on_select: Option<EventHandler<DaySelection>>,
    month: Option<CalendarDate>,
    default_month: Option<CalendarDate>,
    on_month_change: Option<EventHandler<CalendarDate>>,
    number_of_months: Option<u32>,
    #[props(default)] paged_navigation: bool,
    #[props(default)] hide_navigation: bool,
    start_month: Option<CalendarDate>,
    end_month: Option<CalendarDate>,
    show_outside_days: Option<bool>,
    #[props(default)] fixed_weeks: bool,
    #[props(default)] show_week_number: bool,
    #[props(default)] disabled: Vec<Matcher>,
    #[props(default)] exclude_disabled: bool,
    #[props(into)] class: Option<String>,
    #[props(default)] class_names: Vec<(DayPickerPart, String)>,
    caption_label: Option<CaptionLabel>,
    month_grid: Option<MonthGrid>,
    day_button_content: Option<DayButtonContent>,
    week_number_content: Option<WeekNumberContent>,
    caption_dropdowns: Option<CaptionDropdowns>,
) -> Element {
    let names = with_settling_days(&class_names);

    rsx! {
        Calendar {
            today,
            mode,
            selected,
            on_select,
            month,
            default_month,
            on_month_change,
            number_of_months,
            paged_navigation,
            hide_navigation,
            start_month,
            end_month,
            show_outside_days,
            fixed_weeks,
            show_week_number,
            disabled,
            exclude_disabled,
            class,
            class_names: names,
            month_frame: MonthFrame(sliding_month),
            day_style: DayStyle(range_delay_style),
            caption_label,
            month_grid,
            day_button_content,
            week_number_content,
            caption_dropdowns,
        }
    }
}
