use ndekoui_gpui::aria_calendar::CalendarDate;
use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar_rac::RangeCalendar;

use super::parts::clock::clock_today;
use super::parts::settling_days::settling_days_look;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const BOOKED_DAY_OFFSETS: [i64; 3] = [0, 14, 23];

const SUNDAY: u32 = 0;

const SATURDAY: u32 = 6;

fn is_weekend(date: CalendarDate) -> bool {
    let weekday = date.weekday();
    let is_sunday = weekday == SUNDAY;
    let is_saturday = weekday == SATURDAY;
    is_sunday || is_saturday
}

fn is_booked(date: CalendarDate, today: CalendarDate) -> bool {
    let offset = date.days_since(today);
    BOOKED_DAY_OFFSETS.contains(&offset)
}

pub struct CalendarDatePicker03 {
    key: Key,
}

component!(CalendarDatePicker03);
ndekoui_gpui::default_new!(CalendarDatePicker03);

#[allow(dead_code)]
impl CalendarDatePicker03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let look = cn([card_look(), settling_days_look()]);
        let is_date_unavailable = use_callback(window, cx, {
            let today = today.clone();
            move |date: CalendarDate| {
                let is_on_weekend = is_weekend(date);
                let is_taken = is_booked(date, today);
                is_on_weekend || is_taken
            }
        });

        RangeCalendar::new()
            .look(look)
            .is_date_unavailable(move |event| is_date_unavailable.call(event))
            .min_value(today)
            .today(today)
    }
}
