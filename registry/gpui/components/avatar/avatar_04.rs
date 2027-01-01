use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

pub struct Avatar04 {
    key: Key,
}

component!(Avatar04);
ndekoui_gpui::default_new!(Avatar04);

#[allow(dead_code)]
impl Avatar04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Avatar::new()
            .look(Look::new().rounded(theme().radius_md))
            .seed("Kelly King")
            .role(Role::Image)
            .aria_label("Kelly King")
    }
}
