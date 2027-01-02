use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn follow_outside_press_script() -> Script {
    Script::run(|item| async move {
        let Ok(field_id) = item.recv::<String>().await else {
            return;
        };
        let name = format!("{field_id}-box");
        let _presses = page::presses_outside(&name, move || {
            let _ = item.send(true);
        });
        let _ = item.recv::<bool>().await;
    })
}
