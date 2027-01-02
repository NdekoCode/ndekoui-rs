use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

fn read_caret_script() -> Script {
    Script::run(|item| async move {
        let Ok(selector) = item.recv::<String>().await else {
            return;
        };
        page::with_selection_on(&selector, move |_, end| {
            let _ = item.send(Some(end));
        });
    })
}

fn place_caret_script(selector: &str, caret: usize) {
    page::select_range_on(selector, caret, caret);
}
