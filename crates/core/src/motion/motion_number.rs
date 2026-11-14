//! A motion number as data, as ndekoui's `MotionNumber` plans it. The
//! slots of a formatted number are keyed so that a digit keeps its slot from
//! one value to the next: 99 to 100 keeps the two digits and adds one on the
//! left. Each digit turns on a wheel, a strip of three copies of the ten
//! digits that the browser slides with its transition. `DigitWheel` says
//! where the strip goes for each new digit, and where it jumps back once it
//! has stopped.

use crate::number_format::{NumberPart, NumberPartKind};

use super::transition::js_number;
use super::word_roll::is_same_number;

/// How many digits a wheel holds.
const DIGIT_COUNT: i32 = 10;
/// How many copies of the wheel a strip holds. The middle one is home.
const WHEEL_COPIES: i32 = 3;
/// How many cells a strip holds, one digit each.
pub const CELL_COUNT: i32 = DIGIT_COUNT * WHEEL_COPIES;
/// The strip's last cell.
const LAST_CELL: i32 = CELL_COUNT - 1;
/// How tall a cell is, in percent of the strip.
const CELL_PERCENT: f64 = 100.0 / CELL_COUNT as f64;
/// The digits the catalogue's locales write.
const DIGIT_GLYPHS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
/// What separates the lines of a strip.
const LINE_BREAK: char = '\n';

/// One place of a motion number: a digit on its wheel, or any other
/// character or part, drawn as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberSlot {
    /// What keeps the slot's element from one value to the next.
    /// `integer-0` is the units digit and `fraction-0` the first digit
    /// after the point. `group-3` is the separator before the hundreds, and
    /// any other part is keyed by its type and occurrence, as `currency-0`.
    pub key: String,
    pub content: NumberSlotContent,
}

/// What a slot draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumberSlotContent {
    /// A digit from 0 to 9, and the character that writes it.
    Digit { digit: u8, glyph: char },
    /// Any other character or part.
    Symbol(String),
}

/// The slots of a number written as `parts`. Integer digits are keyed by
/// their place from the right, fraction digits by their place from the
/// point, a group separator by the place of the digit before it, and any
/// other part by its type and how many of that type came before it.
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

/// The layout of a number with its prefix and suffix, as `structureOf`
/// writes it: it changes only when a slot appears or leaves, which is when
/// the slots slide to their new places.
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

/// Whether a prefix or a suffix is drawn: when it holds some text.
pub fn is_drawn(text: Option<&str>) -> bool {
    let Some(text) = text else {
        return false;
    };
    !text.is_empty()
}

/// The text of a strip: three copies of the ten digits, one per line, so a
/// digit costs two elements whatever its value.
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

/// The transform that shows `cell` of a strip, as JavaScript writes it:
/// `translateY(-36.66666666666667%)`. A cell may be fractional, where a
/// strip is caught in the middle of a slide.
pub fn translate_of_cell(cell: f64) -> String {
    let percent = cell * CELL_PERCENT;
    let written = js_number(percent);
    format!("translateY(-{written}%)")
}

/// A cell moved by whole wheels until it lies on the strip. The three
/// wheels are the same, so the move does not show.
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

/// The way a motion number's value last moved, which sets the way its
/// digits roll: up when it grew or on the first value, down when it fell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumberTrend {
    #[default]
    Up,
    Down,
}

/// What a motion number keeps from one value to the next: the last value
/// and the way it moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberTrendState {
    previous: f64,
    trend: NumberTrend,
}

impl NumberTrendState {
    /// The state of a number's first value: its digits roll up until the
    /// value moves.
    pub fn first(value: f64) -> Self {
        Self {
            previous: value,
            trend: NumberTrend::Up,
        }
    }

    /// Follows a new value, as the component does while it renders: when
    /// it differs from the last one, as `Object.is` compares them, the way
    /// it moved becomes the trend.
    pub fn follow(&mut self, value: f64) {
        let is_same = is_same_number(value, self.previous);
        if is_same {
            return;
        }
        let trend = trend_between(self.previous, value);
        self.trend = trend;
        self.previous = value;
    }

    /// The way the digits roll.
    pub fn trend(&self) -> NumberTrend {
        self.trend
    }
}

/// How a strip moves to show a new digit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelMove {
    /// The strip already shows the digit.
    Stay,
    /// The strip jumps to `cell` at once, without its transition: write
    /// `transition: none`, the transform, read the layout, then clear the
    /// transition.
    Place { cell: i32 },
    /// The strip slides to `cell` with its transition: write the
    /// transform.
    Slide { cell: i32 },
    /// The roll would leave the strip. The strip first jumps `shift` cells
    /// from where it is drawn, wrapped into the strip by `wrap_into_strip`,
    /// as `Place` does, then slides to `cell`.
    Wrap { shift: i32, cell: i32 },
}

/// A digit's wheel: the cell its strip rests on, or slides to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigitWheel {
    target: i32,
}

impl DigitWheel {
    /// A wheel that rests on `digit`, in the middle copy of the strip.
    pub fn new(digit: u8) -> Self {
        let target = home_cell_of(digit);
        Self { target }
    }

    /// The strip's transform where it rests on `digit`: what its first
    /// render draws, and keeps.
    pub fn resting_transform(digit: u8) -> String {
        let home = home_cell_of(digit);
        let cell = f64::from(home);
        translate_of_cell(cell)
    }

    /// Moves the wheel to `digit`, the way `trend` says: up takes the
    /// digits after the current one, down the ones before it. Under reduced
    /// motion the strip jumps to the digit.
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

    /// Once the strip's own slide ends: the cell of the middle copy it
    /// jumps back to, as `Place` does, when it stopped on another copy.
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

/// How many integer digits the parts write.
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

/// How many parts of `kind` came before.
fn occurrence_of(seen_kinds: &[NumberPartKind], kind: NumberPartKind) -> usize {
    let same_kinds = seen_kinds.iter().filter(|seen| **seen == kind);
    same_kinds.count()
}

/// A digit slot when `character` writes a digit, else a symbol slot.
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

/// The digit a cell shows.
fn wrap_digit(position: i32) -> u8 {
    let wrapped = position.rem_euclid(DIGIT_COUNT);
    wrapped as u8
}

/// The cell of `digit` in the middle copy of the strip.
fn home_cell_of(digit: u8) -> i32 {
    let offset = i32::from(digit);
    DIGIT_COUNT + offset
}

/// How many cells a strip moves from `from` to `to`: forward when the
/// value rose, backward when it fell.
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

/// The way a value moved: down when it fell, up otherwise.
fn trend_between(previous: f64, next: f64) -> NumberTrend {
    let falls = next < previous;
    if falls {
        return NumberTrend::Down;
    }
    NumberTrend::Up
}
