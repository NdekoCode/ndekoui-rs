use dioxus::prelude::*;

const TOUCH: &str = "touch";

const FOCUS_IS_VISIBLE: &str = r#"
const focused = document.activeElement;
if (!focused) {
  return false;
}
return focused.matches(":focus-visible");
"#;

pub async fn focus_is_visible() -> bool {
    let asking = document::eval(FOCUS_IS_VISIBLE);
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
        let pointer_type = event.data().pointer_type();
        let is_touch = pointer_type == TOUCH;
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
        let mut is_focused = self.is_focused;
        spawn(async move {
            let is_keyboard_focus = focus_is_visible().await;
            is_focused.set(is_keyboard_focus);
        });
    }

    pub fn focus_leaves(&self) {
        let mut is_focused = self.is_focused;
        is_focused.set(false);
    }
}

pub fn use_peek() -> Peek {
    let hover = use_hover();
    let is_focused = use_signal(|| false);
    Peek { hover, is_focused }
}
