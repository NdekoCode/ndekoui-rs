use ndekoui_gpui::page;
use ndekoui_gpui::state::{Callback, CopyValue, Signal, spawn, use_hook};

pub fn hold_focus_outside_cards(selector: &str) {
    let has_focus = page::has_focus_inside(selector);
    if has_focus {
        page::focus_on(selector);
    }
}

#[track_caller]
pub fn use_keyboard_arrival(
    window: &mut Window,
    cx: &mut App,
    selector: String,
    on_arrival: Callback<()>,
) {
    let was_inside = use_hook(window, cx, || CopyValue::new(false));
    let is_inside = page::holds_focus(&selector, window, cx);
    let has_come = is_inside && !was_inside.get();
    was_inside.set(is_inside);
    let is_by_keyboard = window.last_input_was_keyboard();
    if has_come && is_by_keyboard {
        spawn(async move { on_arrival.call(()) });
    }
}

#[track_caller]
pub fn use_in_view(
    window: &mut Window,
    cx: &mut App,
    selector: String,
    amount: f64,
) -> Signal<bool> {
    page::use_seen(window, cx, &selector, amount)
}
