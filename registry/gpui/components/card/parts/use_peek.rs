use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

const TOUCH: &str = "touch";

pub async fn focus_is_visible() -> bool {
    let asking = focus_is_visible_script();
    let answer = asking.join::<bool>().await;
    answer.unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq)]
pub struct Hover {
    is_hovered: Signal<bool>,
}

impl Hover {
    pub fn is_hovered(&self) -> bool {
        let is_hovered = self.is_hovered;
        is_hovered()
    }

    pub fn starts(&self, event: &PointerEvent) {
        let pointer_type = event.pointer_type();
        let is_touch = pointer_type == TOUCH;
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

#[derive(Clone, Copy, PartialEq)]
pub struct Peek {
    pub hover: Hover,
    is_focused: Signal<bool>,
}

impl Peek {
    pub fn is_peeking(&self) -> bool {
        let is_hovered = self.hover.is_hovered();
        let is_focused = self.is_focused;
        let has_focus = is_focused();
        is_hovered || has_focus
    }

    pub fn focus_enters(&self) {
        let is_focused = self.is_focused;
        spawn(async move {
            let is_keyboard_focus = focus_is_visible().await;
            is_focused.set(is_keyboard_focus);
        });
    }

    pub fn focus_leaves(&self) {
        let is_focused = self.is_focused;
        is_focused.set(false);
    }
}

#[track_caller]
pub fn use_peek(window: &mut Window, cx: &mut App) -> Peek {
    let hover = use_hover(window, cx);
    let is_focused = use_signal(window, cx, || false);
    Peek { hover, is_focused }
}

fn focus_is_visible_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(page::is_focus_visible());
    })
}
