use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;

async fn name_active_month(script: Script, active_id: Signal<Option<String>>) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(month_id) = received else {
            return;
        };
        active_id.set(Some(month_id));
    }
}

fn follow_months(active_id: Signal<Option<String>>) -> Script {
    let running = follow_months_script();
    spawn(name_active_month(running, active_id));
    running
}

fn stop_following(script: CopyValue<Option<Script>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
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

const MONTH_LINE_PX: f64 = 96.0;

/// The last month is too short to reach the top: the end of the page is enough.
fn is_read_to_end() -> bool {
    let Some((_, scroll_top, longest)) = page::reading_of("[data-month]") else {
        return false;
    };
    let can_scroll = longest > 0.0;
    let is_at_end = scroll_top >= longest - 2.0;
    can_scroll && is_at_end
}

fn month_read_now() -> Option<String> {
    let mut months = page::places_of("[data-month]");
    if is_read_to_end() {
        return months.pop().map(|month| month.value);
    }
    let index = page::read_index("[data-month]", MONTH_LINE_PX);
    months.get(index).map(|month| month.value.clone())
}

fn follow_months_script() -> Script {
    Script::run(|item| async move {
        let mut last = None;
        while !item.has_heard() {
            let month = month_read_now();
            let has_changed = month != last;
            let changed_month = month.filter(|_| has_changed);
            if let Some(month) = changed_month {
                last = Some(month.clone());
                let _ = item.send(month);
            }
            wait_ms(100).await;
        }
    })
}
