use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button06 {
    key: Key,
}

component!(Button06);
ndekoui_gpui::default_new!(Button06);

#[allow(dead_code)]
impl Button06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Secondary)
            .child(XIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
            .child("Dismiss")
    }
}
