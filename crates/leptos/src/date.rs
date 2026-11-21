//! Today's date, as the page's clock and time zone give it: what
//! `new Date()` reads for react-day-picker, and `today(getLocalTimeZone())`
//! for React Aria.
//!
//! ```ignore
//! use ndekoui_leptos::date::use_today;
//!
//! let today = use_today();
//! view! { <p>{move || today.get().map(|day| day.iso_string())}</p> }
//! ```

use leptos::prelude::*;
pub use ndekoui_core::date::CalendarDate;

/// Today in the page's time zone, as `new Date()` reads it.
fn page_today() -> Option<CalendarDate> {
    let now = js_sys::Date::new_0();
    let year = now.get_full_year() as i32;
    let month_index = now.get_month();
    let month = month_index + 1;
    let day = now.get_date();
    CalendarDate::new(year, month, day)
}

/// Today in the page's time zone. It is none in the server render and the
/// hydration, so both agree, and the page's date once mounted, read in an
/// effect, which runs in the browser only.
pub fn use_today() -> Signal<Option<CalendarDate>> {
    let today = RwSignal::new(None);
    Effect::new(move |_| {
        let read = page_today();
        today.set(read);
    });
    today.into()
}
