use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;

const MONTH_LINE_PX: f64 = 96.0;

fn follow_months_script() -> Script {
    Script::run(|item| async move {
        let mut last = None;
        while !item.has_heard() {
            let index = page::read_index("[data-month]", MONTH_LINE_PX);
            let months = page::places_of("[data-month]");
            if let Some(month) = months.get(index)
                && last.as_ref() != Some(&month.value)
            {
                last = Some(month.value.clone());
                let _ = item.send(month.value.clone());
            }
            wait_ms(100).await;
        }
    })
}

#[track_caller]
pub fn use_month_spy(window: &mut Window, cx: &mut App, months_key: String) -> Option<String> {
    let active_id = use_signal(window, cx, || None::<String>);
    let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
    use_reactive_effect(window, cx, months_key, move |_| {
        stop_following(script);
        let running = follow_months(active_id);
        script.set(Some(running));
    });
    use_drop(window, cx, move || stop_following(script));
    active_id()
}
