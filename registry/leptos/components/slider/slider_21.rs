use leptos::prelude::*;
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::slider::SliderChangeReason;

use super::parts::sliding_figure::{
    SlidingFigure, readout_at, readout_of, readouts_after, slides_on, value_of_readout,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const MIN_PRICE: f64 = 5.0;
const MAX_PRICE: f64 = 1240.0;

const DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const FIGURE: &str = "inline-flex";

fn dollars_of(price: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &DOLLARS);
    let Ok(format) = format else {
        return price.to_string();
    };
    format.format(price)
}

/// The price as dollars, with a plus at the top of the range.
fn price_label_of(price: f64) -> String {
    let amount = dollars_of(price);
    if price == MAX_PRICE {
        return format!("{amount}+");
    }
    amount
}

/// A price range written in the label, applied with a button.
#[component]
pub fn Slider21() -> impl IntoView {
    let readouts = RwSignal::new([MIN_PRICE, MAX_PRICE].map(readout_of).to_vec());
    let lowest = Signal::derive(move || readouts.with(|readouts| readout_at(readouts, 0)));
    let highest = Signal::derive(move || readouts.with(|readouts| readout_at(readouts, 1)));
    let prices = Signal::derive(move || {
        let current = readouts.get();
        current.iter().map(value_of_readout).collect::<Vec<f64>>()
    });
    let thumb_labels = vec!["Minimum price".to_string(), "Maximum price".to_string()];
    let change_prices = move |(values, reason): (Vec<f64>, SliderChangeReason)| {
        let should_slide = slides_on(reason);
        readouts.update(|current| *current = readouts_after(current, &values, should_slide));
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label class="tabular-nums">
                <span>
                    "From "
                    <span class="relative inline-flex">
                        <SlidingFigure readout=lowest class=FIGURE text=price_label_of />
                    </span>
                    " to "
                    <span class="relative inline-flex">
                        <SlidingFigure readout=highest class=FIGURE text=price_label_of />
                    </span>
                </span>
            </Label>
            <div class="flex items-center gap-4">
                <Slider
                    value=prices
                    on_value_change_details=change_prices
                    min=MIN_PRICE
                    max=MAX_PRICE
                    thumb_labels=thumb_labels
                />
                <Button variant=ButtonVariant::Outline>"Apply"</Button>
            </div>
        </div>
    }
}
