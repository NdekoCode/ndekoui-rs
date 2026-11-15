//! The digit wheel of a motion number for Leptos: a strip of three copies
//! of the ten digits that the browser slides with its own transition, moved
//! as `DigitWheel` in `ndekoui-core` says. A value that changes many times a
//! second costs one short check at the frame after each change, and no
//! script while the strip slides.
//!
//! Leptos's `For` takes a row out of the page and puts it back when two or
//! more rows arrive before it in one change, as when a number gains several
//! digits at once. That drops the transition the same change asked of the
//! strip, so each slide is checked once, at the next frame, and started
//! again from where it began when it was dropped.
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

use super::timeline::transitions_on;

const TRANSFORM: &str = "transform";
const TRANSITION: &str = "transition";
/// What turns the strip's transition off while it jumps.
const NO_TRANSITION: &str = "none";
/// The properties the strip's slide moves.
const SLIDE_PROPERTIES: [&str; 1] = [TRANSFORM];
/// How far apart, in cells, two places of the strip must be to show a
/// slide.
const SLIDE_EPSILON: f64 = 0.001;

/// The strip of a digit's wheel: hand `node()` to its element's
/// `node_ref`, `resting_style()` to its `style`, and its `transitionend`
/// events to `settle`.
#[derive(Clone, Copy)]
pub struct DigitStrip {
    element: RwSignal<Option<HtmlElement>, LocalStorage>,
    wheel: StoredValue<DigitWheel>,
    resting_style: StoredValue<String>,
    /// How many slides the strip has started, so the check of a slide that
    /// a newer one replaced leaves the strip alone.
    slide_count: StoredValue<u64>,
}

/// A slide the strip started, as its check at the next frame reads it.
struct StartedSlide {
    number: u64,
    /// Where the strip was drawn when the slide began, in cells.
    from: f64,
    /// Where the slide takes it, in cells.
    to: f64,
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

    /// Slides the strip to `cell`, then checks the slide at the next frame.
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

    /// Starts the slide again from where it began when its transition was
    /// dropped. The browser starts it with this frame, as it starts a
    /// transition that nothing dropped. A slide that a newer one replaced,
    /// a strip that left the page and a slide that runs are left alone.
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
    let slide_count = StoredValue::new(0);
    let strip = DigitStrip {
        element,
        wheel,
        resting_style,
        slide_count,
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
