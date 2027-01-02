use ndekoui_gpui::prelude::*;

use crate::components::core::sliding_number::SlidingNumber;
use crate::components::ui::slider::Slider;

pub struct SlidingNumberWithSlider {
    key: Key,
}

component!(SlidingNumberWithSlider);
ndekoui_gpui::default_new!(SlidingNumberWithSlider);

#[allow(dead_code)]
impl SlidingNumberWithSlider {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SlidingNumberWithSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = use_signal(window, cx, || 100.0);
        let slide = move |values: Vec<f64>| {
            if let Some(next) = values.first() {
                value.set(*next);
            }
        };

        div()
            .look(Look::new().flex().flex_col().items_start().gap_0())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .child("Current ARR:"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .flex()
                            .items_center()
                            .gap_1()
                            .line_height(relative(1.0))
                            .tabular(),
                    )
                    .child("$")
                    .child(SlidingNumber::new().value(value())),
            )
            .child(
                Slider::new()
                    .look(Look::new().mt_2().w_32())
                    .thumb_labels(vec!["Current ARR".to_string()])
                    .min(500.0)
                    .max(100_000.0)
                    .step(50.0)
                    .value(vec![value()])
                    .on_value_change(slide),
            )
    }
}
