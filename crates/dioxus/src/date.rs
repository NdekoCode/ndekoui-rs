use dioxus::prelude::*;
pub use ndekoui_core::date::CalendarDate;

const READ_TODAY: &str = r#"
const now = new Date();
dioxus.send([now.getFullYear(), now.getMonth() + 1, now.getDate()]);
"#;

async fn page_today() -> Option<CalendarDate> {
    let mut script = document::eval(READ_TODAY);
    let received = script.recv::<(i32, u32, u32)>().await;
    let (year, month, day) = received.ok()?;
    CalendarDate::new(year, month, day)
}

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
