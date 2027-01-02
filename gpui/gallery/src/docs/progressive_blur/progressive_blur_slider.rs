use ndekoui_gpui::prelude::*;

use crate::components::core::infinite_slider::InfiniteSlider;
use crate::components::core::progressive_blur::{ProgressiveBlur, ProgressiveBlurDirection};

const FIGURES: [u32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

fn figure_of(figure: u32) -> AnyElement {
    div()
        .look(
            Look::new()
                .text_color(theme().foreground)
                .w_32()
                .text_center()
                .text_size(rems(2.25))
                .line_height(rems(2.5))
                .font_weight(FontWeight::MEDIUM)
                .tabular(),
        )
        .child(figure.to_string())
        .into_any_element()
}

pub struct ProgressiveBlurSlider {
    key: Key,
}

component!(ProgressiveBlurSlider);
ndekoui_gpui::default_new!(ProgressiveBlurSlider);

#[allow(dead_code)]
impl ProgressiveBlurSlider {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProgressiveBlurSlider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .relative()
                    .h(px(350.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .child(
                InfiniteSlider::new()
                    .look(Look::new().flex().h_full().w_full().items_center())
                    .children(FIGURES.into_iter().map(|item| figure_of(item))),
            )
            .child(
                ProgressiveBlur::new()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_full()
                            .w(px(200.0)),
                    )
                    .direction(ProgressiveBlurDirection::Left)
                    .blur_intensity(1.0),
            )
            .child(
                ProgressiveBlur::new()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .top_0()
                            .right_0()
                            .h_full()
                            .w(px(200.0)),
                    )
                    .direction(ProgressiveBlurDirection::Right)
                    .blur_intensity(1.0),
            )
    }
}
