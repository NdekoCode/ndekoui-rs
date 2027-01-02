use ndekoui_gpui::page;
use ndekoui_gpui::state::Signal;

#[track_caller]
pub fn use_in_view(
    window: &mut Window,
    cx: &mut App,
    selector: String,
    amount: f64,
) -> Signal<bool> {
    page::use_seen(window, cx, &selector, amount)
}
