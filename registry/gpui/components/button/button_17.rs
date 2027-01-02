use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::Button;

pub struct Button17 {
    key: Key,
}

component!(Button17);
ndekoui_gpui::default_new!(Button17);

#[allow(dead_code)]
impl Button17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button17 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .look(Look::new().pl_1())
            .child(Avatar::new().look(Look::new().size_6()).seed("Lena Moss"))
            .child("@lena.moss")
    }
}
