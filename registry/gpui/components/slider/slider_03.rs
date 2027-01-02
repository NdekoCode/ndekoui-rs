use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

pub struct Slider03 {
    key: Key,
}

component!(Slider03);
ndekoui_gpui::default_new!(Slider03);

#[allow(dead_code)]
impl Slider03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![20.0];
        let thumb_labels = vec!["Grid spacing".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Grid spacing"))
            .child(
                Slider::new()
                    .look(Look::new().descendants("*", |look| {
                        look.when_data("index", |look| look.rounded(px(5.0)))
                    }))
                    .default_value(default_value)
                    .max(100.0)
                    .step(10.0)
                    .thumb_labels(thumb_labels),
            )
    }
}
