use ndekoui_gpui::icons::DownloadIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button07 {
    key: Key,
}

component!(Button07);
ndekoui_gpui::default_new!(Button07);

#[allow(dead_code)]
impl Button07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Outline)
            .child("Export")
            .child(DownloadIcon::new().look(Look::new().mr_neg_1().opacity(0.6)))
    }
}
