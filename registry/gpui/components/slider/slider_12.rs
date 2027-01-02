use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{MeasureUnit, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::SliderChangeReason;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

use super::parts::sliding_figure::{
    SlidingFigure, readout_at, readout_of, readouts_after, slides_on, value_of_readout,
};

const INITIAL_DISCOUNTS: [f64; 2] = [25.0, 75.0];

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Unit(MeasureUnit::Percent),
    ..NumberFormatOptions::new()
};

fn figure_look() -> Look {
    Look::new().flex()
}

fn percent_text(value: f64) -> String {
    format!("{value}%")
}

pub struct Slider12 {
    key: Key,
}

component!(Slider12);
ndekoui_gpui::default_new!(Slider12);

#[allow(dead_code)]
impl Slider12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let readouts = use_signal(window, cx, || INITIAL_DISCOUNTS.map(readout_of).to_vec());
        let current = readouts();
        let lowest = readout_at(&current, 0);
        let highest = readout_at(&current, 1);
        let discounts: Vec<f64> = current.iter().map(value_of_readout).collect();
        let thumb_labels = vec![
            "Lowest discount".to_string(),
            "Highest discount".to_string(),
        ];
        let change_discounts = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
            let should_slide = slides_on(reason);
            let previous = readouts.peek().clone();
            readouts.set(readouts_after(&previous, &values, should_slide));
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(Label::new().child("Discount range"))
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(Look::new().relative().flex()).child(
                                SlidingFigure::new(lowest, percent_text).look(figure_look()),
                            ))
                            .child(" to ")
                            .child(div().look(Look::new().relative().flex()).child(
                                SlidingFigure::new(highest, percent_text).look(figure_look()),
                            )),
                    ),
            )
            .child(
                Slider::new()
                    .value(discounts)
                    .on_value_change_details(change_discounts)
                    .format(PERCENT)
                    .thumb_labels(thumb_labels),
            )
    }
}
