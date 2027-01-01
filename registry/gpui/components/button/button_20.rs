use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct Button20 {
    key: Key,
}

component!(Button20);
ndekoui_gpui::default_new!(Button20);

#[allow(dead_code)]
impl Button20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button20 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .aria_label("Add item")
            .child(PlusIcon::new())
    }
}
