use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::SliderChangeReason;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

use super::parts::sliding_figure::{Readout, SlidingFigure, readout_after, readout_of, slides_on};

const MIN_CREDITS: f64 = 0.0;
const MAX_CREDITS: f64 = 200.0;
const CREDIT_STEP: f64 = 5.0;
const INITIAL_CREDITS: f64 = 100.0;

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn figure_text(value: f64) -> String {
    value.to_string()
}

fn stepped_readout(current: Readout, step: f64) -> Readout {
    let next_value = current.value + step;
    let credits = next_value.clamp(MIN_CREDITS, MAX_CREDITS);
    readout_after(current, credits, true)
}

pub struct Slider20 {
    key: Key,
}

component!(Slider20);
ndekoui_gpui::default_new!(Slider20);

#[allow(dead_code)]
impl Slider20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let readout = use_signal(window, cx, || readout_of(INITIAL_CREDITS));
        let current = readout();
        let is_at_min = current.value == MIN_CREDITS;
        let is_at_max = current.value == MAX_CREDITS;
        let slider_value = vec![current.value];
        let thumb_labels = vec!["Credits a month".to_string()];
        let change_credits = {
            let readout = readout.clone();
            move |(values, reason): (Vec<f64>, SliderChangeReason)| {
                let next_value = first_value_of(&values);
                let should_slide = slides_on(reason);
                let previous = *readout.peek();
                readout.set(readout_after(previous, next_value, should_slide));
            }
        };
        let decrease_credits = {
            let readout = readout.clone();
            move |_| {
                readout.with_mut(|current| {
                    *current = stepped_readout(*current, -CREDIT_STEP);
                })
            }
        };
        let increase_credits =
            move |_| readout.with_mut(|current| *current = stepped_readout(*current, CREDIT_STEP));
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                Label::new()
                    .look(Look::new().gap_1().tabular())
                    .child(
                        div()
                            .look(Look::new().relative().flex())
                            .data("aria-hidden", true)
                            .child(
                                SlidingFigure::new(current, figure_text).look(Look::new().flex()),
                            ),
                    )
                    .child(div().child("credits a month")),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .on_click(decrease_credits)
                            .disabled(is_at_min)
                            .focusable_when_disabled(true)
                            .aria_label("Remove 5 credits")
                            .child(MinusIcon::new()),
                    )
                    .child(
                        Slider::new()
                            .look(Look::new().flex_grow_1())
                            .value(slider_value)
                            .on_value_change_details(change_credits)
                            .min(MIN_CREDITS)
                            .max(MAX_CREDITS)
                            .step(CREDIT_STEP)
                            .thumb_labels(thumb_labels),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .on_click(increase_credits)
                            .disabled(is_at_max)
                            .focusable_when_disabled(true)
                            .aria_label("Add 5 credits")
                            .child(PlusIcon::new()),
                    ),
            )
    }
}
