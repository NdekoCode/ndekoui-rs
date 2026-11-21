//! Today's date, as the page's clock and time zone give it: what
//! `new Date()` reads for react-day-picker, and `today(getLocalTimeZone())`
//! for React Aria. The page answers through `document::eval`, so the date
//! is the same on the web, on the desktop and on mobile.
//!
//! ```ignore
//! use ndekoui_dioxus::date::use_today;
//!
//! let today = use_today();
//! rsx! { p { {today().map(|day| day.iso_string())} } }
//! ```

use dioxus::prelude::*;
pub use ndekoui_core::date::CalendarDate;

/// Sends today's year, month from 1 and day in the page's time zone.
const READ_TODAY: &str = r#"
const now = new Date();
dioxus.send([now.getFullYear(), now.getMonth() + 1, now.getDate()]);
"#;

/// Today in the page's time zone, as `new Date()` reads it.
async fn page_today() -> Option<CalendarDate> {
    let mut script = document::eval(READ_TODAY);
    let received = script.recv::<(i32, u32, u32)>().await;
    let (year, month, day) = received.ok()?;
    CalendarDate::new(year, month, day)
}

/// Today in the page's time zone. It is none in the server render and the
/// hydration, so both agree, and the page's date once it answers, asked in
/// an effect, which runs after mount and never on the server.
pub fn use_today() -> Signal<Option<CalendarDate>> {
    let mut today = use_signal(|| None);
    use_effect(move || {
        spawn(async move {
            let read = page_today().await;
            today.set(read);
        });
    });
    today
}
