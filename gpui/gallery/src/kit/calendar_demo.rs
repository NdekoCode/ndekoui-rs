use ndekoui_gpui::date::{CalendarDate, use_today};
use ndekoui_gpui::day_picker::{DateRange, DayPickerMode, DaySelection};
use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar::Calendar;

const RANGE_LENGTH_DAYS: i64 = 4;

struct DayPickerPair {
    key: Key,
    today: CalendarDate,
}

component!(DayPickerPair);

impl DayPickerPair {
    #[track_caller]
    pub fn new(today: CalendarDate) -> Self {
        Self {
            key: Key::here(),
            today,
        }
    }
}

impl RenderOnce for DayPickerPair {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { today, .. } = self;

        let day = use_signal(window, cx, || DaySelection::Single(Some(today)));
        let range = use_signal(window, cx, || {
            let range_end = today.add_days(RANGE_LENGTH_DAYS);
            let upcoming = DateRange::new(today, range_end);
            DaySelection::Range(Some(upcoming))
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
                    .mode(DayPickerMode::Single)
                    .today(today)
                    .selected(day())
                    .on_select(move |next| day.set(next)),
            )
            .child(
                Calendar::new()
                    .mode(DayPickerMode::Range)
                    .today(today)
                    .selected(range())
                    .on_select(move |next| range.set(next)),
            )
    }
}

pub struct CalendarDemo {
    key: Key,
}

component!(CalendarDemo);
ndekoui_gpui::default_new!(CalendarDemo);

#[allow(dead_code)]
impl CalendarDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_today(window, cx);
        let Some(today) = today() else {
            return div().look(Look::new().h_80().w_full()).into_any_element();
        };
        DayPickerPair::new(today).into_any_element()
    }
}
