use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button02 {
    key: Key,
}

component!(Button02);
ndekoui_gpui::default_new!(Button02);

#[allow(dead_code)]
impl Button02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new().disabled(true).child("Save changes")
    }
}
