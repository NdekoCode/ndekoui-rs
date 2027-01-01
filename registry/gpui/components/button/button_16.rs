use ndekoui_gpui::icons::PrinterIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::kbd::Kbd;

pub struct Button16 {
    key: Key,
}

component!(Button16);
ndekoui_gpui::default_new!(Button16);

#[allow(dead_code)]
impl Button16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button16 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Outline)
            .child(PrinterIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
            .child("Print")
            .child(Kbd::new().look(Look::new().ml_1().mr_neg_1()).child("⌘P"))
    }
}
