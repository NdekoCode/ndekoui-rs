use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

pub fn side_step_of(key: &WebKey) -> i32 {
    match key {
        WebKey::ArrowLeft => -1,
        WebKey::ArrowRight => 1,
        _ => 0,
    }
}

/// The card in focus is about to leave: the focus goes to the group around the cards.
pub fn hold_focus_outside_cards(cards_id: &str, group_id: &str) {
    let has_focus = page::has_focus_inside(cards_id);
    if has_focus {
        page::focus_id(group_id);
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
