use dioxus::prelude::*;
use ndekoui_dioxus::motion::{MeasuredElement, use_measured_size};

/// A width in pixels, as React reads the element's content box: the cell has no padding nor
/// border, so its border box is the same.
const PHONE_BELOW: f64 = 640.0;

/// Whether the editor itself is as narrow as a phone, whatever the window: the pipeline then reads
/// from top to bottom. None until the element has been measured, so nothing is laid out for the
/// wrong width first. Give `measure` of the element it gives the cell's `onresize` events.
pub fn use_is_phone() -> (MeasuredElement, Memo<Option<bool>>) {
    let cell = use_measured_size();
    let is_phone = use_memo(move || {
        let size = cell.size()?;
        let is_narrow = size.width < PHONE_BELOW;
        Some(is_narrow)
    });
    (cell, is_phone)
}
