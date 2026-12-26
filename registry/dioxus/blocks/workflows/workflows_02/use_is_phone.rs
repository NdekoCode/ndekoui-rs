use dioxus::prelude::*;
use ndekoui_dioxus::motion::{MeasuredElement, use_measured_size};

const PHONE_BELOW: f64 = 640.0;

pub fn use_is_phone() -> (MeasuredElement, Memo<Option<bool>>) {
    let cell = use_measured_size();
    let is_phone = use_memo(move || {
        let size = cell.size()?;
        let is_narrow = size.width < PHONE_BELOW;
        Some(is_narrow)
    });
    (cell, is_phone)
}
