use leptos::prelude::*;
pub use ndekoui_core::date::CalendarDate;

fn page_today() -> Option<CalendarDate> {
    let now = js_sys::Date::new_0();
    let year = now.get_full_year() as i32;
    let month_index = now.get_month();
    let month = month_index + 1;
    let day = now.get_date();
    CalendarDate::new(year, month, day)
}

pub fn use_today() -> Signal<Option<CalendarDate>> {
    let today = RwSignal::new(None);
    Effect::new(move |_| {
        let read = page_today();
        today.set(read);
    });
    today.into()
}
