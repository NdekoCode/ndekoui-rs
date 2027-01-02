use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input07 {
    key: Key,
}

component!(Input07);
ndekoui_gpui::default_new!(Input07);

#[allow(dead_code)]
impl Input07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Email"))
            .child(
                Input::new()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .shadow_none()
                            .ring_color(transparent_black())
                            .dark(|look| {
                                look.bg(theme().foreground.opacity(0.06))
                                    .ring_color(transparent_black())
                            }),
                    )
                    .r#type("email")
                    .placeholder("you@example.com"),
            )
    }
}
