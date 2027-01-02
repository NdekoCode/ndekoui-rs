use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input53 {
    key: Key,
}

component!(Input53);
ndekoui_gpui::default_new!(Input53);

#[allow(dead_code)]
impl Input53 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input53 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Account ID"))
            .child(
                Input::new()
                    .look(
                        Look::new()
                            .when_data("readonly", |look| {
                                look.bg(theme().foreground.opacity(0.04)).shadow_none()
                            })
                            .dark(|look| {
                                look.when_data("readonly", |look| {
                                    look.bg(theme().foreground.opacity(0.02))
                                })
                            }),
                    )
                    .default_value("acct_8f3k2m9q")
                    .readonly(true),
            )
    }
}
