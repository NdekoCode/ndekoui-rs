use ndekoui_gpui::number_format::{MeasureUnit, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const GIGABYTES: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Unit(MeasureUnit::Gigabyte),
    ..NumberFormatOptions::new()
};

pub struct Slider06 {
    key: Key,
}

component!(Slider06);
ndekoui_gpui::default_new!(Slider06);

#[allow(dead_code)]
impl Slider06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![15.0];
        let thumb_labels = vec!["Storage limit".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Storage limit"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        Slider::new()
                            .default_value(default_value)
                            .min(5.0)
                            .max(35.0)
                            .format(GIGABYTES)
                            .thumb_labels(thumb_labels),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(div().child("5 GB"))
                            .child(div().child("20 GB"))
                            .child(div().child("35 GB")),
                    ),
            )
    }
}
