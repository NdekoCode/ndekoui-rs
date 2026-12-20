use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::{DigitWheel, NumberTrend, WheelMove, translate_of_cell};

const MARK_SLOT: &str = "__MARK__";
const TRANSFORM_SLOT: &str = "__TRANSFORM__";
const SHIFT_SLOT: &str = "__SHIFT__";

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

const SLIDE: &str = r#"
const strip = document.querySelector(`[data-ndekoui-wheel="__MARK__"]`);
if (!strip) {
  return;
}
strip.style.transform = "__TRANSFORM__";
"#;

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

static NEXT_WHEEL: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct DigitStrip {
    number: u64,
    is_mounted: Signal<bool>,
    wheel: CopyValue<DigitWheel>,
    resting_style: CopyValue<String>,
}

impl DigitStrip {
    pub fn resting_style(&self) -> String {
        let style = self.resting_style.read();
        style.clone()
    }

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

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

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

    fn run(self, script: &str, cell: f64, shift: i32) {
        let number = self.number;
        let mark = number.to_string();
        let transform = translate_of_cell(cell);
        let shift = shift.to_string();
        let script = script.replace(MARK_SLOT, &mark);
        let script = script.replace(TRANSFORM_SLOT, &transform);
        let script = script.replace(SHIFT_SLOT, &shift);
        let _ = document::eval(&script);
    }
}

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
    use_effect(follow);
    strip
}

fn resting_style_of(digit: u8) -> String {
    let transform = DigitWheel::resting_transform(digit);
    format!("transform:{transform}")
}

fn next_wheel_number() -> u64 {
    NEXT_WHEEL.fetch_add(1, Ordering::Relaxed)
}
