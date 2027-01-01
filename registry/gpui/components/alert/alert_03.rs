use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Alert03 {
    key: Key,
}

component!(Alert03);
ndekoui_gpui::default_new!(Alert03);

#[allow(dead_code)]
impl Alert03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Alert03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .items_start()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_2p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Alert)
            .child(
                StatusOrb::new()
                    .tone(StatusOrbTone::Error)
                    .size(StatusOrbSize::Sm),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .py_0p5()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child("The export failed. Try again in a few minutes."),
            )
    }
}
