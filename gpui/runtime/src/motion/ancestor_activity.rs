use gpui::{App, Bounds, Hitbox, MouseMoveEvent, Pixels, Point, Window};

use super::carry::Mover;
use crate::state::{Signal, use_hook};

/// Whether the pointer is over an element, or the keyboard is on it.
///
/// An element cannot find the control around it here: the control itself takes
/// `.carried(activity)` and writes `is_focused` from its own focus.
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
            let is_over = hitbox.is_hovered(window);
            let is_same = *is_hovered.peek() == is_over;
            if !is_same {
                is_hovered.set(is_over);
            }
        });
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
    AncestorActivity {
        is_hovered,
        is_focused,
        is_listening,
    }
}
