//! Whether a pointer rests on an element, and whether a person looks
//! closer at it.

use dioxus::prelude::*;

const TOUCH: &str = "touch";

/// Whether the element that holds the focus shows it as the keyboard does.
const FOCUS_IS_VISIBLE: &str = r#"
const focused = document.activeElement;
if (!focused) {
  return false;
}
return focused.matches(":focus-visible");
"#;

/// Whether the keyboard brought the focus the page holds now: the
/// element that holds it shows it as the keyboard does.
pub async fn focus_is_visible() -> bool {
    let asking = document::eval(FOCUS_IS_VISIBLE);
    let answer = asking.join::<bool>().await;
    answer.unwrap_or(false)
}

/// Whether a pointer rests on an element. A finger does not hover, so
/// touch is left to the press of the piece. Hand `starts` to the
/// element's `onpointerenter` and `ends` to its `onpointerleave`.
#[derive(Clone, Copy, PartialEq)]
pub struct Hover {
    is_hovered: Signal<bool>,
}

impl Hover {
    /// Whether a pointer rests on the element.
    pub fn is_hovered(&self) -> bool {
        let is_hovered = self.is_hovered;
        is_hovered()
    }

    /// The pointer came onto the element.
    pub fn starts(&self, event: &PointerEvent) {
        let pointer_type = event.data().pointer_type();
        let is_touch = pointer_type == TOUCH;
        if !is_touch {
            let mut is_hovered = self.is_hovered;
            is_hovered.set(true);
        }
    }

    /// The pointer left the element.
    pub fn ends(&self) {
        let mut is_hovered = self.is_hovered;
        is_hovered.set(false);
    }
}

/// Whether a pointer rests on an element.
pub fn use_hover() -> Hover {
    let is_hovered = use_signal(|| false);
    Hover { is_hovered }
}

/// Whether a person looks closer at an element: the pointer rests on it,
/// or the keyboard brought focus to it. A press with a mouse also focuses
/// a button, and that is not a closer look. Hand the hover's handlers to
/// `onpointerenter` and `onpointerleave`, `focus_enters` to `onfocus` and
/// `focus_leaves` to `onblur`.
#[derive(Clone, Copy, PartialEq)]
pub struct Peek {
    pub hover: Hover,
    is_focused: Signal<bool>,
}

impl Peek {
    /// Whether the person looks closer.
    pub fn is_peeking(&self) -> bool {
        let is_hovered = self.hover.is_hovered();
        let is_focused = self.is_focused;
        let has_focus = is_focused();
        is_hovered || has_focus
    }

    /// Focus came onto the element: the page says whether the keyboard
    /// brought it.
    pub fn focus_enters(&self) {
        let mut is_focused = self.is_focused;
        spawn(async move {
            let is_keyboard_focus = focus_is_visible().await;
            is_focused.set(is_keyboard_focus);
        });
    }

    /// Focus left the element.
    pub fn focus_leaves(&self) {
        let mut is_focused = self.is_focused;
        is_focused.set(false);
    }
}

/// Whether a person looks closer at an element.
pub fn use_peek() -> Peek {
    let hover = use_hover();
    let is_focused = use_signal(|| false);
    Peek { hover, is_focused }
}
