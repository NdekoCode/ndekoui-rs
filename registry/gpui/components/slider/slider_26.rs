use gpui::KeyDownEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const PRICES: &[i32] = &[
    80, 95, 110, 125, 130, 140, 145, 150, 155, 165, 175, 185, 195, 205, 215, 225, 235, 245, 255,
    260, 265, 270, 275, 280, 285, 290, 290, 295, 295, 295, 298, 299, 300, 305, 310, 315, 320, 325,
    330, 335, 340, 345, 350, 355, 360, 365, 365, 375, 380, 385, 390, 395, 400, 405, 410, 415, 420,
    425, 430, 435, 440, 445, 450, 455, 460, 465, 470, 475, 480, 485, 490, 495, 495, 498, 499, 500,
    500, 500, 515, 530, 545, 560, 575, 590, 605, 620, 635, 650, 655, 660, 665, 670, 675, 680, 685,
    690, 695, 700, 700, 700, 700, 700, 700, 725, 750, 775, 800, 815, 830, 845, 845, 845, 870, 875,
    880, 885, 890, 895, 898, 900,
];

const BAR_COUNT: u32 = 40;

const INITIAL_PRICES: [f64; 2] = [200.0, 780.0];

fn bar_fill_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .size_full()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn price_sign_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .flex()
        .items_center()
        .pl_2p5()
        .text_size(px(13.0))
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

#[derive(Clone, Copy, PartialEq)]
struct Bar {
    start: f64,
    end: f64,
    count: usize,
}

fn min_price() -> f64 {
    let lowest = PRICES.iter().min();
    let lowest = lowest.copied().unwrap_or_default();
    f64::from(lowest)
}

fn max_price() -> f64 {
    let highest = PRICES.iter().max();
    let highest = highest.copied().unwrap_or_default();
    f64::from(highest)
}

fn bar_width() -> f64 {
    let span = max_price() - min_price();
    span / f64::from(BAR_COUNT)
}

fn is_within(price: f64, min: f64, max: f64) -> bool {
    let is_above_min = price >= min;
    let is_below_max = price <= max;
    is_above_min && is_below_max
}

fn count_prices_between(min: f64, max: f64) -> usize {
    let prices = PRICES.iter().map(|price| f64::from(*price));
    prices.filter(|price| is_within(*price, min, max)).count()
}

fn is_in_bar(price: f64, start: f64, end: f64) -> bool {
    let is_from_start = price >= start;
    let is_before_end = price < end;
    is_from_start && is_before_end
}

fn bar_at(index: u32) -> Bar {
    let offset = f64::from(index) * bar_width();
    let start = min_price() + offset;
    let end = start + bar_width();
    let prices = PRICES.iter().map(|price| f64::from(*price));
    let count = prices.filter(|price| is_in_bar(*price, start, end)).count();
    Bar { start, end, count }
}

fn bars_of() -> Vec<Bar> {
    let indexes = 0..BAR_COUNT;
    indexes.map(bar_at).collect()
}

fn tallest_of(bars: &[Bar]) -> usize {
    let counts = bars.iter().map(|bar| bar.count);
    counts.max().unwrap_or_default()
}

fn bar_height_of(bar: &Bar, tallest: usize) -> Look {
    let count = bar.count as f64;
    let tallest_count = tallest as f64;
    let ratio = count / tallest_count;
    let percent = ratio * 100.0;
    Look::new().h(relative(percent as f32 / 100.0))
}

fn value_at(range: &[f64], index: usize) -> f64 {
    let value = range.get(index);
    value.copied().unwrap_or_default()
}

fn text_at(values: &[String], index: usize) -> String {
    let text = values.get(index);
    text.cloned().unwrap_or_default()
}

fn matches_in(range: &[f64]) -> usize {
    let lowest = value_at(range, 0);
    let highest = value_at(range, 1);
    count_prices_between(lowest, highest)
}

fn is_bar_selected(bar: &Bar, range: &[f64], matches: usize) -> bool {
    let lowest = value_at(range, 0);
    let highest = value_at(range, 1);
    let has_matches = matches > 0;
    let starts_before_highest = bar.start <= highest;
    let ends_after_lowest = bar.end >= lowest;
    has_matches && starts_before_highest && ends_after_lowest
}

fn bar_fill_looks(is_selected: bool) -> Look {
    if is_selected {
        return cn([
            bar_fill_look(),
            Look::new().bg(theme().primary.opacity(0.4)),
        ]);
    }
    bar_fill_look()
}

fn show_label_of(matches: usize) -> String {
    if matches == 0 {
        return "No items in this range".to_string();
    }
    if matches == 1 {
        return "Show 1 item".to_string();
    }
    format!("Show {matches} items")
}

pub struct Slider26 {
    key: Key,
}

component!(Slider26);
ndekoui_gpui::default_new!(Slider26);

#[allow(dead_code)]
impl Slider26 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider26 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let min_id = format!("{id}-min");
        let max_id = format!("{id}-max");
        let slider = use_slider_with_input(
            window,
            cx,
            SliderWithInputOptions {
                min_value: min_price(),
                max_value: max_price(),
                initial_value: Some(INITIAL_PRICES.to_vec()),
                default_value: None,
            },
        );
        let slider_value = slider.slider_value;
        let input_values = slider.input_values;
        let change_slider = {
            let slider = slider.clone();
            move |value: Vec<f64>| slider.handle_slider_change(value)
        };
        let range = slider_value();
        let matches = matches_in(&range);
        let has_no_matches = matches == 0;
        let show_label = show_label_of(matches);
        let typed = input_values();
        let min_text = text_at(&typed, 0);
        let max_text = text_at(&typed, 1);
        let thumb_labels = vec!["Minimum price".to_string(), "Maximum price".to_string()];
        let commit_input = {
            let slider = slider.clone();
            move |index: usize| {
                let typed = text_at(&input_values(), index);
                slider.validate_and_update_value(&typed, index);
            }
        };
        let commit_on_enter = {
            let commit_input = commit_input.clone();
            move |event: KeyDownEvent, index: usize| {
                if html::key_of(&event).to_string() != "Enter" {
                    return;
                }
                commit_input(index);
            }
        };
        let bars = bars_of();
        let tallest = tallest_of(&bars);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_4())
            .child(Label::new().child("Price"))
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        div()
                            .look(Look::new().flex().h_12().w_full().items_end())
                            .data("aria-hidden", true)
                            .children(bars.iter().map(|bar| {
                                div()
                                    .id(bar.start.to_string())
                                    .look(cn([
                                        Look::new().flex().flex_1().justify_center(),
                                        bar_height_of(bar, tallest),
                                    ]))
                                    .child(div().look(bar_fill_looks(is_bar_selected(
                                        bar, &range, matches,
                                    ))))
                            })),
                    )
                    .child(
                        Slider::new()
                            .value(range.clone())
                            .on_value_change(change_slider)
                            .min(min_price())
                            .max(max_price())
                            .thumb_labels(thumb_labels),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(Label::new().r#for(min_id.clone()).child("Min price"))
                            .child(
                                div()
                                    .look(Look::new().relative())
                                    .child(
                                        Input::new()
                                            .look(Look::new().peer("peer").pl_6().tabular())
                                            .id(min_id)
                                            .r#type("text")
                                            .value(min_text)
                                            .on_input({
                                                let slider = slider.clone();
                                                move |event: FormEvent| {
                                                    slider.handle_input_change(&event, 0)
                                                }
                                            })
                                            .on_blur({
                                                let commit_input = commit_input.clone();
                                                move |_| commit_input(0)
                                            })
                                            .on_key_down({
                                                let commit_on_enter = commit_on_enter.clone();
                                                move |event: KeyDownEvent| commit_on_enter(event, 0)
                                            }),
                                    )
                                    .child(div().look(price_sign_look()).child("$")),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(Label::new().r#for(max_id.clone()).child("Max price"))
                            .child(
                                div()
                                    .look(Look::new().relative())
                                    .child(
                                        Input::new()
                                            .look(Look::new().peer("peer").pl_6().tabular())
                                            .id(max_id)
                                            .r#type("text")
                                            .value(max_text)
                                            .on_input(move |event: FormEvent| {
                                                slider.handle_input_change(&event, 1)
                                            })
                                            .on_blur(move |_| commit_input(1))
                                            .on_key_down(move |event: KeyDownEvent| {
                                                commit_on_enter(event, 1)
                                            }),
                                    )
                                    .child(div().look(price_sign_look()).child("$")),
                            ),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Outline)
                    .disabled(has_no_matches)
                    .child(show_label),
            )
    }
}
