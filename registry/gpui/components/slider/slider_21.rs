use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::SliderChangeReason;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

use super::parts::sliding_figure::{
    SlidingFigure, readout_at, readout_of, readouts_after, slides_on, value_of_readout,
};

const MIN_PRICE: f64 = 5.0;
const MAX_PRICE: f64 = 1240.0;

const DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn figure_look() -> Look {
    Look::new().flex()
}

fn dollars_of(price: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &DOLLARS);
    let Ok(format) = format else {
        return price.to_string();
    };
    format.format(price)
}

fn price_label_of(price: f64) -> String {
    let amount = dollars_of(price);
    if price == MAX_PRICE {
        return format!("{amount}+");
    }
    amount
}

pub struct Slider21 {
    key: Key,
}

component!(Slider21);
ndekoui_gpui::default_new!(Slider21);

#[allow(dead_code)]
impl Slider21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider21 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let readouts = use_signal(window, cx, || {
            [MIN_PRICE, MAX_PRICE].map(readout_of).to_vec()
        });
        let current = readouts();
        let lowest = readout_at(&current, 0);
        let highest = readout_at(&current, 1);
        let prices: Vec<f64> = current.iter().map(value_of_readout).collect();
        let thumb_labels = vec!["Minimum price".to_string(), "Maximum price".to_string()];
        let change_prices = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
            let should_slide = slides_on(reason);
            let previous = readouts.peek().clone();
            readouts.set(readouts_after(&previous, &values, should_slide));
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                Label::new().look(Look::new().tabular()).child(
                    html::inline()
                        .child("From ")
                        .child(
                            div().look(Look::new().relative().flex()).child(
                                SlidingFigure::new(lowest, price_label_of).look(figure_look()),
                            ),
                        )
                        .child(" to ")
                        .child(div().look(Look::new().relative().flex()).child(
                            SlidingFigure::new(highest, price_label_of).look(figure_look()),
                        )),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        Slider::new()
                            .value(prices)
                            .on_value_change_details(change_prices)
                            .min(MIN_PRICE)
                            .max(MAX_PRICE)
                            .thumb_labels(thumb_labels),
                    )
                    .child(Button::new().variant(ButtonVariant::Outline).child("Apply")),
            )
    }
}
