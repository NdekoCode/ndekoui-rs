use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

pub(super) fn is_apple_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(cfg!(target_os = "macos"));
    })
}

pub(super) fn focus_field_script(title_id: &str) {
    page::select_on(&format!("{title_id}-field"));
}

pub(super) fn reveal_active_match_script(_: &str, _: &str) {
    page::reveal_on("[data-active-match]");
}
