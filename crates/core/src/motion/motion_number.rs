use crate::js::js_number;
use crate::number_format::{NumberPart, NumberPartKind};

use super::word_roll::is_same_number;

const DIGIT_COUNT: i32 = 10;
const WHEEL_COPIES: i32 = 3;
pub const CELL_COUNT: i32 = DIGIT_COUNT * WHEEL_COPIES;
const LAST_CELL: i32 = CELL_COUNT - 1;
const CELL_PERCENT: f64 = 100.0 / CELL_COUNT as f64;
const DIGIT_GLYPHS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
const LINE_BREAK: char = '\n';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberSlot {
    pub key: String,
    pub content: NumberSlotContent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumberSlotContent {
    Digit { digit: u8, glyph: char },
    Symbol(String),
}

pub fn number_slots(parts: &[NumberPart]) -> Vec<NumberSlot> {
    let mut slots = Vec::new();
    let mut seen_kinds = Vec::new();
    let mut integer_place = integer_digit_count(parts);
    let mut fraction_place = 0;
    for part in parts {
        match part.kind {
            NumberPartKind::Integer => {
                for character in part.value.chars() {
                    integer_place -= 1;
                    let key = format!("integer-{integer_place}");
                    let slot = slot_of_character(key, character);
                    slots.push(slot);
                }
            }
            NumberPartKind::Fraction => {
                for character in part.value.chars() {
                    let key = format!("fraction-{fraction_place}");
                    let slot = slot_of_character(key, character);
                    slots.push(slot);
                    fraction_place += 1;
                }
            }
            NumberPartKind::Group => {
                let key = format!("group-{integer_place}");
                let slot = symbol_slot(key, &part.value);
                slots.push(slot);
            }
            kind => {
                let occurrence = occurrence_of(&seen_kinds, kind);
                seen_kinds.push(kind);
                let name = kind.name();
                let key = format!("{name}-{occurrence}");
                let slot = symbol_slot(key, &part.value);
                slots.push(slot);
            }
        }
    }
    slots
}

pub fn number_structure(
    slots: &[NumberSlot],
    prefix: Option<&str>,
    suffix: Option<&str>,
) -> String {
    let has_prefix = is_drawn(prefix);
    let has_suffix = is_drawn(suffix);
    let mut keys = Vec::new();
    for slot in slots {
        let key = slot.key.as_str();
        keys.push(key);
    }
    let joined = keys.join(" ");
    format!("{has_prefix} {joined} {has_suffix}")
}

pub fn is_drawn(text: Option<&str>) -> bool {
    let Some(text) = text else {
        return false;
    };
    !text.is_empty()
}

pub fn strip_text() -> String {
    let mut text = String::new();
    for cell in 0..CELL_COUNT {
        let is_first = cell == 0;
        if !is_first {
            text.push(LINE_BREAK);
        }
        let digit = cell % DIGIT_COUNT;
        let index = digit as usize;
        let glyph = DIGIT_GLYPHS[index];
        text.push(glyph);
    }
    text
}

pub fn translate_of_cell(cell: f64) -> String {
    let percent = cell * CELL_PERCENT;
    let written = js_number(percent);
    format!("translateY(-{written}%)")
}

pub fn wrap_into_strip(cell: f64) -> f64 {
    let is_finite = cell.is_finite();
    if !is_finite {
        return cell;
    }
    let wheel = f64::from(DIGIT_COUNT);
    let last_cell = f64::from(LAST_CELL);
    let mut wrapped = cell;
    while wrapped < 0.0 {
        wrapped += wheel;
    }
    while wrapped > last_cell {
        wrapped -= wheel;
    }
    wrapped
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumberTrend {
    #[default]
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberTrendState {
    previous: f64,
    trend: NumberTrend,
}

impl NumberTrendState {
    pub fn first(value: f64) -> Self {
        Self {
            previous: value,
            trend: NumberTrend::Up,
        }
    }

    pub fn follow(&mut self, value: f64) {
        let is_same = is_same_number(value, self.previous);
        if is_same {
            return;
        }
        let trend = trend_between(self.previous, value);
        self.trend = trend;
        self.previous = value;
    }

    pub fn trend(&self) -> NumberTrend {
        self.trend
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelMove {
    Stay,
    Place { cell: i32 },
    Slide { cell: i32 },
    Wrap { shift: i32, cell: i32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigitWheel {
    target: i32,
}

impl DigitWheel {
    pub fn new(digit: u8) -> Self {
        let target = home_cell_of(digit);
        Self { target }
    }

    pub fn resting_transform(digit: u8) -> String {
        let home = home_cell_of(digit);
        let cell = f64::from(home);
        translate_of_cell(cell)
    }

    pub fn roll(&mut self, digit: u8, trend: NumberTrend, should_reduce_motion: bool) -> WheelMove {
        let resting_digit = wrap_digit(self.target);
        let is_resting = resting_digit == digit;
        if is_resting {
            return WheelMove::Stay;
        }
        let home = home_cell_of(digit);
        if should_reduce_motion {
            self.target = home;
            return WheelMove::Place { cell: home };
        }
        let steps = steps_between(resting_digit, digit, trend);
        let next = self.target + steps;
        let is_before_strip = next < 0;
        let is_after_strip = next > LAST_CELL;
        let is_past_strip = is_before_strip || is_after_strip;
        if is_past_strip {
            let shift = home - next;
            self.target = home;
            return WheelMove::Wrap { shift, cell: home };
        }
        self.target = next;
        WheelMove::Slide { cell: next }
    }

    pub fn settle(&mut self) -> Option<i32> {
        let resting_digit = wrap_digit(self.target);
        let home = home_cell_of(resting_digit);
        let is_home = home == self.target;
        if is_home {
            return None;
        }
        self.target = home;
        Some(home)
    }
}

fn integer_digit_count(parts: &[NumberPart]) -> usize {
    let mut count = 0;
    for part in parts {
        let is_integer = part.kind == NumberPartKind::Integer;
        if !is_integer {
            continue;
        }
        let characters = part.value.chars();
        count += characters.count();
    }
    count
}

fn occurrence_of(seen_kinds: &[NumberPartKind], kind: NumberPartKind) -> usize {
    let same_kinds = seen_kinds.iter().filter(|seen| **seen == kind);
    same_kinds.count()
}

fn slot_of_character(key: String, character: char) -> NumberSlot {
    let digit = DIGIT_GLYPHS.iter().position(|glyph| *glyph == character);
    let Some(digit) = digit else {
        let text = character.to_string();
        let content = NumberSlotContent::Symbol(text);
        return NumberSlot { key, content };
    };
    let digit = digit as u8;
    let content = NumberSlotContent::Digit {
        digit,
        glyph: character,
    };
    NumberSlot { key, content }
}

fn symbol_slot(key: String, text: &str) -> NumberSlot {
    let owned = text.to_string();
    let content = NumberSlotContent::Symbol(owned);
    NumberSlot { key, content }
}

fn wrap_digit(position: i32) -> u8 {
    let wrapped = position.rem_euclid(DIGIT_COUNT);
    wrapped as u8
}

fn home_cell_of(digit: u8) -> i32 {
    let offset = i32::from(digit);
    DIGIT_COUNT + offset
}

fn steps_between(from: u8, to: u8, trend: NumberTrend) -> i32 {
    let from = i32::from(from);
    let to = i32::from(to);
    if trend == NumberTrend::Up {
        let distance = to - from;
        let steps = wrap_digit(distance);
        return i32::from(steps);
    }
    let distance = from - to;
    let steps_down = wrap_digit(distance);
    -i32::from(steps_down)
}

fn trend_between(previous: f64, next: f64) -> NumberTrend {
    let falls = next < previous;
    if falls {
        return NumberTrend::Down;
    }
    NumberTrend::Up
}
