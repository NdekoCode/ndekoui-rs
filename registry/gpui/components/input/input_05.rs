use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input05 {
    key: Key,
}

component!(Input05);
ndekoui_gpui::default_new!(Input05);

#[allow(dead_code)]
impl Input05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Email"))
            .child(
                Input::new()
                    .look(
                        Look::new()
                            .focus_visible(|look| {
                                look.border_color(theme().primary.opacity(0.6))
                                    .ring_color(theme().primary.opacity(0.25))
                            })
                            .dark(|look| {
                                look.focus_visible(|look| {
                                    look.border_color(theme().primary.opacity(0.6))
                                        .ring_color(theme().primary.opacity(0.3))
                                })
                            }),
                    )
                    .r#type("email")
                    .placeholder("you@example.com"),
            )
    }
}
