use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input08 {
    key: Key,
}

component!(Input08);
ndekoui_gpui::default_new!(Input08);

#[allow(dead_code)]
impl Input08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .disabled(true)
            .child(FieldLabel::new().child("Email"))
            .child(Input::new().r#type("email").placeholder("you@example.com"))
    }
}
