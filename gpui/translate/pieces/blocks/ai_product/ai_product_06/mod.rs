use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::Frames;

fn read_focus_left_script() -> Script {
    Script::run(|item| async move {
        Frames::start().next().await;
        let is_inside = page::has_focus_inside("[data-app-tile]");
        let has_focus = page::has_focus();
        let _ = item.send(!is_inside && has_focus);
    })
}
