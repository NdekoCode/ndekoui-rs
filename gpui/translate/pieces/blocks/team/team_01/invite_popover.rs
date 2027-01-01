use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn take_pastes_script() -> Script {
    Script::run(|item| async move {
        let Ok(field_id) = item.recv::<String>().await else {
            return;
        };
        let _pastes = page::pastes_in(&field_id, move |pasted| {
            let _ = item.send(pasted);
        });
        let _ = item.recv::<()>().await;
    })
}
