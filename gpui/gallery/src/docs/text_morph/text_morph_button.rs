use ndekoui_gpui::prelude::*;

use crate::components::core::text_morph::TextMorph;
use crate::components::ui::button::{Button, ButtonSize};

fn next_label_of(label: &str) -> &'static str {
    if label == "Continue" {
        return "Confirm";
    }
    "Continue"
}

pub struct TextMorphButton {
    key: Key,
}

component!(TextMorphButton);
ndekoui_gpui::default_new!(TextMorphButton);

#[allow(dead_code)]
impl TextMorphButton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextMorphButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || "Continue");

        Button::new()
            .look(Look::new().w(px(120.0)))
            .size(ButtonSize::Lg)
            .on_click(move |_| text.set(next_label_of(text())))
            .child(TextMorph::new().text(text()))
    }
}
