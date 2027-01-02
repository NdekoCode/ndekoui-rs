use ndekoui_gpui::motion::{MeasuredElement, use_measured_size};
use ndekoui_gpui::prelude::*;

const PHONE_BELOW: f64 = 640.0;

#[track_caller]
pub fn use_is_phone(window: &mut Window, cx: &mut App) -> (MeasuredElement, Memo<Option<bool>>) {
    let cell = use_measured_size(window, cx);
    let is_phone = use_memo(window, cx, {
        let cell = cell.clone();
        move || {
            let size = cell.size()?;
            let is_narrow = size.width < PHONE_BELOW;
            Some(is_narrow)
        }
    });
    (cell, is_phone)
}
