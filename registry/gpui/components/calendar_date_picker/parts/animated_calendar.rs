use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{
    CaptionDropdowns, CaptionLabel, DayButtonContent, DayPickerMode, DayPickerPart, DaySelection,
    DayStyle, Matcher, MonthFrame, MonthFrameProps, MonthGrid, WeekNumberContent,
};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceItem, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::{CopyValue, use_hook};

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

const MONTH_GONE: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

fn settling_day_button_look() -> Look {
    Look::new()
        .transition(
            Moves::COLORS | Moves::SIZE | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::OutStrong,
        )
        .group_data("group", "range-middle", |look| {
            look.using(|look, vars| look.transition_delay((vars.number("range-delay")) as u64))
        })
        .active(|look| look.scale(0.9))
}

#[derive(Clone, Copy, PartialEq)]
struct ShownMonth {
    time: i64,
    direction: i64,
}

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

fn range_start_of(selected: Option<&DaySelection>) -> Option<CalendarDate> {
    let Some(DaySelection::Range(Some(range))) = selected else {
        return None;
    };
    range.from
}

fn range_delay_of(day: CalendarDate, range_start: Option<CalendarDate>) -> i64 {
    let Some(range_start) = range_start else {
        return 0;
    };
    let step = day.days_since(range_start);
    let delay = step * RANGE_STEP_MS;
    let capped_delay = delay.min(RANGE_GROWTH_MAX_MS);
    capped_delay.max(0)
}

fn range_delay_style(day: CalendarDate, selected: Option<&DaySelection>) -> Option<Look> {
    let range_start = range_start_of(selected);
    let delay = range_delay_of(day, range_start);
    Some(Look::new().var("range-delay", delay as f32))
}

fn with_settling_days(overrides: &[(DayPickerPart, Look)]) -> Vec<(DayPickerPart, Look)> {
    let mut names = Vec::new();
    let mut caller_day_button = Look::new();
    for (part, value) in overrides {
        let is_day_button = *part == DayPickerPart::DayButton;
        if is_day_button {
            caller_day_button = value.clone();
            continue;
        }
        names.push((*part, value.clone()));
    }
    let day_button = cn([settling_day_button_look(), caller_day_button]);
    names.push((DayPickerPart::DayButton, day_button));
    names
}

fn sliding_month(props: MonthFrameProps) -> AnyElement {
    let sliding = SlidingMonth::new(props.month)
        .look(props.look)
        .child(props.children);
    sliding.into_any_element()
}

/// The month that leaves goes without its days: they are already drawn in the one that comes.
fn month_slide(
    row: PresenceItem<i64, ShownMonth>,
    live_time: i64,
    should_reduce_motion: bool,
    days: &mut Vec<AnyElement>,
) -> MonthSlide {
    let is_on_show = row.key == live_time;
    let motion = month_motion_of(row.item.direction, should_reduce_motion);
    let slide = MonthSlide::new(row.presence, motion).key(row.key as u64);
    if !is_on_show {
        return slide;
    }
    slide.children(days.drain(..))
}

struct SlidingMonth {
    key: Key,
    month: CalendarDate,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SlidingMonth);

impl SlidingMonth {
    #[track_caller]
    pub fn new(month: CalendarDate) -> Self {
        Self {
            key: Key::here(),
            month,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SlidingMonth {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SlidingMonth {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let time = self.month.days_since_epoch();
        let first = ShownMonth { time, direction: 0 };
        let held = use_hook(window, cx, || CopyValue::new(first));
        let shown = shown_after(held.get(), time);
        held.set(shown);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx)();
        let swap = use_swap(window, cx, &shown, time_of);
        let mut days = self.children;
        let rows = swap.rows();
        let slides = rows
            .into_iter()
            .map(|row| month_slide(row, time, should_reduce_motion, &mut days));
        let slides: Vec<MonthSlide> = slides.collect();
        div()
            .look(self.look)
            .child(AnimatedSize::new().children(slides))
    }
}

struct MonthSlide {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(MonthSlide);

impl MonthSlide {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            children: Vec::new(),
        }
    }
}

impl ParentElement for MonthSlide {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MonthSlide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .children(children)
            .carried(presence)
    }
}

pub struct AnimatedCalendar {
    key: Key,
    today: CalendarDate,
    mode: Option<DayPickerMode>,
    selected: Option<DaySelection>,
    on_select: Option<EventHandler<DaySelection>>,
    month: Option<CalendarDate>,
    default_month: Option<CalendarDate>,
    on_month_change: Option<EventHandler<CalendarDate>>,
    number_of_months: Option<u32>,
    paged_navigation: bool,
    hide_navigation: bool,
    start_month: Option<CalendarDate>,
    end_month: Option<CalendarDate>,
    show_outside_days: Option<bool>,
    fixed_weeks: bool,
    show_week_number: bool,
    disabled: Vec<Matcher>,
    exclude_disabled: bool,
    look: Option<Look>,
    class_names: Vec<(DayPickerPart, Look)>,
    caption_label: Option<CaptionLabel>,
    month_grid: Option<MonthGrid>,
    day_button_content: Option<DayButtonContent>,
    week_number_content: Option<WeekNumberContent>,
    caption_dropdowns: Option<CaptionDropdowns>,
}

component!(AnimatedCalendar);

#[allow(dead_code)]
impl AnimatedCalendar {
    #[track_caller]
    pub fn new(today: CalendarDate) -> Self {
        Self {
            key: Key::here(),
            today,
            mode: None,
            selected: None,
            on_select: None,
            month: None,
            default_month: None,
            on_month_change: None,
            number_of_months: None,
            paged_navigation: false,
            hide_navigation: false,
            start_month: None,
            end_month: None,
            show_outside_days: None,
            fixed_weeks: false,
            show_week_number: false,
            disabled: Default::default(),
            exclude_disabled: false,
            look: None,
            class_names: Default::default(),
            caption_label: None,
            month_grid: None,
            day_button_content: None,
            week_number_content: None,
            caption_dropdowns: None,
        }
    }

    pub fn mode(mut self, mode: DayPickerMode) -> Self {
        self.mode = Some(mode);
        self
    }

    pub fn selected(mut self, selected: DaySelection) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(DaySelection) + 'static) -> Self {
        self.on_select = Some(Callback::new(on_select));
        self
    }

    pub fn month(mut self, month: CalendarDate) -> Self {
        self.month = Some(month);
        self
    }

    pub fn default_month(mut self, default_month: CalendarDate) -> Self {
        self.default_month = Some(default_month);
        self
    }

    pub fn on_month_change(mut self, on_month_change: impl Fn(CalendarDate) + 'static) -> Self {
        self.on_month_change = Some(Callback::new(on_month_change));
        self
    }

    pub fn number_of_months(mut self, number_of_months: u32) -> Self {
        self.number_of_months = Some(number_of_months);
        self
    }

    pub fn paged_navigation(mut self, paged_navigation: bool) -> Self {
        self.paged_navigation = paged_navigation;
        self
    }

    pub fn hide_navigation(mut self, hide_navigation: bool) -> Self {
        self.hide_navigation = hide_navigation;
        self
    }

    pub fn start_month(mut self, start_month: CalendarDate) -> Self {
        self.start_month = Some(start_month);
        self
    }

    pub fn end_month(mut self, end_month: CalendarDate) -> Self {
        self.end_month = Some(end_month);
        self
    }

    pub fn show_outside_days(mut self, show_outside_days: bool) -> Self {
        self.show_outside_days = Some(show_outside_days);
        self
    }

    pub fn fixed_weeks(mut self, fixed_weeks: bool) -> Self {
        self.fixed_weeks = fixed_weeks;
        self
    }

    pub fn show_week_number(mut self, show_week_number: bool) -> Self {
        self.show_week_number = show_week_number;
        self
    }

    pub fn disabled(mut self, disabled: Vec<Matcher>) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn exclude_disabled(mut self, exclude_disabled: bool) -> Self {
        self.exclude_disabled = exclude_disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn class_names(mut self, class_names: Vec<(DayPickerPart, Look)>) -> Self {
        self.class_names = class_names;
        self
    }

    pub fn caption_label(mut self, caption_label: CaptionLabel) -> Self {
        self.caption_label = Some(caption_label);
        self
    }

    pub fn month_grid(mut self, month_grid: MonthGrid) -> Self {
        self.month_grid = Some(month_grid);
        self
    }

    pub fn day_button_content(mut self, day_button_content: DayButtonContent) -> Self {
        self.day_button_content = Some(day_button_content);
        self
    }

    pub fn week_number_content(mut self, week_number_content: WeekNumberContent) -> Self {
        self.week_number_content = Some(week_number_content);
        self
    }

    pub fn caption_dropdowns(mut self, caption_dropdowns: CaptionDropdowns) -> Self {
        self.caption_dropdowns = Some(caption_dropdowns);
        self
    }
}

impl RenderOnce for AnimatedCalendar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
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
            look,
            class_names,
            caption_label,
            month_grid,
            day_button_content,
            week_number_content,
            caption_dropdowns,
            ..
        } = self;

        let names = with_settling_days(&class_names);

        Calendar::new()
            .look(look.unwrap_or_default())
            .today(today)
            .when_some(mode, |parent, mode| parent.mode(mode))
            .when_some(selected, |parent, selected| parent.selected(selected))
            .when_some(on_select, |parent, on_select| {
                parent.on_select(move |event| on_select.call(event))
            })
            .when_some(month, |parent, month| parent.month(month))
            .when_some(default_month, |parent, default_month| {
                parent.default_month(default_month)
            })
            .when_some(on_month_change, |parent, on_month_change| {
                parent.on_month_change(move |event| on_month_change.call(event))
            })
            .when_some(number_of_months, |parent, number_of_months| {
                parent.number_of_months(number_of_months)
            })
            .paged_navigation(paged_navigation)
            .hide_navigation(hide_navigation)
            .when_some(start_month, |parent, start_month| {
                parent.start_month(start_month)
            })
            .when_some(end_month, |parent, end_month| parent.end_month(end_month))
            .when_some(show_outside_days, |parent, show_outside_days| {
                parent.show_outside_days(show_outside_days)
            })
            .fixed_weeks(fixed_weeks)
            .show_week_number(show_week_number)
            .disabled(disabled)
            .exclude_disabled(exclude_disabled)
            .class_names(names)
            .month_frame(MonthFrame(sliding_month))
            .day_style(DayStyle(range_delay_style))
            .when_some(caption_label, |parent, caption_label| {
                parent.caption_label(caption_label)
            })
            .when_some(month_grid, |parent, month_grid| {
                parent.month_grid(month_grid)
            })
            .when_some(day_button_content, |parent, day_button_content| {
                parent.day_button_content(day_button_content)
            })
            .when_some(week_number_content, |parent, week_number_content| {
                parent.week_number_content(week_number_content)
            })
            .when_some(caption_dropdowns, |parent, caption_dropdowns| {
                parent.caption_dropdowns(caption_dropdowns)
            })
    }
}
