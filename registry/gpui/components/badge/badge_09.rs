use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

pub struct Badge09 {
    key: Key,
}

component!(Badge09);
ndekoui_gpui::default_new!(Badge09);

#[allow(dead_code)]
impl Badge09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new()
            .look(Look::new().gap_1p5())
            .variant(BadgeVariant::Outline)
            .child(
                div()
                    .look(Look::new().bg(theme().warning).size_1p5().rounded_full())
                    .data("aria-hidden", true),
            )
            .child("Pending")
    }
}
