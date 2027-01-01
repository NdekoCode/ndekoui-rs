use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::Frames;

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

pub(super) fn focus_stays_inside_script() -> Script {
    Script::run(|item| async move {
        let Ok(field_id) = item.recv::<String>().await else {
            return;
        };
        Frames::start().next().await;
        let stays_inside = page::has_focus_inside(&format!("{field_id}-box"));
        let _ = item.send(stays_inside);
    })
}
