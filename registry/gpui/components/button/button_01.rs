use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button01 {
    key: Key,
}

component!(Button01);
ndekoui_gpui::default_new!(Button01);

#[allow(dead_code)]
impl Button01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new().child("Create project")
    }
}
