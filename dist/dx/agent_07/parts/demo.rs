#![allow(
    dead_code,
    reason = "each item uses only some of the demonstration pieces"
)]

/// A control that waits on a person is pressed by the demonstration after
/// this long.
pub const DECIDE_AFTER_MS: f64 = 2500.0;

/// The row a demonstration presses, when the control it holds down is the
/// one named by `key`.
pub fn pressed_id_of(pressed: Option<&str>, key: &str, id: &str) -> Option<String> {
    if pressed == Some(key) {
        return Some(id.to_string());
    }
    None
}
