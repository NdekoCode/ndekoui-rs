//! Whether a pointer rests on an element, and whether a person looks
//! closer at it.

use leptos::ev::{FocusEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

const TOUCH: &str = "touch";

const FOCUS_VISIBLE: &str = ":focus-visible";

/// Whether a pointer rests on an element. A finger does not hover, so
/// touch is left to the press of the piece. Hand `starts` to the
/// element's `pointerenter` and `ends` to its `pointerleave`.
#[derive(Clone, Copy)]
pub struct Hover {
    is_hovered: RwSignal<bool>,
}

impl Hover {
    /// Whether a pointer rests on the element.
    pub fn is_hovered(&self) -> bool {
        self.is_hovered.get()
    }

    /// The pointer came onto the element.
    pub fn starts(&self, event: &PointerEvent) {
        let is_touch = event.pointer_type() == TOUCH;
        if !is_touch {
            self.is_hovered.set(true);
        }
    }

    /// The pointer left the element.
    pub fn ends(&self) {
        self.is_hovered.set(false);
    }
}

/// Whether a pointer rests on an element.
pub fn use_hover() -> Hover {
    let is_hovered = RwSignal::new(false);
    Hover { is_hovered }
}

/// Whether a person looks closer at an element: the pointer rests on it,
/// or the keyboard brought focus to it. A press with a mouse also focuses
/// a button, and that is not a closer look. Hand the hover's handlers to
/// `pointerenter` and `pointerleave`, `focus_enters` to `focus` and
/// `focus_leaves` to `blur`.
#[derive(Clone, Copy)]
pub struct Peek {
    pub hover: Hover,
    is_focused: RwSignal<bool>,
}

impl Peek {
    /// Whether the person looks closer.
    pub fn is_peeking(&self) -> bool {
        let is_hovered = self.hover.is_hovered();
        let is_focused = self.is_focused.get();
        is_hovered || is_focused
    }

    /// Focus came onto the element.
    pub fn focus_enters(&self, event: &FocusEvent) {
        let is_keyboard_focus = is_focus_visible(event);
        self.is_focused.set(is_keyboard_focus);
    }

    /// Focus left the element.
    pub fn focus_leaves(&self) {
        self.is_focused.set(false);
    }
}

fn is_focus_visible(event: &FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Some(element) = target.dyn_ref::<Element>() else {
        return false;
    };
    let matched = element.matches(FOCUS_VISIBLE);
    matched.unwrap_or(false)
}

/// Whether a person looks closer at an element.
pub fn use_peek() -> Peek {
    let hover = use_hover();
    let is_focused = RwSignal::new(false);
    Peek { hover, is_focused }
}
