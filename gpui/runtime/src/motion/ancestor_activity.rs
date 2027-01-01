use gpui::{App, Bounds, Hitbox, MouseMoveEvent, Pixels, Point, Window};

use super::carry::Mover;
use crate::look::env::button_activity;
use crate::state::{Signal, use_hook};

/// Whether the pointer is over an element, or the keyboard is on it.
///
/// Inside a button it is the whole button that is looked at. Any other control takes
/// `.carried(activity)` itself and writes `is_focused` from its own focus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AncestorActivity {
    pub is_hovered: Signal<bool>,
    pub is_focused: Signal<bool>,
    is_listening: bool,
}

impl Mover for AncestorActivity {
    fn placed(&self, _: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        Point::default()
    }

    fn listens(&self) -> bool {
        self.is_listening
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window, _: &mut App) {
        let is_hovered = self.is_hovered;
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
            if !phase.bubble() {
                return;
            }
            follow(is_hovered, hitbox.is_hovered(window));
        });
    }
}

fn follow(signal: Signal<bool>, now: bool) {
    let is_same = *signal.peek() == now;
    if !is_same {
        signal.set(now);
    }
}

#[track_caller]
pub fn use_ancestor_activity(
    window: &mut Window,
    cx: &mut App,
    is_listening: bool,
) -> AncestorActivity {
    let (is_hovered, is_focused) =
        use_hook(window, cx, || (Signal::new(false), Signal::new(false)));
    let button = button_activity().filter(|_| is_listening);
    if let Some((is_over, has_focus)) = button {
        follow(is_hovered, is_over);
        follow(is_focused, has_focus);
    }
    AncestorActivity {
        is_hovered,
        is_focused,
        is_listening: is_listening && button.is_none(),
    }
}
