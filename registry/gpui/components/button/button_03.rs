use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

pub struct Button03 {
    key: Key,
}

component!(Button03);
ndekoui_gpui::default_new!(Button03);

#[allow(dead_code)]
impl Button03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new().size(ButtonSize::Lg).child("Get started")
    }
}
