use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Alert06 {
    key: Key,
}

component!(Alert06);
ndekoui_gpui::default_new!(Alert06);

#[allow(dead_code)]
impl Alert06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Alert06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().success.opacity(0.1))
                    .text_color(theme().success_foreground)
                    .ring(theme().hairline, theme().success.opacity(0.25))
                    .flex()
                    .items_start()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_2p5(),
            )
            .role(Role::Status)
            .child(
                StatusOrb::new()
                    .tone(StatusOrbTone::Success)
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
                    .child("Your changes have been saved."),
            )
    }
}
