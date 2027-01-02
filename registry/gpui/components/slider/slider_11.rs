use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

pub struct Slider11 {
    key: Key,
}

component!(Slider11);
ndekoui_gpui::default_new!(Slider11);

#[allow(dead_code)]
impl Slider11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![20.0, 70.0];
        let thumb_labels = vec!["Minimum age".to_string(), "Maximum age".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Age range"))
            .child(
                Slider::new()
                    .default_value(default_value)
                    .step(10.0)
                    .thumb_labels(thumb_labels),
            )
    }
}
