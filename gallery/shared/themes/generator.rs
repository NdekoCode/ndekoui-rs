//! Turns a hue, a neutral family and a radius into a theme, as
//! `lib/theme-generator.ts` does: a lightness moves only as far as a pair
//! needs to pass WCAG AA.

use super::colours::{
    AA_NON_TEXT, AA_TEXT, ContrastCheck, Hsl, ThemeMode, Tokens, WHITE, checks_of, contrast_of, hsl,
};
use super::neutrals::{NeutralFamily, neutral_tokens_of, resolved_tokens_of};

pub const RADII: [&str; 4] = ["0rem", "0.375rem", "0.625rem", "1rem"];

/// What a visitor sets in the generator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratorChoice {
    /// From 0 to 359 degrees.
    pub hue: u16,
    pub neutral: NeutralFamily,
    /// One of `RADII`.
    pub radius: &'static str,
}

/// The generator opens on the hue of Rust's own orange, where ndekoui's
/// opens on a violet.
pub const DEFAULT_CHOICE: GeneratorChoice = GeneratorChoice {
    hue: 17,
    neutral: NeutralFamily::Zinc,
    radius: "0.625rem",
};

#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedTheme {
    pub light: Tokens,
    pub dark: Tokens,
    /// One plain line for each lightness that had to move to keep a pair
    /// readable.
    pub notes: Vec<&'static str>,
    pub checks: Vec<ContrastCheck>,
}

/// A little over the line, so a browser that rounds a channel the other way
/// still passes.
const MARGIN: f64 = 0.05;
const TEXT_TARGET: f64 = AA_TEXT + MARGIN;
const NON_TEXT_TARGET: f64 = AA_NON_TEXT + MARGIN;

/// The switch thumb is white on the fill in every theme, and has to stay
/// visible on it.
const THUMB_TARGET: f64 = 3.2;

const FILL_SATURATION: f64 = 82.0;
const FILL_FIRST_LIGHTNESS: f64 = 54.0;
/// Below this lightness a fill under white text reads as mud, so the fill
/// keeps its light and takes dark text.
const WHITE_TEXT_MIN_LIGHTNESS: f64 = 40.0;
const DARK_TEXT_SATURATION: f64 = 40.0;
const DARK_TEXT_LIGHTNESS: f64 = 9.0;
const INK_LIGHT_SATURATION: f64 = 80.0;
const INK_LIGHT_FIRST_LIGHTNESS: f64 = 48.0;
const INK_DARK_SATURATION: f64 = 90.0;
const INK_DARK_FIRST_LIGHTNESS: f64 = 70.0;
const RING_DARK_SATURATION: f64 = 6.0;
const RING_DARK_FIRST_LIGHTNESS: f64 = 42.0;
const LIGHTNESS_FLOOR: f64 = 8.0;
const LIGHTNESS_CEILING: f64 = 94.0;
const DARK_CHART_FLOOR: f64 = 60.0;
const CHART_STEPS: [(&str, f64); 4] = [
    ("chart-1", 0.0),
    ("chart-2", 0.2),
    ("chart-3", 0.42),
    ("chart-4", 0.65),
];
const CHART_CEILING: f64 = 95.0;
const CHART_NEUTRAL_SATURATION: f64 = 5.0;
const CHART_NEUTRAL_LIGHTNESS: f64 = 65.0;

const DARK_TEXT_NOTE: &str =
    "White text cannot reach 4.5:1 on this hue, so the fill carries dark text.";
const DARKER_FILL_NOTE: &str = "Fill darkened to keep 4.5:1 under white text.";
const DARKER_INK_NOTE: &str = "Ink darkened to keep 4.5:1 on white.";
const LIGHTER_INK_NOTE: &str = "Ink lightened to keep 4.5:1 on the dark page.";
const RING_NOTE: &str = "Focus ring follows the ink to keep 3:1 on the page.";
const NO_MOVE_NOTE: &str = "Every pair passed at its first lightness.";

struct Fill {
    color: Hsl,
    foreground: Hsl,
    note: Option<&'static str>,
}

/// The first colour from `color` that keeps `target` on every surface, its
/// lightness moving by `step` up to `limit`.
fn moved_until_readable(color: Hsl, surfaces: &[Hsl], target: f64, step: f64, limit: f64) -> Hsl {
    let mut moved = color;
    while moved.lightness != limit {
        let passes = surfaces
            .iter()
            .all(|surface| contrast_of(moved, *surface) >= target);
        if passes {
            return moved;
        }
        moved.lightness += step;
    }
    moved
}

fn darkened(color: Hsl, surfaces: &[Hsl], target: f64) -> Hsl {
    moved_until_readable(color, surfaces, target, -1.0, LIGHTNESS_FLOOR)
}

fn lightened(color: Hsl, surfaces: &[Hsl], target: f64) -> Hsl {
    moved_until_readable(color, surfaces, target, 1.0, LIGHTNESS_CEILING)
}

fn fill_of(hue: f64) -> Fill {
    let first = hsl(hue, FILL_SATURATION, FILL_FIRST_LIGHTNESS);
    let under_white = darkened(first, &[WHITE], TEXT_TARGET);
    let can_use_white = under_white.lightness >= WHITE_TEXT_MIN_LIGHTNESS;
    if !can_use_white {
        return Fill {
            color: darkened(first, &[WHITE], THUMB_TARGET),
            foreground: hsl(hue, DARK_TEXT_SATURATION, DARK_TEXT_LIGHTNESS),
            note: Some(DARK_TEXT_NOTE),
        };
    }
    let was_darkened = under_white.lightness < FILL_FIRST_LIGHTNESS;
    Fill {
        color: under_white,
        foreground: WHITE,
        note: was_darkened.then_some(DARKER_FILL_NOTE),
    }
}

/// The ramp of the charts: from `base` towards white, then a neutral.
fn chart_tokens_of(base: Hsl, neutral_hue: f64) -> Tokens {
    let gap = CHART_CEILING - base.lightness;
    let mut tokens = Tokens::new();
    for (token, step) in CHART_STEPS {
        let lightness = base.lightness + gap * step;
        let color = hsl(base.hue, base.saturation, lightness);
        tokens.insert(token, color);
    }
    let neutral = hsl(
        neutral_hue,
        CHART_NEUTRAL_SATURATION,
        CHART_NEUTRAL_LIGHTNESS,
    );
    tokens.insert("chart-5", neutral);
    tokens
}

fn light_identity_of(fill: &Fill, ink: Hsl, ring: Hsl, neutrals: &Tokens) -> Tokens {
    Tokens::from([
        ("primary", fill.color),
        ("primary-foreground", fill.foreground),
        ("primary-ink", ink),
        ("ring", ring),
        ("sidebar-primary", neutrals["foreground"]),
        ("sidebar-primary-foreground", hsl(0.0, 0.0, 98.0)),
        ("sidebar-ring", ring),
    ])
}

fn dark_identity_of(fill: &Fill, ink: Hsl, ring: Hsl) -> Tokens {
    Tokens::from([
        ("primary", fill.color),
        ("primary-foreground", fill.foreground),
        ("primary-ink", ink),
        ("ring", ring),
        ("sidebar-primary", fill.color),
        ("sidebar-primary-foreground", fill.foreground),
        ("sidebar-ring", ring),
    ])
}

pub fn generate_theme(choice: GeneratorChoice) -> GeneratedTheme {
    let hue = f64::from(choice.hue);
    let neutral_hue = choice.neutral.hue();
    let mut light = neutral_tokens_of(choice.neutral, ThemeMode::Light);
    let mut dark = neutral_tokens_of(choice.neutral, ThemeMode::Dark);
    let light_page = light["background"];
    let dark_page = dark["background"];
    let light_surfaces = [light_page, light["card"]];
    let dark_surfaces = [dark_page, dark["card"], dark["popover"]];

    let fill = fill_of(hue);
    let first_light_ink = hsl(hue, INK_LIGHT_SATURATION, INK_LIGHT_FIRST_LIGHTNESS);
    let light_ink = darkened(first_light_ink, &light_surfaces, TEXT_TARGET);
    let first_dark_ink = hsl(hue, INK_DARK_SATURATION, INK_DARK_FIRST_LIGHTNESS);
    let dark_ink = lightened(first_dark_ink, &dark_surfaces, TEXT_TARGET);
    let fill_on_page = contrast_of(fill.color, light_page);
    let light_ring_is_ink = fill_on_page < NON_TEXT_TARGET;
    let mut light_ring = fill.color;
    if light_ring_is_ink {
        light_ring = light_ink;
    }
    let first_dark_ring = hsl(neutral_hue, RING_DARK_SATURATION, RING_DARK_FIRST_LIGHTNESS);
    let dark_ring = lightened(first_dark_ring, &[dark_page], NON_TEXT_TARGET);

    let light_identity = light_identity_of(&fill, light_ink, light_ring, &light);
    light.extend(light_identity);
    light.extend(chart_tokens_of(fill.color, neutral_hue));
    dark.extend(dark_identity_of(&fill, dark_ink, dark_ring));
    let mut dark_chart_base = fill.color;
    dark_chart_base.lightness = dark_chart_base.lightness.max(DARK_CHART_FLOOR);
    dark.extend(chart_tokens_of(dark_chart_base, neutral_hue));

    let mut notes = Vec::new();
    notes.extend(fill.note);
    if light_ink.lightness < INK_LIGHT_FIRST_LIGHTNESS {
        notes.push(DARKER_INK_NOTE);
    }
    if dark_ink.lightness > INK_DARK_FIRST_LIGHTNESS {
        notes.push(LIGHTER_INK_NOTE);
    }
    if light_ring_is_ink {
        notes.push(RING_NOTE);
    }
    if notes.is_empty() {
        notes.push(NO_MOVE_NOTE);
    }

    let checks = theme_checks_of(&light, &dark);
    GeneratedTheme {
        light,
        dark,
        notes,
        checks,
    }
}

/// Every pair of a theme, measured in light and in dark.
pub fn theme_checks_of(light: &Tokens, dark: &Tokens) -> Vec<ContrastCheck> {
    let resolved_light = resolved_tokens_of(light, ThemeMode::Light);
    let resolved_dark = resolved_tokens_of(dark, ThemeMode::Dark);
    let mut checks = checks_of(&resolved_light, ThemeMode::Light);
    checks.extend(checks_of(&resolved_dark, ThemeMode::Dark));
    checks
}
