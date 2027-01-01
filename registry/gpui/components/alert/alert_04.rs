use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Alert04 {
    key: Key,
}

component!(Alert04);
ndekoui_gpui::default_new!(Alert04);

#[allow(dead_code)]
impl Alert04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Alert04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.1))
                    .text_color(theme().destructive_ink)
                    .ring(theme().hairline, theme().destructive.opacity(0.25))
                    .flex()
                    .items_start()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_2p5(),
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
