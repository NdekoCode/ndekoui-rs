use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::event_calendar::parts::calendar_time::Moment;
use crate::components::event_calendar::parts::index::MiniMonth;
use crate::components::event_calendar::parts::types::{
    CalendarEvent, EventColor, EventColorOption,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
}

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);
const FADE_IN: Transition = Transition::tween(0.15, EASE_OUT);
const FADE_OUT: Transition = Transition::tween(0.1, EASE_OUT);

fn exit_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    FADE_OUT
}

fn show_all_fade_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition: FADE_IN,
        delay: 0.0,
        exit_transition: exit_transition_of(should_reduce_motion),
        exit_delay: 0.0,
    }
}

fn calendar_tint_of(color: EventColor) -> Look {
    Look::new().var("primary", css_color(color.token()))
}

fn is_calendar_shown(hidden_colors: &[EventColor], color: EventColor) -> bool {
    !hidden_colors.contains(&color)
}

struct CalendarRow {
    key: Key,
    calendar: &'static EventColorOption,
    is_shown: bool,
    on_toggle: EventHandler<EventColor>,
}

component!(CalendarRow);

impl CalendarRow {
    #[track_caller]
    pub fn new(calendar: &'static EventColorOption) -> Self {
        Self {
            key: Key::here(),
            calendar,
            is_shown: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(EventColor) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for CalendarRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            calendar,
            is_shown,
            on_toggle,
            ..
        } = self;

        let color = calendar.value;
        div().child(
            html::label()
                .look(row_look())
                .child(
                    Checkbox::new()
                        .look(calendar_tint_of(color))
                        .checked(is_shown)
                        .on_checked_change(move |_: bool| on_toggle.call(color)),
                )
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().truncate())
                        .child(calendar.label),
                ),
        )
    }
}

fn calendar_row_of(
    calendar: &'static EventColorOption,
    hidden_colors: &[EventColor],
    on_toggle: EventHandler<EventColor>,
) -> AnyElement {
    let token = calendar.value.token();
    let is_shown = is_calendar_shown(hidden_colors, calendar.value);
    CalendarRow::new(calendar)
        .key(token)
        .is_shown(is_shown)
        .on_toggle(move |event| on_toggle.call(event))
        .into_any_element()
}

struct CalendarList {
    key: Key,
    calendars: &'static [EventColorOption],
    hidden_colors: Vec<EventColor>,
    on_toggle: EventHandler<EventColor>,
    on_show_all: EventHandler<()>,
}

component!(CalendarList);

impl CalendarList {
    #[track_caller]
    pub fn new(calendars: &'static [EventColorOption], hidden_colors: Vec<EventColor>) -> Self {
        Self {
            key: Key::here(),
            calendars,
            hidden_colors,
            on_toggle: Callback::new(|_| {}),
            on_show_all: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(EventColor) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_show_all(mut self, on_show_all: impl Fn(()) + 'static) -> Self {
        self.on_show_all = Callback::new(on_show_all);
        self
    }
}

impl RenderOnce for CalendarList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            calendars,
            hidden_colors,
            on_toggle,
            on_show_all,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let has_hidden = !hidden_colors.is_empty();
        let fade = show_all_fade_of(should_reduce_motion());
        let show_all = use_presence(window, cx, has_hidden, fade);
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pl_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("My calendars"),
                    )
                    .when(show_all.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(show_all.look())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| on_show_all.call(()))
                                        .child("Show all"),
                                )
                                .carried(show_all),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .children(calendars.iter().map(|calendar| {
                        calendar_row_of(calendar, &hidden_colors, on_toggle.clone())
                    })),
            )
    }
}

pub struct CalendarSidebar {
    key: Key,
    events: Vec<CalendarEvent>,
    date: Moment,
    shown_month: CalendarDate,
    on_shown_month_change: EventHandler<CalendarDate>,
    on_pick_day: EventHandler<Moment>,
    calendars: &'static [EventColorOption],
    hidden_colors: Vec<EventColor>,
    on_toggle_calendar: EventHandler<EventColor>,
    on_show_all_calendars: EventHandler<()>,
    on_create: EventHandler<()>,
}

component!(CalendarSidebar);

#[allow(dead_code)]
impl CalendarSidebar {
    #[track_caller]
    pub fn new(
        events: Vec<CalendarEvent>,
        shown_month: CalendarDate,
        calendars: &'static [EventColorOption],
        hidden_colors: Vec<EventColor>,
    ) -> Self {
        Self {
            key: Key::here(),
            events,
            date: 0,
            shown_month,
            on_shown_month_change: Callback::new(|_| {}),
            on_pick_day: Callback::new(|_| {}),
            calendars,
            hidden_colors,
            on_toggle_calendar: Callback::new(|_| {}),
            on_show_all_calendars: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
        }
    }

    pub fn date(mut self, date: Moment) -> Self {
        self.date = date;
        self
    }

    pub fn on_shown_month_change(
        mut self,
        on_shown_month_change: impl Fn(CalendarDate) + 'static,
    ) -> Self {
        self.on_shown_month_change = Callback::new(on_shown_month_change);
        self
    }

    pub fn on_pick_day(mut self, on_pick_day: impl Fn(Moment) + 'static) -> Self {
        self.on_pick_day = Callback::new(on_pick_day);
        self
    }

    pub fn on_toggle_calendar(mut self, on_toggle_calendar: impl Fn(EventColor) + 'static) -> Self {
        self.on_toggle_calendar = Callback::new(on_toggle_calendar);
        self
    }

    pub fn on_show_all_calendars(mut self, on_show_all_calendars: impl Fn(()) + 'static) -> Self {
        self.on_show_all_calendars = Callback::new(on_show_all_calendars);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(()) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }
}

impl RenderOnce for CalendarSidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            events,
            date,
            shown_month,
            on_shown_month_change,
            on_pick_day,
            calendars,
            hidden_colors,
            on_toggle_calendar,
            on_show_all_calendars,
            on_create,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_5())
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .size(ButtonSize::Lg)
                    .on_click(move |_| on_create.call(()))
                    .child(PlusIcon::new())
                    .child("New event"),
            )
            .child(
                MiniMonth::new(events)
                    .look(Look::new().mx_auto())
                    .selected(date)
                    .on_select(move |event| on_pick_day.call(event))
                    .month(shown_month)
                    .on_month_change(move |event| on_shown_month_change.call(event)),
            )
            .child(
                CalendarList::new(calendars, hidden_colors)
                    .on_toggle(move |event| on_toggle_calendar.call(event))
                    .on_show_all(move |event| on_show_all_calendars.call(event)),
            )
    }
}
