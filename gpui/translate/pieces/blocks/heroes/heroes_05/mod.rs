use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

const FULL_AFTER_PX: f64 = 240.0;

fn follow_scroll_script(mark: &str) -> Script {
    let name = format!("ndekoui-scroll={mark}");
    Script::run(|item| async move {
        let _following = page::follow_place(&name, move |place| {
            let scrolled = -f64::from(place.top()) / FULL_AFTER_PX;
            let _ = item.send(scrolled.clamp(0.0, 1.0));
        });
        let _ = item.recv::<String>().await;
    })
}
