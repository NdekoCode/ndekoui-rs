use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input22 {
    key: Key,
}

component!(Input22);
ndekoui_gpui::default_new!(Input22);

#[allow(dead_code)]
impl Input22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input22 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Newsletter"))
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Input::new()
                            .look(Look::new().flex_1())
                            .r#type("email")
                            .placeholder("you@example.com"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .r#type("submit")
                            .child("Subscribe"),
                    ),
            )
    }
}
