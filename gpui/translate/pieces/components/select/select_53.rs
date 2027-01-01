use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

const WINDOW_MARGIN_PX: f64 = 12.0;

/// How far the popup moves left to stay in the window.
fn popup_shift_script(list_id: &str, shift: &str) -> Script {
    let popup = page::place_of(list_id);
    let shift = shift.parse::<f64>().unwrap_or_default();
    Script::run(move |item| async move {
        let limit = page::window_width() - WINDOW_MARGIN_PX;
        let right = popup.map_or(0.0, |place| f64::from(place.right()));
        let overflow = right - shift - limit;
        let moved = -overflow.max(0.0);
        let _ = item.send(moved);
    })
}
