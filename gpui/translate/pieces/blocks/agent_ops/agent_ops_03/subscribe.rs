use ndekoui_gpui::page;

pub(super) fn nudge_script(field_id: &str) {
    page::shake(&format!("{field_id}-box"));
}
