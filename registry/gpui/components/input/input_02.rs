use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input02 {
    key: Key,
}

component!(Input02);
ndekoui_gpui::default_new!(Input02);

#[allow(dead_code)]
impl Input02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(
                FieldLabel::new().child("Email").child(
                    div()
                        .look(Look::new().text_color(theme().destructive_ink).ml_neg_1())
                        .data("aria-hidden", true)
                        .child("*"),
                ),
            )
            .child(
                Input::new()
                    .r#type("email")
                    .placeholder("you@example.com")
                    .required(true),
            )
    }
}
