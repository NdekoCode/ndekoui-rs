use ndekoui_gpui::icons::{ArrowRightIcon, MailIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button10 {
    key: Key,
}

component!(Button10);
ndekoui_gpui::default_new!(Button10);

#[allow(dead_code)]
impl Button10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Secondary)
            .child(MailIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
            .child("Email")
            .child(
                ArrowRightIcon::new().look(
                    Look::new()
                        .mr_neg_1()
                        .opacity(0.6)
                        .transition(Moves::MOVE, 150, Curve::Default)
                        .group_hover("button", |look| look.translate_x(rems(0.125))),
                ),
            )
    }
}
