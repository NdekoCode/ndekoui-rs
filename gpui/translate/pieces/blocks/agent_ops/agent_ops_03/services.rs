use ndekoui_gpui::script::Script;

pub(super) fn first_day_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(0.0);
    })
}
