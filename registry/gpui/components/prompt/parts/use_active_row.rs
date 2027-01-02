use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::use_reactive_effect;

#[track_caller]
pub fn use_active_row_in_view(
    window: &mut Window,
    cx: &mut App,
    _list_id: &str,
    row_id: Option<String>,
) {
    use_reactive_effect(window, cx, row_id, |row_id| {
        if let Some(row_id) = row_id {
            page::reveal_id(&row_id);
        }
    });
}
