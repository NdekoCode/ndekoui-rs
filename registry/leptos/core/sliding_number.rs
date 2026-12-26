use leptos::prelude::*;
use ndekoui_leptos::motion::{SpringOptions, Transition, use_layout_slide, use_spring_value};
use ndekoui_leptos::use_prefers_reduced_motion;

const SPRING: SpringOptions = SpringOptions::physical(280.0, 18.0, 0.3);

const SLIDE: Transition = Transition::Spring(SPRING);

const DIGIT_CLASS: &str =
    "relative inline-block w-[1ch] overflow-x-visible overflow-y-clip leading-none tabular-nums";

const WAITING_CLASS: &str = "invisible absolute";

const FIGURE_CLASS: &str = "absolute inset-0 flex items-center justify-center";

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

fn key_of(place: &Place) -> String {
    place.key.clone()
}

fn digit_at(places: &[Place], key: &str) -> Option<u8> {
    let place = places.iter().find(|place| place.key == key);
    place.map(|place| place.digit)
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

#[component]
pub fn SlidingNumber(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional)] pad_start: bool,
    #[prop(into, default = ".".to_string())] decimal_separator: String,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first_places = places_of(value.get_untracked(), pad_start);
    let places = RwSignal::new(first_places);
    let slide = use_layout_slide();
    Effect::new(move |_| {
        let next = places_of(value.get(), pad_start);
        let last_layout = places.with_untracked(layout_of);
        let moves_digits = layout_of(&next) != last_layout;
        if moves_digits {
            let reduce = should_reduce_motion.get_untracked();
            slide.slide_on_change(SLIDE, reduce);
        }
        places.set(next);
    });
    let integer = Signal::derive(move || places.with(|places| places.integer.clone()));
    let decimal = Signal::derive(move || places.with(|places| places.decimal.clone()));
    let minus = move || {
        let is_negative = places.with(|places| places.is_negative);
        is_negative.then_some("-")
    };
    let has_decimals = Memo::new(move |_| places.with(|places| !places.decimal.is_empty()));

    view! {
        <div class="flex items-center" node_ref=slide.node()>
            {minus}
            <Digits places=integer />
            <Show when=move || has_decimals.get()>
                <span>{decimal_separator.clone()}</span>
                <Digits places=decimal />
            </Show>
        </div>
    }
}

#[component]
fn Digits(places: Signal<Vec<Place>>) -> impl IntoView {
    view! {
        <For each=move || places.get() key=key_of let:place>
            <Digit place=place places=places />
        </For>
    }
}

#[component]
fn Digit(place: Place, places: Signal<Vec<Place>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let digit = Memo::new(move |last: Option<&f64>| {
        let current = places.with(|places| digit_at(places, &place.key));
        let kept = last.copied().unwrap_or(f64::from(place.digit));
        current.map_or(kept, f64::from)
    });
    let turned = use_spring_value(digit.into(), SPRING, should_reduce_motion);
    let has_mounted = RwSignal::new(false);
    Effect::new(move |_| has_mounted.set(true));
    let mut figures = Vec::new();
    for figure in FIGURES {
        let style = move || {
            if !has_mounted.get() {
                return None;
            }
            let offset = offset_of(figure, turned.get());
            Some(format!("transform:translateY({offset}%)"))
        };
        figures.push(view! {
            <span class=move || figure_class_of(has_mounted.get()) style=style>
                {figure}
            </span>
        });
    }

    view! {
        <div class=DIGIT_CLASS>
            <div class="invisible">"0"</div>
            {figures}
        </div>
    }
}
