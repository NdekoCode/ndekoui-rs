use ndekoui_gpui::icons::ChevronLeftIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button50 {
    key: Key,
}

component!(Button50);
ndekoui_gpui::default_new!(Button50);

#[allow(dead_code)]
impl Button50 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button50 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .look(Look::new().gap_1())
            .variant(ButtonVariant::Link)
            .child(ChevronLeftIcon::new().look(Look::new().opacity(0.6)))
            .child("Go back")
    }
}
