use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea08 {
    key: Key,
}

component!(Textarea08);
ndekoui_gpui::default_new!(Textarea08);

#[allow(dead_code)]
impl Textarea08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Reply"))
            .child(
                Textarea::new()
                    .look(Look::new().min_h_12())
                    .id(id)
                    .placeholder("Write a short reply")
                    .rows(2),
            )
    }
}
