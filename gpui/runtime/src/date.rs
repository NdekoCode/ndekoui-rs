use gpui::{App, Window};
use jiff::ZonedDateTime;
pub use ndekoui_core::date::CalendarDate;

use crate::state::{Signal, use_signal};

/// The day it is on this machine.
#[track_caller]
pub fn use_today(window: &mut Window, cx: &mut App) -> Signal<Option<CalendarDate>> {
    use_signal(window, cx, local_today)
}

fn local_today() -> Option<CalendarDate> {
    let now = ZonedDateTime::now();
    let year = i32::from(now.year());
    let month = u32::from(now.month().unsigned_abs());
    let day = u32::from(now.day().unsigned_abs());
    CalendarDate::new(year, month, day)
}
