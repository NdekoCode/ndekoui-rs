use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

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

const BAR_FILL: &str = "bg-foreground/10 size-full transition-colors duration-150";

const PRICE_SIGN: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 text-[13px] peer-disabled:opacity-50";

/// One bar of the histogram: the prices from `start` up to `end`.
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

fn bar_height_of(bar: &Bar, tallest: usize) -> String {
    let count = bar.count as f64;
    let tallest_count = tallest as f64;
    let ratio = count / tallest_count;
    let percent = ratio * 100.0;
    format!("height:{percent}%")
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

fn bar_fill_classes(is_selected: bool) -> String {
    if is_selected {
        return cn(&[BAR_FILL, "bg-primary/40"]);
    }
    cn(&[BAR_FILL])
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

/// A price range over a histogram of the prices: the bars in the range
/// light up, and the button counts the items it holds.
#[component]
pub fn Slider26() -> impl IntoView {
    let id = use_id();
    let min_id = format!("{id}-min");
    let max_id = format!("{id}-max");
    let slider = use_slider_with_input(SliderWithInputOptions {
        min_value: min_price(),
        max_value: max_price(),
        initial_value: Some(INITIAL_PRICES.to_vec()),
        default_value: None,
    });
    let slider_value = slider.slider_value;
    let input_values = slider.input_values;
    let change_slider = move |value: Vec<f64>| slider.handle_slider_change(value);
    let matches = Memo::new(move |_| slider_value.with(|range| matches_in(range)));
    let has_no_matches = Signal::derive(move || matches.get() == 0);
    let show_label = move || show_label_of(matches.get());
    let min_text = Signal::derive(move || input_values.with(|values| text_at(values, 0)));
    let max_text = Signal::derive(move || input_values.with(|values| text_at(values, 1)));
    let thumb_labels = vec!["Minimum price".to_string(), "Maximum price".to_string()];
    let commit_input = move |index: usize| {
        let typed = input_values.with_untracked(|values| text_at(values, index));
        slider.validate_and_update_value(&typed, index);
    };
    let commit_on_enter = move |event: ev::KeyboardEvent, index: usize| {
        if event.key() != "Enter" {
            return;
        }
        commit_input(index);
    };
    let bars = bars_of();
    let tallest = tallest_of(&bars);
    let bar_views = bars.into_iter().map(move |bar| {
        let height = bar_height_of(&bar, tallest);
        let fill_classes = move || {
            let is_selected =
                slider_value.with(|range| is_bar_selected(&bar, range, matches.get()));
            bar_fill_classes(is_selected)
        };
        view! {
            <div class="flex flex-1 justify-center" style=height>
                <span class=fill_classes></span>
            </div>
        }
    });
    let bar_views = bar_views.collect_view();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-4">
            <Label>"Price"</Label>
            <div class="flex flex-col">
                <div class="flex h-12 w-full items-end" aria-hidden="true">
                    {bar_views}
                </div>
                <Slider
                    value=slider_value
                    on_value_change=change_slider
                    min=min_price()
                    max=max_price()
                    thumb_labels=thumb_labels
                />
            </div>
            <div class="grid grid-cols-2 gap-4">
                <div class="flex flex-col gap-1.5">
                    <Label attr:r#for=min_id.clone()>"Min price"</Label>
                    <div class="relative">
                        <Input
                            id=min_id
                            class="peer ps-6 tabular-nums"
                            attr:r#type="text"
                            attr:inputmode="decimal"
                            value=min_text
                            on:input=move |event| slider.handle_input_change(&event, 0)
                            on:blur=move |_| commit_input(0)
                            on:keydown=move |event: ev::KeyboardEvent| commit_on_enter(event, 0)
                        />
                        <span class=PRICE_SIGN>"$"</span>
                    </div>
                </div>
                <div class="flex flex-col gap-1.5">
                    <Label attr:r#for=max_id.clone()>"Max price"</Label>
                    <div class="relative">
                        <Input
                            id=max_id
                            class="peer ps-6 tabular-nums"
                            attr:r#type="text"
                            attr:inputmode="decimal"
                            value=max_text
                            on:input=move |event| slider.handle_input_change(&event, 1)
                            on:blur=move |_| commit_input(1)
                            on:keydown=move |event: ev::KeyboardEvent| commit_on_enter(event, 1)
                        />
                        <span class=PRICE_SIGN>"$"</span>
                    </div>
                </div>
            </div>
            <Button variant=ButtonVariant::Outline class="w-full" disabled=has_no_matches>
                {show_label}
            </Button>
        </div>
    }
}
