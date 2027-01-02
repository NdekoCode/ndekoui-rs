use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button12 {
    key: Key,
}

component!(Button12);
ndekoui_gpui::default_new!(Button12);

#[allow(dead_code)]
impl Button12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(Button::new().variant(ButtonVariant::Ghost).child("Cancel"))
            .child(Button::new().child("Save"))
    }
}
