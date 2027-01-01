use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

fn measure_script(_: &str) -> Script {
    Script::run(|item| async move {
        if let Some(reading) = page::reading_of("[data-section]") {
            let _ = item.send(reading);
        }
    })
}
