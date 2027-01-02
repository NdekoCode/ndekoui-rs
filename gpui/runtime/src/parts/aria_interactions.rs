//! Whether an element that has the focus shows it.

pub use ndekoui_core::aria_interactions::*;

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct FocusRing {
    is_focused: Signal<bool>,
    is_keyboard: CopyValue<bool>,
}

impl FocusRing {
    pub fn is_focused(&self) -> bool {
        self.is_focused.get()
    }

    pub fn is_focus_visible(&self) -> bool {
        let is_focused = self.is_focused.get();
        let is_keyboard = self.is_keyboard.get();
        is_focused && is_keyboard
    }

    pub fn focus(&self) {
        self.is_focused.set(true);
    }

    pub fn blur(&self) {
        self.is_focused.set(false);
    }
}

/// The window draws again when the focus moves, and when the person goes from the pointer to the
/// keys: what this draw reads is still right when the focus events come.
#[track_caller]
pub fn use_focus_ring(window: &mut Window, cx: &mut App) -> FocusRing {
    let is_focused = use_signal(window, cx, || false);
    let is_keyboard = use_hook(window, cx, || CopyValue::new(false));
    is_keyboard.set(window.last_input_was_keyboard());
    FocusRing {
        is_focused,
        is_keyboard,
    }
}
