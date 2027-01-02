use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

pub struct Avatar01 {
    key: Key,
}

component!(Avatar01);
ndekoui_gpui::default_new!(Avatar01);

#[allow(dead_code)]
impl Avatar01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Avatar::new()
            .seed("Kelly King")
            .role(Role::Image)
            .aria_label("Kelly King")
    }
}
