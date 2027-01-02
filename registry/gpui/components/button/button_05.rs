use ndekoui_gpui::icons::TrashIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button05 {
    key: Key,
}

component!(Button05);
ndekoui_gpui::default_new!(Button05);

#[allow(dead_code)]
impl Button05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Destructive)
            .child(TrashIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
            .child("Delete")
    }
}
