use ndekoui_gpui::icons::UserRoundIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::{Avatar, AvatarFallback};

pub struct Avatar03 {
    key: Key,
}

component!(Avatar03);
ndekoui_gpui::default_new!(Avatar03);

#[allow(dead_code)]
impl Avatar03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Avatar::new().child(
            AvatarFallback::new()
                .child(UserRoundIcon::new().look(Look::new().size_4().opacity(0.6))),
        )
    }
}
