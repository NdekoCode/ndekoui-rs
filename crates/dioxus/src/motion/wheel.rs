//! The digit wheel of a motion number for Dioxus: a strip of three copies
//! of the ten digits that the browser slides with its own transition, moved
//! as `DigitWheel` in `ndekoui-core` says. A value that changes many times a
//! second costs no script between two changes.
//!
//! ```ignore
//! let wheel = use_digit_wheel(digit, trend, should_reduce_motion);
//! rsx! {
//!     span {
//!         class: "absolute inset-x-0 top-0 ... transition-transform",
//!         style: wheel.resting_style(),
//!         "data-ndekoui-wheel": wheel.mark(),
//!         onmounted: move |event| wheel.on_mounted(event),
//!         ontransitionend: move |_| wheel.settle(),
//!         "{strip}"
//!     }
//! }
//! ```
//!
//! Scripts move the strip, since Dioxus desktop and mobile run Rust outside
//! the webview. The strip carries its `data-ndekoui-wheel` mark once it has
//! mounted, so the scripts find it and the server render has none. The
//! strip holds only text, so each of its `transitionend` events is its own.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::{DigitWheel, NumberTrend, WheelMove, translate_of_cell};

/// Where a script takes the mark of the strip it moves.
const MARK_SLOT: &str = "__MARK__";
/// Where a script takes the transform it writes.
const TRANSFORM_SLOT: &str = "__TRANSFORM__";
/// Where the wrap script takes how many cells it jumps.
const SHIFT_SLOT: &str = "__SHIFT__";

/// Moves the strip to `__TRANSFORM__` without its transition. Reading the
/// layout makes the browser take the jump before the transition comes back.
const PLACE: &str = r#"
const strip = document.querySelector(`[data-ndekoui-wheel="__MARK__"]`);
if (!strip) {
  return;
}
strip.style.transition = "none";
strip.style.transform = "__TRANSFORM__";
strip.getBoundingClientRect();
strip.style.transition = "";
"#;

/// Slides the strip to `__TRANSFORM__` with its transition.
const SLIDE: &str = r#"
const strip = document.querySelector(`[data-ndekoui-wheel="__MARK__"]`);
if (!strip) {
  return;
}
strip.style.transform = "__TRANSFORM__";
"#;

/// Jumps the strip `__SHIFT__` cells from where it is drawn, moved by whole
/// copies of the digits until it lies on the strip, as `wrap_into_strip`
/// and `translate_of_cell` in `ndekoui-core` do, then slides it to
/// `__TRANSFORM__`.
const WRAP: &str = r#"
const strip = document.querySelector(`[data-ndekoui-wheel="__MARK__"]`);
if (!strip) {
  return;
}
const digitCount = 10;
const cellCount = 30;
const lastCell = cellCount - 1;
const cellHeight = strip.offsetHeight / cellCount;
let visual = 0;
if (cellHeight !== 0) {
  const computed = getComputedStyle(strip);
  const matrix = new DOMMatrixReadOnly(computed.transform);
  visual = -matrix.m42 / cellHeight;
}
let cell = visual + __SHIFT__;
while (cell < 0) {
  cell += digitCount;
}
while (cell > lastCell) {
  cell -= digitCount;
}
const percent = cell * (100 / cellCount);
strip.style.transition = "none";
strip.style.transform = `translateY(-${percent}%)`;
strip.getBoundingClientRect();
strip.style.transition = "";
strip.style.transform = "__TRANSFORM__";
"#;

/// The number of the next strip.
static NEXT_WHEEL: AtomicU64 = AtomicU64::new(0);

/// The strip of a digit's wheel: write `style: wheel.resting_style()` and
/// `"data-ndekoui-wheel": wheel.mark()` on its element, and hand its
/// `onmounted` event to `on_mounted` and its `ontransitionend` to `settle`.
#[derive(Clone, Copy, PartialEq)]
pub struct DigitStrip {
    number: u64,
    is_mounted: Signal<bool>,
    wheel: CopyValue<DigitWheel>,
    resting_style: CopyValue<String>,
}

impl DigitStrip {
    /// The strip's inline style on its first render, which the render
    /// keeps: the transform that shows its first digit.
    pub fn resting_style(&self) -> String {
        let style = self.resting_style.read();
        style.clone()
    }

    /// The value of the strip's `data-ndekoui-wheel` attribute. It comes
    /// once the strip has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        let value = number.to_string();
        Some(value)
    }

    /// Give it the strip's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// Give it the strip's `ontransitionend` event. Once its slide ends on
    /// another copy of the digits, the strip jumps back to the middle one,
    /// which looks the same.
    pub fn settle(&self) {
        let mut wheel = self.wheel;
        let home = wheel.write().settle();
        let Some(home) = home else {
            return;
        };
        let cell = f64::from(home);
        self.run(PLACE, cell, 0);
    }

    fn roll(self, digit: u8, trend: NumberTrend, should_reduce_motion: bool) {
        let mut wheel = self.wheel;
        let wheel_move = wheel.write().roll(digit, trend, should_reduce_motion);
        match wheel_move {
            WheelMove::Stay => {}
            WheelMove::Place { cell } => {
                let cell = f64::from(cell);
                self.run(PLACE, cell, 0);
            }
            WheelMove::Slide { cell } => {
                let cell = f64::from(cell);
                self.run(SLIDE, cell, 0);
            }
            WheelMove::Wrap { shift, cell } => {
                let cell = f64::from(cell);
                self.run(WRAP, cell, shift);
            }
        }
    }

    /// Runs `script` on the strip, with the transform of `cell` and the
    /// wrap's `shift`.
    fn run(self, script: &str, cell: f64, shift: i32) {
        let number = self.number;
        let mark = number.to_string();
        let transform = translate_of_cell(cell);
        let shift = shift.to_string();
        let script = script.replace(MARK_SLOT, &mark);
        let script = script.replace(TRANSFORM_SLOT, &transform);
        let script = script.replace(SHIFT_SLOT, &shift);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }
}

/// Turns the wheel of a digit: each time `digit` changes, the strip slides
/// to it the way `trend` says, or jumps to it under reduced motion.
pub fn use_digit_wheel(digit: u8, trend: NumberTrend, should_reduce_motion: bool) -> DigitStrip {
    let number = use_hook(next_wheel_number);
    let is_mounted = use_signal(|| false);
    let wheel = use_hook(|| CopyValue::new(DigitWheel::new(digit)));
    let resting_style = use_hook(|| CopyValue::new(resting_style_of(digit)));
    let strip = DigitStrip {
        number,
        is_mounted,
        wheel,
        resting_style,
    };
    let dependencies = (&digit, &trend, &should_reduce_motion);
    let follow = use_reactive(dependencies, move |(digit, trend, reduce)| {
        strip.roll(digit, trend, reduce);
    });
    // Effects run once the page has the render, and never on the server.
    use_effect(follow);
    strip
}

/// The strip's style on its first render: `transform:translateY(-…%)`.
fn resting_style_of(digit: u8) -> String {
    let transform = DigitWheel::resting_transform(digit);
    format!("transform:{transform}")
}

fn next_wheel_number() -> u64 {
    NEXT_WHEEL.fetch_add(1, Ordering::Relaxed)
}
