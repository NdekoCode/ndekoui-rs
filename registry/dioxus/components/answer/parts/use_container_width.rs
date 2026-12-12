//! The width of an element as it resizes. A piece in a narrow column of a
//! wide window switches layout by the room it has, which the viewport
//! cannot tell.

use ndekoui_dioxus::motion::MeasuredSize;

/// The measured width of an element, or `fallback` until it is measured,
/// as on the server.
pub fn container_width_of(size: Option<MeasuredSize>, fallback: f64) -> f64 {
    let Some(size) = size else {
        return fallback;
    };
    size.width
}
