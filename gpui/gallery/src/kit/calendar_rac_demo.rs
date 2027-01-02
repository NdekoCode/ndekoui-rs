use ndekoui_gpui::aria_calendar::{CalendarDate, CalendarRange};
use ndekoui_gpui::date::use_today;
use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar_rac::{Calendar, RangeCalendar};

const RANGE_LENGTH_DAYS: i64 = 4;

struct AriaCalendarPair {
    key: Key,
    today: CalendarDate,
}

component!(AriaCalendarPair);

impl AriaCalendarPair {
    #[track_caller]
    pub fn new(today: CalendarDate) -> Self {
        Self {
            key: Key::here(),
            today,
        }
    }
}

impl RenderOnce for AriaCalendarPair {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { today, .. } = self;

        let date = use_signal(window, cx, || Some(today));
        let range = use_signal(window, cx, || {
            let range_end = today.add_days(RANGE_LENGTH_DAYS);
            let upcoming = CalendarRange::between(today, range_end);
            Some(upcoming)
        });

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .justify_center()
                    .gap_x_12()
                    .gap_y_6(),
            )
            .child(
                Calendar::new()
                    .aria_label("Due date")
                    .value(date.into())
                    .on_change(move |next| date.set(Some(next))),
            )
            .child(
                RangeCalendar::new()
                    .aria_label("Sprint dates")
                    .value(range.into())
                    .on_change(move |next| range.set(Some(next))),
            )
    }
}

pub struct CalendarRacDemo {
    key: Key,
}

component!(CalendarRacDemo);
ndekoui_gpui::default_new!(CalendarRacDemo);

#[allow(dead_code)]
impl CalendarRacDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarRacDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_today(window, cx);
        let Some(today) = today() else {
            return div().look(Look::new().h_80().w_full()).into_any_element();
        };
        AriaCalendarPair::new(today).into_any_element()
    }
}
