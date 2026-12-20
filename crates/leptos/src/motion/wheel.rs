use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::motion::{
    CELL_COUNT, DigitWheel, NumberTrend, WheelMove, translate_of_cell, wrap_into_strip,
};
use web_sys::{DomMatrixReadOnly, Element, Event, HtmlElement};

use super::timeline::transitions_on;

const TRANSFORM: &str = "transform";
const TRANSITION: &str = "transition";
const NO_TRANSITION: &str = "none";
const SLIDE_PROPERTIES: [&str; 1] = [TRANSFORM];
const SLIDE_EPSILON: f64 = 0.001;

#[derive(Clone, Copy)]
pub struct DigitStrip {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
    wheel: StoredValue<DigitWheel>,
    resting_style: StoredValue<String>,
    slide_count: StoredValue<u64>,
}

struct StartedSlide {
    number: u64,
    from: f64,
    to: f64,
}

impl DigitStrip {
    pub fn node(&self) -> DigitStripNode {
        DigitStripNode {
            element: self.element,
        }
    }

    pub fn resting_style(&self) -> String {
        self.resting_style.get_value()
    }

    pub fn settle(&self, event: &Event) {
        let target = event.target();
        let current = event.current_target();
        let is_own_roll = target == current;
        if !is_own_roll {
            return;
        }
        let Some(element) = self.element.get_untracked() else {
            return;
        };
        let home = self.wheel.try_update_value(|wheel| wheel.settle());
        let Some(home) = home.flatten() else {
            return;
        };
        let cell = f64::from(home);
        place_strip(&element, cell);
    }

    fn roll(self, element: &HtmlElement, digit: u8, trend: NumberTrend, reduce: bool) {
        let rolled = self
            .wheel
            .try_update_value(|wheel| wheel.roll(digit, trend, reduce));
        let Some(wheel_move) = rolled else {
            return;
        };
        match wheel_move {
            WheelMove::Stay => {}
            WheelMove::Place { cell } => {
                let cell = f64::from(cell);
                place_strip(element, cell);
            }
            WheelMove::Slide { cell } => {
                let cell = f64::from(cell);
                self.slide(element, cell);
            }
            WheelMove::Wrap { shift, cell } => {
                let visual = visual_cell_of(element);
                let shifted = visual + f64::from(shift);
                let wrapped = wrap_into_strip(shifted);
                place_strip(element, wrapped);
                let cell = f64::from(cell);
                self.slide(element, cell);
            }
        }
    }

    fn slide(self, element: &HtmlElement, cell: f64) {
        let from = visual_cell_of(element);
        slide_strip(element, cell);
        let Some(number) = self.next_slide_number() else {
            return;
        };
        let started = StartedSlide {
            number,
            from,
            to: cell,
        };
        let checked = element.clone();
        request_animation_frame(move || self.restart_if_dropped(&checked, started));
    }

    fn next_slide_number(self) -> Option<u64> {
        self.slide_count.try_update_value(|count| {
            *count += 1;
            *count
        })
    }

    fn restart_if_dropped(self, element: &HtmlElement, started: StartedSlide) {
        let latest = self.slide_count.try_get_value();
        let is_latest = latest == Some(started.number);
        let is_on_page = element.is_connected();
        let gap = started.to - started.from;
        let shows_a_slide = gap.abs() > SLIDE_EPSILON;
        let needs_check = is_latest && is_on_page && shows_a_slide;
        if !needs_check {
            return;
        }
        let running = transitions_on(element, &SLIDE_PROPERTIES);
        let is_sliding = !running.is_empty();
        if is_sliding {
            return;
        }
        place_strip(element, started.from);
        slide_strip(element, started.to);
    }
}

#[derive(Clone, Copy)]
pub struct DigitStripNode {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for DigitStripNode {
    fn load(self, element: &Element) {
        let html = element.dyn_ref::<HtmlElement>();
        let loaded = html.cloned();
        self.element.set(loaded);
    }
}

pub fn use_digit_wheel(
    digit: impl Into<Signal<u8>>,
    trend: impl Into<Signal<NumberTrend>>,
    should_reduce_motion: impl Into<Signal<bool>>,
) -> DigitStrip {
    let digit = digit.into();
    let trend = trend.into();
    let should_reduce_motion = should_reduce_motion.into();
    let first_digit = digit.get_untracked();
    let first_wheel = DigitWheel::new(first_digit);
    let wheel = StoredValue::new(first_wheel);
    let resting_transform = DigitWheel::resting_transform(first_digit);
    let style = format!("{TRANSFORM}:{resting_transform}");
    let resting_style = StoredValue::new(style);
    let element = RwSignal::new_local(None);
    let slide_count = StoredValue::new(0);
    let strip = DigitStrip {
        element,
        wheel,
        resting_style,
        slide_count,
    };
    Effect::new(move |_| {
        let current_digit = digit.get();
        let current_trend = trend.get();
        let reduce = should_reduce_motion.get();
        let Some(element) = element.get() else {
            return;
        };
        strip.roll(&element, current_digit, current_trend, reduce);
    });
    strip
}

fn place_strip(element: &HtmlElement, cell: f64) {
    let style = element.style();
    let transform = translate_of_cell(cell);
    let _ = style.set_property(TRANSITION, NO_TRANSITION);
    let _ = style.set_property(TRANSFORM, &transform);
    let _ = element.get_bounding_client_rect();
    let _ = style.remove_property(TRANSITION);
}

fn slide_strip(element: &HtmlElement, cell: f64) {
    let style = element.style();
    let transform = translate_of_cell(cell);
    let _ = style.set_property(TRANSFORM, &transform);
}

fn visual_cell_of(element: &HtmlElement) -> f64 {
    let strip_height = f64::from(element.offset_height());
    let cell_count = f64::from(CELL_COUNT);
    let cell_height = strip_height / cell_count;
    let is_flat = cell_height == 0.0;
    if is_flat {
        return 0.0;
    }
    let computed = window().get_computed_style(element);
    let Ok(Some(computed)) = computed else {
        return 0.0;
    };
    let transform = computed.get_property_value(TRANSFORM);
    let transform = transform.unwrap_or_default();
    let matrix = DomMatrixReadOnly::new_with_str(&transform);
    let Ok(matrix) = matrix else {
        return 0.0;
    };
    let moved = matrix.m42();
    -moved / cell_height
}
