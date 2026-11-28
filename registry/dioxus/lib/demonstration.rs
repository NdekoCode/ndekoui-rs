//! What a piece's own demonstration shares: a press shown on one control
//! at a time, the classes of a pressed control, the text a field holds
//! after each key, and what a demonstration keeps from assistive
//! technology. The helpers ship in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::lib::demonstration::{pressed_solid_of, use_press};
//!
//! let (pressed, press) = use_press::<Control>();
//! press.call(Control::Send);
//! let is_send_pressed = pressed() == Some(Control::Send);
//! let classes = cn(&[base, pressed_solid_of(is_send_pressed)]);
//! ```

#![allow(dead_code, reason = "a project uses only some of the helpers")]

use dioxus::prelude::*;
use ndekoui_dioxus::demonstration::PRESS_MS;

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::demonstration::{
    PRESS_LEAD_MS, PRESSED_QUIET, PRESSED_SOLID, hidden_if, hold, key_delay_of, prefixes_of,
    pressed_quiet_of, pressed_solid_of, spoken_unless,
};

use crate::components::hooks::use_timeouts::use_timeouts;

/// Shows a press on one control at a time and lets go of it on its own:
/// `pressed` names the control held down, and `press` holds one down for
/// 200ms. A later press of another control takes over, and the earlier
/// release then leaves it alone.
pub fn use_press<Key>() -> (ReadSignal<Option<Key>>, Callback<Key>)
where
    Key: Clone + PartialEq + 'static,
{
    let mut pressed = use_signal(|| None::<Key>);
    let timeouts = use_timeouts();
    let press = use_callback(move |key: Key| {
        let held = key.clone();
        pressed.set(Some(key));
        let release = move || {
            pressed.with_mut(|current| let_go_of(current, &held));
        };
        timeouts.schedule(release, PRESS_MS);
    });
    let shown = use_hook(|| ReadSignal::new(pressed));
    (shown, press)
}

/// Lets go of `key` when it is still the control held down.
fn let_go_of<Key: PartialEq>(current: &mut Option<Key>, key: &Key) {
    let is_held = current.as_ref() == Some(key);
    if is_held {
        *current = None;
    }
}
