use ndekoui_gpui::page;

pub(super) fn nudge_script(mark: &str) {
    page::shake(&format!("ndekoui-nudge={mark}"));
}
