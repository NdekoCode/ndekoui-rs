use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Ticker;

use super::calendar_time::{MINUTE_MS, Moment, add_days, hours_of, is_same_day, minutes_of, now};
use super::constants::{END_HOUR, START_HOUR};
use super::navigation::week_days_of;
use super::types::CalendarView;

fn current_minute() -> Moment {
    let now = now();
    now / MINUTE_MS * MINUTE_MS
}

#[track_caller]
pub fn use_current_minute(window: &mut Window, cx: &mut App) -> Signal<Option<Moment>> {
    let minute = use_signal(window, cx, || None);
    use_effect(window, cx, {
        let minute = minute.clone();
        move || {
            minute.set(Some(current_minute()));
            spawn({
                let minute = minute.clone();
                async move {
                    let mut ticker = Ticker::every_ms(MINUTE_MS as u64);
                    while ticker.next().await {
                        minute.set(Some(current_minute()));
                    }
                }
            });
        }
    });
    minute
}

pub fn current_time_position_of(now: Moment) -> f64 {
    let minutes_since_start = (hours_of(now) - START_HOUR) * 60 + minutes_of(now);
    let minutes_in_view = (END_HOUR - START_HOUR) * 60;
    minutes_since_start as f64 / minutes_in_view as f64 * 100.0
}

pub fn is_now_in_view(now: Moment, current_date: Moment, view: CalendarView) -> bool {
    if view == CalendarView::Day {
        return is_same_day(now, current_date);
    }
    let week_days = week_days_of(current_date);
    let week_start = week_days[0];
    let week_end = add_days(week_days[week_days.len() - 1], 1);
    let is_after_start = now >= week_start;
    let is_before_end = now < week_end;
    is_after_start && is_before_end
}
