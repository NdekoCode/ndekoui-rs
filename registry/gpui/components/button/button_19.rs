use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button19 {
    key: Key,
}

component!(Button19);
ndekoui_gpui::default_new!(Button19);

#[allow(dead_code)]
impl Button19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button19 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .look(Look::new().max_sm(|look| look.aspect_square().p_0()))
            .variant(ButtonVariant::Outline)
            .child(PlusIcon::new().look(Look::new().opacity(0.6).sm(|look| look.ml_neg_1())))
            .child(
                div()
                    .look(Look::new().max_sm(|look| look.sr_only()))
                    .child("Add item"),
            )
    }
}
