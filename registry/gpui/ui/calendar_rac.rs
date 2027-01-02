use ndekoui_gpui::aria_calendar::{
    Calendar as CalendarRac, CalendarButton as ButtonRac, CalendarCellDay, CalendarDate,
    CalendarGrid as CalendarGridRac, CalendarHeading as HeadingRac, CalendarRange, CalendarSlot,
    RangeCalendar as RangeCalendarRac, WeekdayIndex,
};
use ndekoui_gpui::aria_date_picker::DatePickerState;
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;

const CELL: f32 = 36.0;

const TEXT: f32 = 13.0;

fn nav_button() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .size(px(32.0))
        .items_center()
        .justify_center()
        .rounded_full()
        .text_color(theme.muted_foreground)
        .transition(Moves::ALL, 150, Curve::OutStrong)
        .when_data("hovered", |look| {
            look.bg(theme.foreground.opacity(0.05))
                .text_color(theme.foreground)
        })
        .when_data("pressed", |look| look.scale(0.97))
        .when_data("focus-visible", |look| {
            look.ring(px(3.0), theme.ring.opacity(0.25))
        })
}

fn calendar_header() -> impl IntoElement {
    let heading = Look::new()
        .flex_grow(1.0)
        .text_center()
        .text_size(px(TEXT))
        .font_weight(FontWeight::MEDIUM);
    let icon = Look::new().size(px(16.0));
    let previous = ButtonRac::new()
        .which(CalendarSlot::Previous)
        .look(nav_button())
        .child(ChevronLeftIcon::new().look(icon.clone()));
    let next = ButtonRac::new()
        .which(CalendarSlot::Next)
        .look(nav_button())
        .child(ChevronRightIcon::new().look(icon));
    div()
        .flex()
        .w_full()
        .items_center()
        .gap(px(4.0))
        .pb(px(4.0))
        .child(previous)
        .child(HeadingRac::new().look(heading))
        .child(next)
}

fn cell() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .size(px(CELL))
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .rounded(theme.radius_md)
        .p_0()
        .text_size(px(TEXT))
        .font_weight(FontWeight::NORMAL)
        .tabular()
        .text_color(theme.foreground)
        .transition(Moves::ALL, 150, Curve::OutStrong)
        .when_data("pressed", |look| look.scale(0.9))
        .when_data("hovered", |look| look.bg(theme.foreground.opacity(0.05)))
        .when_data("selected", |look| {
            look.bg(theme.primary).text_color(theme.primary_foreground)
        })
        .when_data("focus-visible", |look| {
            look.z(10).ring(px(3.0), theme.ring.opacity(0.25))
        })
        .when_data("disabled", |look| look.pointer_events_none().opacity(0.3))
        .when_data("unavailable", |look| {
            look.pointer_events_none().line_through().opacity(0.3)
        })
}

fn range_cell() -> Look {
    let theme = theme();
    let radius = theme.radius_md;
    Look::new()
        .when_data("selected", |look| {
            look.rounded(px(0.0))
                .bg(theme.primary.opacity(0.08))
                .text_color(theme.foreground)
        })
        .when_data("selection-start", |look| {
            look.rounded_l(radius)
                .bg(theme.primary)
                .text_color(theme.primary_foreground)
        })
        .when_data("selection-end", |look| {
            look.rounded_r(radius)
                .bg(theme.primary)
                .text_color(theme.primary_foreground)
        })
        .when_data("invalid", |look| {
            look.bg(theme.destructive.opacity(0.1))
                .when_data("selection-start", |look| look.bg(theme.destructive))
                .when_data("selection-end", |look| look.bg(theme.destructive))
        })
}

fn today_dot() -> Look {
    Look::new().after(|look| {
        look.absolute()
            .left(relative(0.5))
            .bottom(px(4.0))
            .z(10)
            .size(px(3.0))
            .translate_x(relative(-0.5))
            .rounded_full()
            .bg(theme().primary)
    })
}

fn light_dot(look: Look) -> Look {
    look.after(|look| look.bg(theme().primary_foreground))
}

fn today_dot_of(is_range: bool) -> Look {
    let dot = today_dot();
    if is_range {
        return dot
            .when_data("selection-end", light_dot)
            .when_data("selection-start", light_dot);
    }
    dot.when_data("selected", light_dot)
}

fn look_of_day(is_range: bool, day: CalendarCellDay) -> Look {
    let mut looks = vec![cell()];
    if is_range {
        looks.push(range_cell());
    }
    if day.is_today {
        looks.push(today_dot_of(is_range));
    }
    cn(looks)
}

fn calendar_grid(is_range: bool) -> impl IntoElement {
    let theme = theme();
    let header_cell = Look::new()
        .size(px(CELL))
        .rounded(theme.radius_md)
        .p_0()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground);
    let body = Look::new().descendants("td", |look| look.px_0().py(px(1.0)));
    CalendarGridRac::new()
        .header_cell_look(header_cell)
        .body_look(body)
        .cell_look(move |day| look_of_day(is_range, day))
}

pub struct Calendar {
    key: Key,
    aria_label: Option<SharedString>,
    value: Option<ReadSignal<Option<CalendarDate>>>,
    default_value: Option<CalendarDate>,
    on_change: Option<EventHandler<CalendarDate>>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    is_disabled: bool,
    is_read_only: bool,
    is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    today: Option<CalendarDate>,
    look: Look,
}

component!(Calendar);
ndekoui_gpui::default_new!(Calendar);

impl Calendar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            aria_label: None,
            value: None,
            default_value: None,
            on_change: None,
            min_value: None,
            max_value: None,
            is_disabled: false,
            is_read_only: false,
            is_invalid: false,
            first_day_of_week: None,
            is_date_unavailable: None,
            today: None,
            look: Look::new(),
        }
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn value(mut self, value: ReadSignal<Option<CalendarDate>>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: CalendarDate) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(CalendarDate) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn min_value(mut self, min_value: CalendarDate) -> Self {
        self.min_value = Some(min_value);
        self
    }

    pub fn max_value(mut self, max_value: CalendarDate) -> Self {
        self.max_value = Some(max_value);
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn is_read_only(mut self, is_read_only: bool) -> Self {
        self.is_read_only = is_read_only;
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn first_day_of_week(mut self, first_day_of_week: WeekdayIndex) -> Self {
        self.first_day_of_week = Some(first_day_of_week);
        self
    }

    pub fn is_date_unavailable(
        mut self,
        is_date_unavailable: impl Fn(CalendarDate) -> bool + 'static,
    ) -> Self {
        self.is_date_unavailable = Some(Callback::new(is_date_unavailable));
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picker = try_use_context::<DatePickerState>(window, cx);
        let picker = picker.as_ref();
        let value = picker.map(DatePickerState::day_value).or(self.value);
        let on_change = picker.map(DatePickerState::day_change).or(self.on_change);
        let picker_invalid = picker.map(DatePickerState::is_invalid);
        let is_invalid = picker_invalid.unwrap_or(self.is_invalid);
        CalendarRac::new()
            .is_disabled(self.is_disabled)
            .is_read_only(self.is_read_only)
            .is_invalid(is_invalid)
            .look(cn([Look::new().w_fit(), self.look]))
            .when_some(self.aria_label, CalendarRac::aria_label)
            .when_some(value, CalendarRac::value)
            .when_some(self.default_value, CalendarRac::default_value)
            .when_some(on_change, |calendar, on_change| {
                calendar.on_change(move |day| on_change.call(day))
            })
            .when_some(self.min_value, CalendarRac::min_value)
            .when_some(self.max_value, CalendarRac::max_value)
            .when_some(self.first_day_of_week, CalendarRac::first_day_of_week)
            .when_some(self.is_date_unavailable, |calendar, is_unavailable| {
                calendar.is_date_unavailable(move |day| is_unavailable.call(day))
            })
            .when_some(self.today, CalendarRac::today)
            .child(calendar_header())
            .child(calendar_grid(false))
    }
}

pub struct RangeCalendar {
    key: Key,
    aria_label: Option<SharedString>,
    value: Option<ReadSignal<Option<CalendarRange>>>,
    default_value: Option<CalendarRange>,
    on_change: Option<EventHandler<CalendarRange>>,
    min_value: Option<CalendarDate>,
    max_value: Option<CalendarDate>,
    is_disabled: bool,
    is_read_only: bool,
    is_invalid: bool,
    first_day_of_week: Option<WeekdayIndex>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    today: Option<CalendarDate>,
    look: Look,
}

component!(RangeCalendar);
ndekoui_gpui::default_new!(RangeCalendar);

impl RangeCalendar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            aria_label: None,
            value: None,
            default_value: None,
            on_change: None,
            min_value: None,
            max_value: None,
            is_disabled: false,
            is_read_only: false,
            is_invalid: false,
            first_day_of_week: None,
            is_date_unavailable: None,
            today: None,
            look: Look::new(),
        }
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn value(mut self, value: ReadSignal<Option<CalendarRange>>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: CalendarRange) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(CalendarRange) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn min_value(mut self, min_value: CalendarDate) -> Self {
        self.min_value = Some(min_value);
        self
    }

    pub fn max_value(mut self, max_value: CalendarDate) -> Self {
        self.max_value = Some(max_value);
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn is_read_only(mut self, is_read_only: bool) -> Self {
        self.is_read_only = is_read_only;
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn first_day_of_week(mut self, first_day_of_week: WeekdayIndex) -> Self {
        self.first_day_of_week = Some(first_day_of_week);
        self
    }

    pub fn is_date_unavailable(
        mut self,
        is_date_unavailable: impl Fn(CalendarDate) -> bool + 'static,
    ) -> Self {
        self.is_date_unavailable = Some(Callback::new(is_date_unavailable));
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for RangeCalendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picker = try_use_context::<DatePickerState>(window, cx);
        let picker = picker.as_ref();
        let value = picker.map(DatePickerState::range_value).or(self.value);
        let on_change = picker.map(DatePickerState::range_change).or(self.on_change);
        let picker_invalid = picker.map(DatePickerState::is_invalid);
        let is_invalid = picker_invalid.unwrap_or(self.is_invalid);
        RangeCalendarRac::new()
            .is_disabled(self.is_disabled)
            .is_read_only(self.is_read_only)
            .is_invalid(is_invalid)
            .look(cn([Look::new().w_fit(), self.look]))
            .when_some(self.aria_label, RangeCalendarRac::aria_label)
            .when_some(value, RangeCalendarRac::value)
            .when_some(self.default_value, RangeCalendarRac::default_value)
            .when_some(on_change, |calendar, on_change| {
                calendar.on_change(move |range| on_change.call(range))
            })
            .when_some(self.min_value, RangeCalendarRac::min_value)
            .when_some(self.max_value, RangeCalendarRac::max_value)
            .when_some(self.first_day_of_week, RangeCalendarRac::first_day_of_week)
            .when_some(self.is_date_unavailable, |calendar, is_unavailable| {
                calendar.is_date_unavailable(move |day| is_unavailable.call(day))
            })
            .when_some(self.today, RangeCalendarRac::today)
            .child(calendar_header())
            .child(calendar_grid(true))
    }
}
