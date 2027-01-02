use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::SliderChangeReason;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

use super::parts::sliding_figure::{SlidingFigure, readout_after, readout_of, slides_on};

const INITIAL_CONTRAST: f64 = 25.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn figure_text(value: f64) -> String {
    value.to_string()
}

pub struct Slider08 {
    key: Key,
}

component!(Slider08);
ndekoui_gpui::default_new!(Slider08);

#[allow(dead_code)]
impl Slider08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let readout = use_signal(window, cx, || readout_of(INITIAL_CONTRAST));
        let current = readout();
        let slider_value = vec![current.value];
        let thumb_labels = vec!["Contrast".to_string()];
        let change_contrast = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
            let next_value = first_value_of(&values);
            let should_slide = slides_on(reason);
            let previous = *readout.peek();
            readout.set(readout_after(previous, next_value, should_slide));
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(Label::new().child("Contrast"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(
                                SlidingFigure::new(current, figure_text).look(Look::new().flex()),
                            ),
                    ),
            )
            .child(
                Slider::new()
                    .value(slider_value)
                    .on_value_change_details(change_contrast)
                    .thumb_labels(thumb_labels),
            )
    }
}
