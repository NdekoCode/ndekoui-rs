use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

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
            let is_hovered = self.is_hovered;
            is_hovered.set(true);
        }
    }

    pub fn ends(&self) {
        let is_hovered = self.is_hovered;
        is_hovered.set(false);
    }
}

#[track_caller]
pub fn use_hover(window: &mut Window, cx: &mut App) -> Hover {
    let is_hovered = use_signal(window, cx, || false);
    Hover { is_hovered }
}
