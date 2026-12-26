use leptos::ev::{FocusEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

const TOUCH: &str = "touch";

const FOCUS_VISIBLE: &str = ":focus-visible";

#[derive(Clone, Copy)]
pub struct Hover {
    is_hovered: RwSignal<bool>,
}

impl Hover {
    pub fn is_hovered(&self) -> bool {
        self.is_hovered.get()
    }

    pub fn starts(&self, event: &PointerEvent) {
        let is_touch = event.pointer_type() == TOUCH;
        if !is_touch {
            self.is_hovered.set(true);
        }
    }

    pub fn ends(&self) {
        self.is_hovered.set(false);
    }
}

pub fn use_hover() -> Hover {
    let is_hovered = RwSignal::new(false);
    Hover { is_hovered }
}

#[derive(Clone, Copy)]
pub struct Peek {
    pub hover: Hover,
    is_focused: RwSignal<bool>,
}

impl Peek {
    pub fn is_peeking(&self) -> bool {
        let is_hovered = self.hover.is_hovered();
        let is_focused = self.is_focused.get();
        is_hovered || is_focused
    }

    pub fn focus_enters(&self, event: &FocusEvent) {
        let is_keyboard_focus = is_focus_visible(event);
        self.is_focused.set(is_keyboard_focus);
    }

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

pub fn use_peek() -> Peek {
    let hover = use_hover();
    let is_focused = RwSignal::new(false);
    Peek { hover, is_focused }
}
