use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Alert08 {
    key: Key,
}

component!(Alert08);
ndekoui_gpui::default_new!(Alert08);

#[allow(dead_code)]
impl Alert08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Alert08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().info.opacity(0.1))
                    .text_color(theme().info_foreground)
                    .ring(theme().hairline, theme().info.opacity(0.25))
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
                    .tone(StatusOrbTone::Info)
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
                    .child("Invoices are now sent on the first day of each month."),
            )
    }
}
