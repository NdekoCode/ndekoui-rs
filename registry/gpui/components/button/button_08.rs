use ndekoui_gpui::icons::ArrowLeftIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button08 {
    key: Key,
}

component!(Button08);
ndekoui_gpui::default_new!(Button08);

#[allow(dead_code)]
impl Button08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Ghost)
            .child(
                ArrowLeftIcon::new().look(
                    Look::new()
                        .ml_neg_1()
                        .opacity(0.6)
                        .transition(Moves::MOVE, 150, Curve::Default)
                        .group_hover("button", |look| look.translate_x(rems(-0.125))),
                ),
            )
            .child("Back")
    }
}
