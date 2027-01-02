use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

pub struct Slider04 {
    key: Key,
}

component!(Slider04);
ndekoui_gpui::default_new!(Slider04);

#[allow(dead_code)]
impl Slider04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![25.0];
        let thumb_labels = vec!["Saturation".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Saturation"))
            .child(
                Slider::new()
                    .look(Look::new().descendants("*", |look| {
                        look.when_data("index", |look| look.bg(theme().primary))
                    }))
                    .default_value(default_value)
                    .thumb_labels(thumb_labels),
            )
    }
}
