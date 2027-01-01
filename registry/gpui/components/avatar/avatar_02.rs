use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::{Avatar, AvatarFallback};

pub struct Avatar02 {
    key: Key,
}

component!(Avatar02);
ndekoui_gpui::default_new!(Avatar02);

#[allow(dead_code)]
impl Avatar02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Avatar::new().child(AvatarFallback::new().child("KK"))
    }
}
