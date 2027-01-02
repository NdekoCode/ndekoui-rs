use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input31 {
    key: Key,
}

component!(Input31);
ndekoui_gpui::default_new!(Input31);

#[allow(dead_code)]
impl Input31 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input31 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().relative().w_full().max_w_80())
            .child(
                FieldLabel::new()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .absolute()
                            .left_2()
                            .top_0()
                            .z(10)
                            .translate_y(relative(-0.5))
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Email"),
            )
            .child(
                Input::new()
                    .size(ControlSize::Lg)
                    .r#type("email")
                    .placeholder("you@example.com"),
            )
    }
}
