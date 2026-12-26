#![allow(dead_code, reason = "a project uses only some of the helpers")]

use leptos::prelude::*;
use ndekoui_leptos::demonstration::PRESS_MS;

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_leptos::demonstration::{
    PRESS_LEAD_MS, PRESSED_QUIET, PRESSED_SOLID, hidden_if, hold, key_delay_of, prefixes_of,
    pressed_quiet_of, pressed_solid_of, spoken_unless,
};

use crate::components::hooks::use_timeouts::use_timeouts;

pub fn use_press<Key>() -> (Signal<Option<Key>>, Callback<Key>)
where
    Key: Clone + PartialEq + Send + Sync + 'static,
{
    let pressed = RwSignal::new(None::<Key>);
    let timeouts = use_timeouts();
    let press = Callback::new(move |key: Key| {
        let held = key.clone();
        pressed.set(Some(key));
        let release = move || {
            pressed.update(|current| let_go_of(current, &held));
        };
        timeouts.schedule(release, PRESS_MS);
    });
    (pressed.into(), press)
}

fn let_go_of<Key: PartialEq>(current: &mut Option<Key>, key: &Key) {
    let is_held = current.as_ref() == Some(key);
    if is_held {
        *current = None;
    }
}
