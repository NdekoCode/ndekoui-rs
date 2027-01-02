use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

pub struct Badge08 {
    key: Key,
}

component!(Badge08);
ndekoui_gpui::default_new!(Badge08);

#[allow(dead_code)]
impl Badge08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new()
            .look(Look::new().gap_1p5())
            .variant(BadgeVariant::Outline)
            .child(
                div()
                    .look(Look::new().bg(theme().success).size_1p5().rounded_full())
                    .data("aria-hidden", true),
            )
            .child("Active")
    }
}
