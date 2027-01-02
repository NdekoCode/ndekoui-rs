use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

pub struct Slider22 {
    key: Key,
}

component!(Slider22);
ndekoui_gpui::default_new!(Slider22);

#[allow(dead_code)]
impl Slider22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider22 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![5.0];
        let thumb_labels = vec!["Gain".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Gain"))
            .child(
                div()
                    .look(Look::new().flex().h_40().justify_center())
                    .child(
                        Slider::new()
                            .default_value(default_value)
                            .max(10.0)
                            .orientation(Orientation::Vertical)
                            .thumb_labels(thumb_labels),
                    ),
            )
    }
}
