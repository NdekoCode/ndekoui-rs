use ndekoui_gpui::prelude::*;

use crate::components::ui::slider::Slider;

pub struct SliderDemo {
    key: Key,
}

component!(SliderDemo);
ndekoui_gpui::default_new!(SliderDemo);

#[allow(dead_code)]
impl SliderDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SliderDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let volume_labels = vec!["Volume".to_string()];
        let estimate_labels = vec![
            "Shortest estimate".to_string(),
            "Longest estimate".to_string(),
        ];

        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_6())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Volume"),
                    )
                    .child(
                        Slider::new()
                            .default_value(vec![40.0])
                            .thumb_labels(volume_labels),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Estimate, in hours"),
                    )
                    .child(
                        Slider::new()
                            .default_value(vec![8.0, 24.0])
                            .min(0.0)
                            .max(40.0)
                            .thumb_labels(estimate_labels),
                    ),
            )
    }
}
