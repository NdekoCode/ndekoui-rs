use dioxus::prelude::*;
use ndekoui_dioxus::motion::{SpringOptions, Transition, use_layout_slide, use_spring_value};
use ndekoui_dioxus::use_prefers_reduced_motion;

const SPRING: SpringOptions = SpringOptions::physical(280.0, 18.0, 0.3);

/// How a digit slides to its new place when the number gains or loses one.
const SLIDE: Transition = Transition::Spring(SPRING);

const DIGIT_CLASS: &str =
    "relative inline-block w-[1ch] overflow-x-visible overflow-y-clip leading-none tabular-nums";

/// Until the page has mounted, the digits wait out of sight, as ndekoui's
/// do until they know their height.
const WAITING_CLASS: &str = "invisible absolute";

const FIGURE_CLASS: &str = "absolute inset-0 flex items-center justify-center";

const FIGURES: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

/// A digit of the number: its key keeps its wheel from one value to the
/// next.
#[derive(Clone, Debug, PartialEq)]
struct Place {
    key: String,
    digit: u8,
}

/// The digits before and after the point, and the sign.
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

/// The digits of the number as JavaScript prints it: a digit before the
/// point is known by its place from the right, one after it by its place
/// from the point.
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

/// What decides where each digit stands: the sign and the digits' keys.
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

/// How far a figure stands from the middle of the wheel, in percent of its
/// height. The wheel has no end: a figure comes back on the other side once
/// it is more than half a turn away.
fn offset_of(figure: u8, turned: f64) -> f64 {
    let distance = 10.0 + f64::from(figure) - turned % 10.0;
    let offset = distance % 10.0;
    if offset > 5.0 {
        return (offset - 10.0) * 100.0;
    }
    offset * 100.0
}

fn figure_class_of(has_mounted: bool) -> &'static str {
    if has_mounted {
        return FIGURE_CLASS;
    }
    WAITING_CLASS
}

fn figure_style_of(figure: u8, turned: f64, has_mounted: bool) -> Option<String> {
    if !has_mounted {
        return None;
    }
    let offset = offset_of(figure, turned);
    Some(format!("transform:translateY({offset}%)"))
}

/// A number whose digits turn to each new value, each on a wheel of its own
/// with a spring. When it gains or loses a digit, the others slide to their
/// new places. Under reduced motion the digits change at once.
#[component]
pub fn SlidingNumber(
    /// The number to show.
    value: f64,
    /// Writes a number under 10 with a zero before it.
    #[props(default)]
    pad_start: bool,
    /// What separates the decimals.
    #[props(into, default = ".".to_string())]
    decimal_separator: String,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let places = places_of(value, pad_start);
    let slide = use_layout_slide();
    let layout = layout_of(&places);
    slide.follow(&layout, &SLIDE, should_reduce_motion());
    let has_decimals = !places.decimal.is_empty();

    rsx! {
        div {
            class: "flex items-center",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            if places.is_negative {
                "-"
            }
            for place in places.integer {
                Digit { key: "{place.key}", digit: place.digit }
            }
            if has_decimals {
                span { "{decimal_separator}" }
                for place in places.decimal {
                    Digit { key: "{place.key}", digit: place.digit }
                }
            }
        }
    }
}

/// One digit on its wheel. The hidden zero gives it its size.
#[component]
fn Digit(digit: u8) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let turned = use_spring_value(f64::from(digit), SPRING, reduce);
    let mut has_mounted = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || has_mounted.set(true));

    rsx! {
        div { class: DIGIT_CLASS,
            div { class: "invisible", "0" }
            for figure in FIGURES {
                span {
                    key: "{figure}",
                    class: figure_class_of(has_mounted()),
                    style: figure_style_of(figure, turned(), has_mounted()),
                    "{figure}"
                }
            }
        }
    }
}
