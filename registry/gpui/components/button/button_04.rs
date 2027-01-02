use ndekoui_gpui::icons::ArchiveIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button04 {
    key: Key,
}

component!(Button04);
ndekoui_gpui::default_new!(Button04);

#[allow(dead_code)]
impl Button04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .child(ArchiveIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
            .child("Archive")
    }
}
