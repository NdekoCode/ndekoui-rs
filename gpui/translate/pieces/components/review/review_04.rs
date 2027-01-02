use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;

fn read_focus_inside_script() -> Script {
    Script::run(|item| async move {
        wait_ms(1).await;
        let _ = item.send(page::has_focus());
    })
}
