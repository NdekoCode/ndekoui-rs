#![allow(dead_code, reason = "a project uses only some of the helpers")]

use ndekoui_gpui::demonstration::PRESS_MS;
use ndekoui_gpui::prelude::*;

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_gpui::demonstration::{
    PRESS_LEAD_MS, hidden_if, hold, key_delay_of, prefixes_of, spoken_unless,
};

use crate::components::hooks::use_timeouts::use_timeouts;

const PRESSED_SCALE: f32 = 0.94;

pub fn pressed_solid() -> Look {
    let fill = theme().primary.opacity(0.85);
    Look::new().scale(PRESSED_SCALE).bg(fill)
}

pub fn pressed_quiet() -> Look {
    let foreground = theme().foreground;
    Look::new()
        .scale(PRESSED_SCALE)
        .bg(foreground.opacity(0.07))
        .text_color(foreground)
        .dark(move |look| look.bg(foreground.opacity(0.1)))
}

pub fn pressed_solid_of(is_pressed: bool) -> Look {
    if is_pressed {
        return pressed_solid();
    }
    Look::new()
}

pub fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return pressed_quiet();
    }
    Look::new()
}

#[track_caller]
pub fn use_press<Key>(window: &mut Window, cx: &mut App) -> (Signal<Option<Key>>, Callback<Key>)
where
    Key: Clone + PartialEq + 'static,
{
    let pressed = use_signal(window, cx, || None::<Key>);
    let timeouts = use_timeouts(window, cx);
    let press = Callback::new(move |key: Key| {
        let held = key.clone();
        pressed.set(Some(key));
        let release = move || {
            pressed.with_mut(|current| let_go_of(current, &held));
        };
        timeouts.schedule(release, PRESS_MS);
    });
    (pressed, press)
}

fn let_go_of<Key: PartialEq>(current: &mut Option<Key>, key: &Key) {
    let is_held = current.as_ref() == Some(key);
    if is_held {
        *current = None;
    }
}
