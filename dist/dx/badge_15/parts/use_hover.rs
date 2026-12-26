use dioxus::prelude::*;

const TOUCH: &str = "touch";

#[derive(Clone, Copy, PartialEq)]
pub struct Hover {
    is_hovered: Signal<bool>,
}

impl Hover {
    pub fn is_hovered(&self) -> bool {
        let is_hovered = self.is_hovered;
        is_hovered()
    }

    pub fn starts(&self, event: PointerEvent) {
        let is_touch = event.pointer_type() == TOUCH;
        if !is_touch {
            let mut is_hovered = self.is_hovered;
            is_hovered.set(true);
        }
    }

    pub fn ends(&self) {
        let mut is_hovered = self.is_hovered;
        is_hovered.set(false);
    }
}

pub fn use_hover() -> Hover {
    let is_hovered = use_signal(|| false);
    Hover { is_hovered }
}
