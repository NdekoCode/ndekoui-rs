use std::f64::consts::PI;

/// The radius of the line the letters are centred on, in em of the seal.
const MIDDLE_EM: f64 = 4.4;

/// How far from the centre of the seal the top of a letter stands, in em
/// of the seal.
pub const TOP_EM: f64 = 4.9;

const CIRCUMFERENCE_EM: f64 = 2.0 * PI * MIDDLE_EM;

const SEPARATOR: &str = " · ";

/// One more repeat of the phrase is fitted only when its letters can stay
/// at this share of their size or more.
const LEAST_SHRINK: f64 = 0.85;

const DEFAULT_ADVANCE_EM: f64 = 0.56;

/// How wide a letter is, in em, for a typical sans face. The seal spreads
/// its letters by these widths so that an i and an m do not stand the same
/// distance apart; the real face may differ a little, and the ring still
/// closes since the widths are only shares of the circumference.
const ADVANCE_GROUPS: [(&str, f64); 17] = [
    (" ", 0.28),
    ("ijl", 0.23),
    ("'", 0.2),
    (",.:;!|", 0.27),
    ("·", 0.3),
    ("ft", 0.29),
    ("I-", 0.3),
    ("r", 0.34),
    ("ckvxysJz", 0.5),
    ("L", 0.56),
    ("FTZ", 0.61),
    ("ABEKPSVXY", 0.67),
    ("CDHNRU", 0.72),
    ("w", 0.72),
    ("GOQ", 0.78),
    ("mM", 0.83),
    ("W", 0.94),
];

/// A letter of the ring.
#[derive(Clone, Debug, PartialEq)]
pub struct RingLetter {
    pub char: char,
    /// Degrees clockwise from the top, where the letter stands.
    pub angle: f64,
}

/// The letters of a ring and their size.
#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    pub letters: Vec<RingLetter>,
    /// The size of the letters as a share of the text size of the seal: 1,
    /// or less when the phrase is longer than the ring.
    pub scale: f64,
}

struct Slot {
    char: char,
    /// Where the middle of the letter's slot lies along the ring, in em.
    centre: f64,
}

/// `Math.round`, which rounds a half up, toward positive infinity.
pub fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

/// The advance of the last group that holds `char`, as a map built in
/// group order keeps.
fn advance_of(char: char) -> f64 {
    let mut found = DEFAULT_ADVANCE_EM;
    for (chars, advance) in ADVANCE_GROUPS {
        if chars.contains(char) {
            found = advance;
        }
    }
    found
}

fn width_of(chars: &[char]) -> f64 {
    let mut total = 0.0;
    for char in chars {
        total += advance_of(*char);
    }
    total
}

/// How many times the phrase goes round: as many as fit, or one more when
/// the letters need not shrink much to make room.
fn repeats_for(unit_width: f64) -> usize {
    let fits = CIRCUMFERENCE_EM / unit_width;
    let lower = fits.floor().max(1.0);
    let upper = lower + 1.0;
    let upper_scale = CIRCUMFERENCE_EM / (upper * unit_width);
    let chosen = pick_repeats(upper_scale, lower, upper);
    chosen as usize
}

fn pick_repeats(upper_scale: f64, lower: f64, upper: f64) -> f64 {
    if upper_scale >= LEAST_SHRINK {
        return upper;
    }
    lower
}

/// Every letter gets a slot as wide as itself plus its share of what the
/// ring has left over, so the slots fill the ring exactly.
fn slots_of(unit: &[char], repeats: usize, scale: f64, spacing: f64) -> Vec<Slot> {
    let mut slots = Vec::new();
    let mut cursor = 0.0;
    for _ in 0..repeats {
        for char in unit {
            let width = advance_of(*char) * scale + spacing;
            let centre = cursor + width / 2.0;
            slots.push(Slot {
                char: *char,
                centre,
            });
            cursor += width;
        }
    }
    slots
}

fn angle_of(position: f64, offset: f64) -> f64 {
    let degrees = (position / CIRCUMFERENCE_EM) * 360.0 - offset;
    let hundredths = js_round(degrees * 100.0);
    hundredths / 100.0
}

/// The letters of a phrase laid round a ring, the phrase repeated, a dot
/// between two repeats, the first phrase centred at the top. The same text
/// always gives the same ring.
pub fn ring_of(text: &str) -> Ring {
    let phrase: Vec<char> = text.trim().chars().collect();
    if phrase.is_empty() {
        return Ring {
            letters: Vec::new(),
            scale: 1.0,
        };
    }
    let mut unit = phrase.clone();
    unit.extend(SEPARATOR.chars());
    let unit_width = width_of(&unit);
    let repeats = repeats_for(unit_width);
    let natural = repeats as f64 * unit_width;
    let scale = (CIRCUMFERENCE_EM / natural).min(1.0);
    let left_over = CIRCUMFERENCE_EM - natural * scale;
    let slot_count = repeats * unit.len();
    let spacing = left_over / slot_count as f64;
    let slots = slots_of(&unit, repeats, scale, spacing);
    let last_index = phrase.len() - 1;
    let last_of_phrase = &slots[last_index];
    let last_width = advance_of(last_of_phrase.char) * scale + spacing;
    let phrase_length = last_of_phrase.centre + last_width / 2.0;
    let offset = (phrase_length / 2.0 / CIRCUMFERENCE_EM) * 360.0;
    let letters = slots
        .iter()
        .filter(|slot| slot.char != ' ')
        .map(|slot| RingLetter {
            char: slot.char,
            angle: angle_of(slot.centre, offset),
        })
        .collect();
    Ring { letters, scale }
}
