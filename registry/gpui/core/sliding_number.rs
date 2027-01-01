use ndekoui_gpui::motion::{
    Carry, SlideItem, SpringOptions, Transition, use_layout_slide, use_spring_value,
};
use ndekoui_gpui::prelude::*;

const SPRING: SpringOptions = SpringOptions::physical(280.0, 18.0, 0.3);

const SLIDE: Transition = Transition::Spring(SPRING);

const FIGURES: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

#[derive(Clone, Debug, PartialEq)]
struct Place {
    key: String,
    digit: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Places {
    is_negative: bool,
    integer: Vec<Place>,
    decimal: Vec<Place>,
}

fn digits_of(text: &str) -> Vec<u8> {
    let mut digits = Vec::new();
    for character in text.chars() {
        let digit = character.to_digit(10).unwrap_or_default();
        digits.push(digit as u8);
    }
    digits
}

fn places_of(value: f64, pads_start: bool) -> Places {
    let written = value.abs().to_string();
    let (integer_text, decimal_text) = written.split_once('.').unwrap_or((&written, ""));
    let mut integer_digits = digits_of(integer_text);
    let has_one_digit = integer_digits.len() == 1;
    if pads_start && has_one_digit {
        integer_digits.insert(0, 0);
    }
    let count = integer_digits.len();
    let mut places = Places {
        is_negative: value < 0.0,
        ..Places::default()
    };
    for (index, digit) in integer_digits.into_iter().enumerate() {
        let place = count - index;
        let key = format!("pos-{place}");
        places.integer.push(Place { key, digit });
    }
    for (index, digit) in digits_of(decimal_text).into_iter().enumerate() {
        let key = format!("decimal-{index}");
        places.decimal.push(Place { key, digit });
    }
    places
}

fn layout_of(places: &Places) -> String {
    let mut keys = Vec::new();
    if places.is_negative {
        keys.push("-");
    }
    for place in &places.integer {
        keys.push(&place.key);
    }
    for place in &places.decimal {
        keys.push(&place.key);
    }
    keys.join(" ")
}

/// How many digits below the window a figure stands. It is above it when the number is negative.
fn cells_below(figure: u8, turned: f64) -> f64 {
    let distance = 10.0 + f64::from(figure) - turned % 10.0;
    let offset = distance % 10.0;
    if offset > 5.0 {
        return offset - 10.0;
    }
    offset
}

pub struct SlidingNumber {
    key: Key,
    value: f64,
    pad_start: bool,
    decimal_separator: SharedString,
}

component!(SlidingNumber);
ndekoui_gpui::default_new!(SlidingNumber);

impl SlidingNumber {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0.0,
            pad_start: false,
            decimal_separator: SharedString::from("."),
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn pad_start(mut self, pad_start: bool) -> Self {
        self.pad_start = pad_start;
        self
    }

    pub fn decimal_separator(mut self, decimal_separator: impl Into<SharedString>) -> Self {
        self.decimal_separator = decimal_separator.into();
        self
    }
}

impl RenderOnce for SlidingNumber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let places = places_of(self.value, self.pad_start);
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&places);
        slide.follow(&layout, &SLIDE, should_reduce_motion);
        let has_decimals = !places.decimal.is_empty();
        let digit_of = |place: Place| Digit {
            key: Key::here().named(SharedString::from(place.key.clone())),
            digit: place.digit,
            slide_item: slide.item(place.key),
        };
        let integer: Vec<Digit> = places.integer.into_iter().map(digit_of).collect();
        let decimal: Vec<Digit> = places.decimal.into_iter().map(digit_of).collect();
        div()
            .flex()
            .items_center()
            .when(places.is_negative, |row| row.child("-"))
            .children(integer)
            .when(has_decimals, |row| row.child(self.decimal_separator))
            .children(decimal)
    }
}

struct Digit {
    key: Key,
    digit: u8,
    slide_item: SlideItem,
}

component!(Digit);

impl RenderOnce for Digit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let target = f64::from(self.digit);
        let turned = use_spring_value(window, cx, target, SPRING, should_reduce_motion);
        let turned = turned.get();
        let mut figures = Vec::new();
        for figure in FIGURES {
            let below = cells_below(figure, turned);
            let is_seen = below.abs() < 1.0;
            if !is_seen {
                continue;
            }
            let figure = div()
                .absolute()
                .left_0()
                .right_0()
                .top(relative(below as f32))
                .text_center()
                .child(figure.to_string());
            figures.push(figure);
        }
        let look = Look::new()
            .relative()
            .overflow_y_hidden()
            .line_height(relative(1.0))
            .tabular();
        div()
            .look(look)
            .child(div().invisible().child("0"))
            .children(figures)
            .carried(self.slide_item)
    }
}
