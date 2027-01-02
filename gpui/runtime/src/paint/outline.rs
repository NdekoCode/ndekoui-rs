//! The length of an svg outline, for the shapes whose dashes are counted with `pathLength`.

use std::f32::consts::{PI, TAU};

/// How many straight steps a curve is measured with.
const STEPS: u8 = 32;

type Spot = (f32, f32);

fn between(from: Spot, to: Spot) -> f32 {
    let across = to.0 - from.0;
    let down = to.1 - from.1;
    across.hypot(down)
}

fn moved(from: Spot, by: Spot) -> Spot {
    (from.0 + by.0, from.1 + by.1)
}

/// The end of `by` seen from the other side of `around`.
fn mirrored(spot: Spot, around: Spot) -> Spot {
    (2.0 * around.0 - spot.0, 2.0 * around.1 - spot.1)
}

fn walked(from: Spot, place: impl Fn(f32) -> Spot) -> f32 {
    let mut length = 0.0;
    let mut last = from;
    for step in 1..=STEPS {
        let share = f32::from(step) / f32::from(STEPS);
        let next = place(share);
        length += between(last, next);
        last = next;
    }
    length
}

fn cubic(from: Spot, first: Spot, second: Spot, to: Spot) -> f32 {
    walked(from, |share| {
        let left = 1.0 - share;
        let a = left * left * left;
        let b = 3.0 * left * left * share;
        let c = 3.0 * left * share * share;
        let d = share * share * share;
        let x = a * from.0 + b * first.0 + c * second.0 + d * to.0;
        let y = a * from.1 + b * first.1 + c * second.1 + d * to.1;
        (x, y)
    })
}

fn quadratic(from: Spot, pull: Spot, to: Spot) -> f32 {
    walked(from, |share| {
        let left = 1.0 - share;
        let a = left * left;
        let b = 2.0 * left * share;
        let c = share * share;
        let x = a * from.0 + b * pull.0 + c * to.0;
        let y = a * from.1 + b * pull.1 + c * to.1;
        (x, y)
    })
}

/// An arc from its two ends, as the svg text gives it. An oval one is measured as a round one of
/// its mean radius, without its tilt.
fn arc(from: Spot, to: Spot, radii: Spot, is_large: bool) -> f32 {
    let straight = between(from, to);
    let mean = f32::midpoint(radii.0.abs(), radii.1.abs());
    if mean == 0.0 {
        return straight;
    }
    let half = straight / 2.0;
    let radius = mean.max(half);
    let small_turn = 2.0 * (half / radius).asin();
    let turn = if is_large {
        TAU - small_turn
    } else {
        small_turn
    };
    radius * turn
}

/// The commands and the numbers of a path: `-` and a second `.` start a number of their own.
pub(super) struct Reader<'a> {
    pub(super) rest: &'a str,
}

impl Reader<'_> {
    fn skip_blanks(&mut self) {
        let is_blank = |letter: char| letter.is_whitespace() || letter == ',';
        self.rest = self.rest.trim_start_matches(is_blank);
    }

    pub(super) fn command(&mut self) -> Option<char> {
        self.skip_blanks();
        let letter = self.rest.chars().next()?;
        if !letter.is_ascii_alphabetic() {
            return None;
        }
        self.rest = &self.rest[1..];
        Some(letter)
    }

    pub(super) fn number(&mut self) -> Option<f32> {
        self.skip_blanks();
        let mut has_point = false;
        let mut end = 0;
        for (index, letter) in self.rest.char_indices() {
            let is_sign = index == 0 && matches!(letter, '-' | '+');
            let is_first_point = letter == '.' && !has_point;
            has_point |= is_first_point;
            let belongs = is_sign || is_first_point || letter.is_ascii_digit();
            if !belongs {
                break;
            }
            end = index + 1;
        }
        let (text, rest) = self.rest.split_at(end);
        let number = text.parse().ok()?;
        self.rest = rest;
        Some(number)
    }

    pub(super) fn spot(&mut self) -> Option<Spot> {
        let x = self.number()?;
        let y = self.number()?;
        Some((x, y))
    }

    /// A flag is one digit, which can touch what follows.
    pub(super) fn flag(&mut self) -> Option<bool> {
        self.skip_blanks();
        let digit = self.rest.chars().next()?;
        let is_flag = matches!(digit, '0' | '1');
        if !is_flag {
            return None;
        }
        self.rest = &self.rest[1..];
        Some(digit == '1')
    }
}

#[derive(Default)]
struct Pen {
    at: Spot,
    start: Spot,
    /// The last pull of a curve, which `S` and `T` mirror.
    pull: Option<Spot>,
    length: f32,
}

impl Pen {
    fn line_to(&mut self, to: Spot) {
        self.length += between(self.at, to);
        self.at = to;
        self.pull = None;
    }

    fn mirrored_pull(&self) -> Spot {
        match self.pull {
            Some(pull) => mirrored(pull, self.at),
            None => self.at,
        }
    }

    fn cubic_to(&mut self, first: Spot, second: Spot, to: Spot) {
        self.length += cubic(self.at, first, second, to);
        self.at = to;
        self.pull = Some(second);
    }

    fn quadratic_to(&mut self, pull: Spot, to: Spot) {
        self.length += quadratic(self.at, pull, to);
        self.at = to;
        self.pull = Some(pull);
    }

    /// The small letters count from where the pen is.
    fn base_of(&self, command: char) -> Spot {
        if command.is_ascii_lowercase() {
            return self.at;
        }
        (0.0, 0.0)
    }

    /// `None` when the numbers of `command` are over.
    fn follow(&mut self, command: char, reader: &mut Reader) -> Option<()> {
        let base = self.base_of(command);
        match command.to_ascii_uppercase() {
            'M' => {
                self.at = moved(base, reader.spot()?);
                self.start = self.at;
                self.pull = None;
            }
            'L' => {
                let to = moved(base, reader.spot()?);
                self.line_to(to);
            }
            'H' => {
                let x = base.0 + reader.number()?;
                self.line_to((x, self.at.1));
            }
            'V' => {
                let y = base.1 + reader.number()?;
                self.line_to((self.at.0, y));
            }
            'C' => {
                let first = moved(base, reader.spot()?);
                let second = moved(base, reader.spot()?);
                let to = moved(base, reader.spot()?);
                self.cubic_to(first, second, to);
            }
            'S' => {
                let first = self.mirrored_pull();
                let second = moved(base, reader.spot()?);
                let to = moved(base, reader.spot()?);
                self.cubic_to(first, second, to);
            }
            'Q' => {
                let pull = moved(base, reader.spot()?);
                let to = moved(base, reader.spot()?);
                self.quadratic_to(pull, to);
            }
            'T' => {
                let pull = self.mirrored_pull();
                let to = moved(base, reader.spot()?);
                self.quadratic_to(pull, to);
            }
            'A' => {
                let radii = reader.spot()?;
                let _tilt = reader.number()?;
                let is_large = reader.flag()?;
                let _is_clockwise = reader.flag()?;
                let to = moved(base, reader.spot()?);
                self.length += arc(self.at, to, radii, is_large);
                self.at = to;
                self.pull = None;
            }
            _ => return None,
        }
        Some(())
    }
}

/// The numbers after the first two of an `M` are lines.
fn repeated(command: char) -> char {
    match command {
        'M' => 'L',
        'm' => 'l',
        other => other,
    }
}

/// The length of what the `d` attribute of a path draws, up to the first thing it cannot read.
pub(super) fn path_length(d: &str) -> f32 {
    let mut reader = Reader { rest: d };
    let mut pen = Pen::default();
    while let Some(letter) = reader.command() {
        let closes = letter.eq_ignore_ascii_case(&'Z');
        if closes {
            let start = pen.start;
            pen.line_to(start);
            continue;
        }
        let mut command = letter;
        while pen.follow(command, &mut reader).is_some() {
            command = repeated(command);
        }
    }
    pen.length
}

pub(super) fn circle_length(radius: f32) -> f32 {
    2.0 * PI * radius
}
