use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

pub struct Slider02 {
    key: Key,
}

component!(Slider02);
ndekoui_gpui::default_new!(Slider02);

#[allow(dead_code)]
impl Slider02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![25.0];
        let thumb_labels = vec!["Brightness".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                Label::new()
                    .look(Look::new().opacity(0.5))
                    .child("Brightness"),
            )
            .child(
                Slider::new()
                    .default_value(default_value)
                    .disabled(true)
                    .thumb_labels(thumb_labels),
            )
    }
}
