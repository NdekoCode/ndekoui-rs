//! Colours as the theme writes them, and the contrast between two of them, as
//! `lib/theme-colours.ts` measures it.

use std::collections::BTreeMap;

/// The colours of a theme for one mode. A token is named without its dashes.
pub type Tokens = BTreeMap<&'static str, Hsl>;

pub const AA_TEXT: f64 = 4.5;

pub const AA_NON_TEXT: f64 = 3.0;

const DEGREES_IN_TURN: f64 = 360.0;

const CHANNEL_MAX: f64 = 255.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

/// A colour in whole numbers, so what is measured is what is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsl {
    pub hue: f64,
    pub saturation: f64,
    pub lightness: f64,
}

pub const WHITE: Hsl = Hsl {
    hue: 0.0,
    saturation: 0.0,
    lightness: 100.0,
};

struct Rgb {
    red: f64,
    green: f64,
    blue: f64,
}

fn percent_of(value: f64) -> f64 {
    let rounded = value.round();
    rounded.clamp(0.0, 100.0)
}

/// A colour rounded the way `hsl()` writes it.
pub fn hsl(hue: f64, saturation: f64, lightness: f64) -> Hsl {
    let rounded_hue = hue.round();
    Hsl {
        hue: rounded_hue.rem_euclid(DEGREES_IN_TURN),
        saturation: percent_of(saturation),
        lightness: percent_of(lightness),
    }
}

impl Hsl {
    /// The value of a token as the theme writes it.
    pub fn css(self) -> String {
        let Self {
            hue,
            saturation,
            lightness,
        } = self;
        format!("hsl({hue} {saturation}% {lightness}%)")
    }

    /// Reads what `css` writes.
    pub fn parse(text: &str) -> Option<Self> {
        let inside = text.strip_prefix("hsl(")?;
        let inside = inside.strip_suffix(')')?;
        let mut parts = inside.split_whitespace();
        let hue = parts.next()?;
        let saturation = parts.next()?.strip_suffix('%')?;
        let lightness = parts.next()?.strip_suffix('%')?;
        Some(Self {
            hue: hue.parse().ok()?,
            saturation: saturation.parse().ok()?,
            lightness: lightness.parse().ok()?,
        })
    }
}

fn channel_of(offset: f64, hue: f64, saturation: f64, lightness: f64) -> f64 {
    let twelfth = hue / 30.0;
    let position = (offset + twelfth) % 12.0;
    let room = lightness.min(1.0 - lightness);
    let spread = saturation * room;
    let rising = position - 3.0;
    let falling = 9.0 - position;
    let edge = rising.min(falling).min(1.0);
    let height = edge.max(-1.0);
    lightness - spread * height
}

/// The 8-bit colour a browser paints, which is what a contrast checker
/// measures.
fn rgb_of(color: Hsl) -> Rgb {
    let saturation = color.saturation / 100.0;
    let lightness = color.lightness / 100.0;
    let byte_at = |offset: f64| {
        let channel = channel_of(offset, color.hue, saturation, lightness);
        let byte = channel * CHANNEL_MAX;
        byte.round()
    };
    Rgb {
        red: byte_at(0.0),
        green: byte_at(8.0),
        blue: byte_at(4.0),
    }
}

fn linear_of(byte: f64) -> f64 {
    let channel = byte / CHANNEL_MAX;
    let is_dark = channel <= 0.04045;
    if is_dark {
        return channel / 12.92;
    }
    let base = (channel + 0.055) / 1.055;
    base.powf(2.4)
}

fn luminance_of(color: Hsl) -> f64 {
    let Rgb { red, green, blue } = rgb_of(color);
    let red_part = 0.2126 * linear_of(red);
    let green_part = 0.7152 * linear_of(green);
    let blue_part = 0.0722 * linear_of(blue);
    red_part + green_part + blue_part
}

pub fn contrast_of(first: Hsl, second: Hsl) -> f64 {
    let first_luminance = luminance_of(first);
    let second_luminance = luminance_of(second);
    let lighter = first_luminance.max(second_luminance);
    let darker = first_luminance.min(second_luminance);
    (lighter + 0.05) / (darker + 0.05)
}

/// Two colours that have to stay apart, and by how much.
pub struct ContrastPair {
    pub label: &'static str,
    foreground: &'static str,
    background: &'static str,
    required: f64,
    /// Whether the table of contrasts has a row for it. The others only
    /// count in its last line.
    pub is_core: bool,
}

const fn core_pair(
    label: &'static str,
    foreground: &'static str,
    background: &'static str,
    required: f64,
) -> ContrastPair {
    ContrastPair {
        label,
        foreground,
        background,
        required,
        is_core: true,
    }
}

const fn counted_pair(
    label: &'static str,
    foreground: &'static str,
    background: &'static str,
    required: f64,
) -> ContrastPair {
    ContrastPair {
        label,
        foreground,
        background,
        required,
        is_core: false,
    }
}

pub static CONTRAST_PAIRS: [ContrastPair; 13] = [
    core_pair(
        "Brand text on the page",
        "primary-ink",
        "background",
        AA_TEXT,
    ),
    core_pair("Brand text on a card", "primary-ink", "card", AA_TEXT),
    core_pair(
        "Text on the primary fill",
        "primary-foreground",
        "primary",
        AA_TEXT,
    ),
    counted_pair(
        "White switch thumb on the fill",
        "white",
        "primary",
        AA_NON_TEXT,
    ),
    core_pair("Focus ring on the page", "ring", "background", AA_NON_TEXT),
    counted_pair("Text on the page", "foreground", "background", AA_TEXT),
    counted_pair(
        "Muted text on the page",
        "muted-foreground",
        "background",
        AA_TEXT,
    ),
    counted_pair("Muted text on a card", "muted-foreground", "card", AA_TEXT),
    counted_pair(
        "Muted text on a muted tile",
        "muted-foreground",
        "muted",
        AA_TEXT,
    ),
    counted_pair(
        "Success text on the page",
        "success-foreground",
        "background",
        AA_TEXT,
    ),
    counted_pair(
        "Warning text on the page",
        "warning-foreground",
        "background",
        AA_TEXT,
    ),
    counted_pair(
        "Info text on the page",
        "info-foreground",
        "background",
        AA_TEXT,
    ),
    counted_pair(
        "Destructive text on the page",
        "destructive-ink",
        "background",
        AA_TEXT,
    ),
];

/// What a pair measures in one mode of a theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastCheck {
    pub label: &'static str,
    pub mode: ThemeMode,
    pub ratio: f64,
    pub required: f64,
    pub passes: bool,
}

/// `tokens` holds every token the pairs name.
pub fn checks_of(tokens: &Tokens, mode: ThemeMode) -> Vec<ContrastCheck> {
    let measure = |pair: &ContrastPair| {
        let foreground = tokens[pair.foreground];
        let background = tokens[pair.background];
        let ratio = contrast_of(foreground, background);
        ContrastCheck {
            label: pair.label,
            mode,
            ratio,
            required: pair.required,
            passes: ratio >= pair.required,
        }
    };
    CONTRAST_PAIRS.iter().map(measure).collect()
}

/// Cut, never rounded up: a ratio of 4.496 must not read as 4.50.
pub fn ratio_text(ratio: f64) -> String {
    let hundredths = (ratio * 100.0).floor();
    let cut = hundredths / 100.0;
    format!("{cut:.2}:1")
}
