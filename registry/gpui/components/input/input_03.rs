use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input03 {
    key: Key,
}

component!(Input03);
ndekoui_gpui::default_new!(Input03);

#[allow(dead_code)]
impl Input03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Email"))
            .child(Input::new().r#type("email").placeholder("you@example.com"))
            .child(FieldDescription::new().child("We will not share your email with anyone."))
    }
}
