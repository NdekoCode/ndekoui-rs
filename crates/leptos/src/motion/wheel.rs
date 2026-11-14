//! The digit wheel of a motion number for Leptos: a strip of three copies
//! of the ten digits that the browser slides with its own transition, moved
//! as `DigitWheel` in `ndekoui-core` says. A value that changes many times a
//! second costs no script between two changes.
//!
//! ```ignore
//! let wheel = use_digit_wheel(digit, trend, should_reduce_motion);
//! view! {
//!     <span
//!         node_ref=wheel.node()
//!         style=wheel.resting_style()
//!         on:transitionend=move |event| wheel.settle(&event)
//!         class="absolute inset-x-0 top-0 ... transition-transform"
//!     >
//!         {strip_text()}
//!     </span>
//! }
//! ```

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::motion::{
    CELL_COUNT, DigitWheel, NumberTrend, WheelMove, translate_of_cell, wrap_into_strip,
};
use web_sys::{DomMatrixReadOnly, Element, Event, HtmlElement};

const TRANSFORM: &str = "transform";
const TRANSITION: &str = "transition";
/// What turns the strip's transition off while it jumps.
const NO_TRANSITION: &str = "none";

/// The strip of a digit's wheel: hand `node()` to its element's
/// `node_ref`, `resting_style()` to its `style`, and its `transitionend`
/// events to `settle`.
#[derive(Clone, Copy)]
pub struct DigitStrip {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
    wheel: StoredValue<DigitWheel>,
    resting_style: StoredValue<String>,
}

impl DigitStrip {
    /// What the strip's `node_ref` takes.
    pub fn node(&self) -> DigitStripNode {
        DigitStripNode {
            element: self.element,
        }
    }

    /// The strip's inline style on its first render, which the render
    /// keeps: the transform that shows its first digit.
    pub fn resting_style(&self) -> String {
        self.resting_style.get_value()
    }

    /// Give it the strip's `transitionend` events. Once its own slide ends
    /// on another copy of the digits, the strip jumps back to the middle
    /// one, which looks the same.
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
                slide_strip(element, cell);
            }
            WheelMove::Wrap { shift, cell } => {
                let visual = visual_cell_of(element);
                let shifted = visual + f64::from(shift);
                let wrapped = wrap_into_strip(shifted);
                place_strip(element, wrapped);
                let cell = f64::from(cell);
                slide_strip(element, cell);
            }
        }
    }
}

/// What a strip's `node_ref` takes.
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

/// Turns the wheel of a digit: each time `digit` changes, the strip slides
/// to it the way `trend` says, or jumps to it under reduced motion.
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
    let strip = DigitStrip {
        element,
        wheel,
        resting_style,
    };
    // Effects run after mount, and never on the server.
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

/// Moves the strip to `cell` without its transition. The three copies of
/// the digits are the same, so a jump of whole copies does not show.
fn place_strip(element: &HtmlElement, cell: f64) {
    let style = element.style();
    let transform = translate_of_cell(cell);
    let _ = style.set_property(TRANSITION, NO_TRANSITION);
    let _ = style.set_property(TRANSFORM, &transform);
    // Reading the layout makes the browser take the jump before the
    // transition comes back.
    let _ = element.get_bounding_client_rect();
    let _ = style.remove_property(TRANSITION);
}

/// Slides the strip to `cell` with its transition.
fn slide_strip(element: &HtmlElement, cell: f64) {
    let style = element.style();
    let transform = translate_of_cell(cell);
    let _ = style.set_property(TRANSFORM, &transform);
}

/// Where the strip is drawn right now, in cells, read from its running
/// transition.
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
