use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
use crate::components::ui::input::Input;

pub struct FieldDemo {
    key: Key,
}

component!(FieldDemo);
ndekoui_gpui::default_new!(FieldDemo);

#[allow(dead_code)]
impl FieldDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FieldDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_5())
            .child(
                Field::new()
                    .child(FieldLabel::new().child("Email"))
                    .child(Input::new().r#type("email").placeholder("you@example.com"))
                    .child(
                        FieldDescription::new().child("We send the sign-in code to this address."),
                    ),
            )
            .child(
                Field::new()
                    .invalid(true)
                    .child(FieldLabel::new().child("Workspace URL"))
                    .child(Input::new().default_value("my workspace"))
                    .child(
                        FieldError::new()
                            .matching(ErrorMatch::Always)
                            .child("Use letters, numbers and dashes only."),
                    ),
            )
    }
}
