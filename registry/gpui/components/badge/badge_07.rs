use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

pub struct Badge07 {
    key: Key,
}

component!(Badge07);
ndekoui_gpui::default_new!(Badge07);

#[allow(dead_code)]
impl Badge07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new()
            .variant(BadgeVariant::Outline)
            .child(
                CheckIcon::new()
                    .look(Look::new().text_color(theme().success_foreground))
                    .stroke_width(2.5),
            )
            .child("Verified")
    }
}
