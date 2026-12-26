#![allow(dead_code, reason = "a project uses only some of the helpers")]

use dioxus::prelude::*;
use ndekoui_dioxus::demonstration::PRESS_MS;

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::demonstration::{
    PRESS_LEAD_MS, PRESSED_QUIET, PRESSED_SOLID, hidden_if, hold, key_delay_of, prefixes_of,
    pressed_quiet_of, pressed_solid_of, spoken_unless,
};

use crate::components::hooks::use_timeouts::use_timeouts;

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

fn let_go_of<Key: PartialEq>(current: &mut Option<Key>, key: &Key) {
    let is_held = current.as_ref() == Some(key);
    if is_held {
        *current = None;
    }
}
