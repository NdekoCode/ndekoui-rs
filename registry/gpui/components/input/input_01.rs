use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input01 {
    key: Key,
}

component!(Input01);
ndekoui_gpui::default_new!(Input01);

#[allow(dead_code)]
impl Input01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Email"))
            .child(Input::new().r#type("email").placeholder("you@example.com"))
    }
}
