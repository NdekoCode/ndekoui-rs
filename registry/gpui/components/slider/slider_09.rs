use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

pub struct Slider09 {
    key: Key,
}

component!(Slider09);
ndekoui_gpui::default_new!(Slider09);

#[allow(dead_code)]
impl Slider09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![50.0];
        let thumb_labels = vec!["Image quality".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Image quality"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .data("aria-hidden", true)
                            .child(div().child("Low"))
                            .child(div().child("High")),
                    )
                    .child(
                        Slider::new()
                            .default_value(default_value)
                            .step(10.0)
                            .thumb_labels(thumb_labels),
                    ),
            )
    }
}
