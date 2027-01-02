use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

pub struct Slider01 {
    key: Key,
}

component!(Slider01);
ndekoui_gpui::default_new!(Slider01);

#[allow(dead_code)]
impl Slider01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![25.0];
        let thumb_labels = vec!["Opacity".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Opacity"))
            .child(
                Slider::new()
                    .default_value(default_value)
                    .thumb_labels(thumb_labels),
            )
    }
}
