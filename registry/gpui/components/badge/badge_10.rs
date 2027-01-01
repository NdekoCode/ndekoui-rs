use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

pub struct Badge10 {
    key: Key,
}

component!(Badge10);
ndekoui_gpui::default_new!(Badge10);

#[allow(dead_code)]
impl Badge10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new()
            .look(Look::new().gap_1p5())
            .variant(BadgeVariant::Outline)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().destructive)
                            .size_1p5()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true),
            )
            .child("Failed")
    }
}
