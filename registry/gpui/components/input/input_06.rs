use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input06 {
    key: Key,
}

component!(Input06);
ndekoui_gpui::default_new!(Input06);

#[allow(dead_code)]
impl Input06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .invalid(true)
            .child(FieldLabel::new().child("Email"))
            .child(Input::new().r#type("email").default_value("ada@lovelace"))
            .child(
                FieldError::new()
                    .matching(ErrorMatch::Always)
                    .child("This address has no domain ending. Try ada@lovelace.dev."),
            )
    }
}
