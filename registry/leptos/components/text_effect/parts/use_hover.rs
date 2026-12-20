use leptos::prelude::*;
use leptos::web_sys::PointerEvent;

const TOUCH: &str = "touch";

/// Whether a mouse or a pen rests on an element. A finger does not hover,
/// so a touch never counts. Hand `starts` to the element's
/// `on:pointerenter` and `ends` to its `on:pointerleave`.
#[derive(Clone, Copy)]
pub struct Hover {
    is_hovered: RwSignal<bool>,
}

impl Hover {
    pub fn is_hovered(&self) -> Signal<bool> {
        self.is_hovered.into()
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

/// `useHover`: nothing rests on the element at first.
pub fn use_hover() -> Hover {
    let is_hovered = RwSignal::new(false);
    Hover { is_hovered }
}
