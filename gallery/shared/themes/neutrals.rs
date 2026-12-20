//! The neutral surfaces and texts of a theme, as `lib/theme-neutrals.ts`
//! derives them. The two families that only presets use, graphite and sand,
//! come with the presets' own stylesheets.

use super::colours::{Hsl, ThemeMode, Tokens, WHITE, hsl};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeutralFamily {
    Zinc,
    Slate,
    Stone,
}

pub const NEUTRAL_FAMILIES: [NeutralFamily; 3] = [
    NeutralFamily::Zinc,
    NeutralFamily::Slate,
    NeutralFamily::Stone,
];

impl NeutralFamily {
    pub fn id(self) -> &'static str {
        match self {
            Self::Zinc => "zinc",
            Self::Slate => "slate",
            Self::Stone => "stone",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Zinc => "Zinc",
            Self::Slate => "Slate",
            Self::Stone => "Stone",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        let mut families = NEUTRAL_FAMILIES.into_iter();
        families.find(|family| family.id() == id)
    }

    pub fn hue(self) -> f64 {
        match self {
            Self::Zinc => 240.0,
            Self::Slate => 215.0,
            Self::Stone => 40.0,
        }
    }

    /// How much of the hue the neutrals carry, against the zinc of the
    /// default theme.
    fn tint(self, mode: ThemeMode) -> f64 {
        match (self, mode) {
            (Self::Zinc, _) => 1.0,
            (Self::Slate, ThemeMode::Light) => 2.4,
            (Self::Slate, ThemeMode::Dark) => 2.2,
            (Self::Stone, ThemeMode::Light) => 2.0,
            (Self::Stone, ThemeMode::Dark) => 1.6,
        }
    }
}

/// A token, its saturation in the zinc family and its lightness.
type NeutralRow = (&'static str, f64, f64);

const LIGHT_ROWS: [NeutralRow; 17] = [
    ("background", 11.0, 98.0),
    ("foreground", 6.0, 10.0),
    ("card-foreground", 6.0, 10.0),
    ("popover-foreground", 6.0, 10.0),
    ("secondary", 5.0, 95.0),
    ("secondary-foreground", 6.0, 10.0),
    ("muted", 5.0, 95.0),
    ("muted-foreground", 4.0, 42.0),
    ("accent", 5.0, 95.0),
    ("accent-foreground", 6.0, 10.0),
    ("border", 3.0, 89.0),
    ("input", 3.0, 89.0),
    ("sidebar", 3.0, 94.0),
    ("sidebar-foreground", 6.0, 10.0),
    ("sidebar-accent", 3.0, 88.0),
    ("sidebar-accent-foreground", 6.0, 10.0),
    ("sidebar-border", 3.0, 89.0),
];

const DARK_ROWS: [NeutralRow; 17] = [
    ("background", 5.0, 7.0),
    ("foreground", 5.0, 90.0),
    ("card", 5.0, 10.0),
    ("card-foreground", 5.0, 90.0),
    ("popover", 5.0, 11.0),
    ("popover-foreground", 5.0, 90.0),
    ("secondary", 4.0, 13.0),
    ("secondary-foreground", 5.0, 90.0),
    ("muted", 4.0, 13.0),
    ("muted-foreground", 5.0, 62.0),
    ("accent", 4.0, 13.0),
    ("border", 4.0, 16.0),
    ("input", 4.0, 18.0),
    ("sidebar", 6.0, 4.0),
    ("sidebar-foreground", 5.0, 90.0),
    ("sidebar-accent", 4.0, 14.0),
    ("sidebar-border", 4.0, 16.0),
];

const LIGHT_WHITES: [&str; 2] = ["card", "popover"];

const DARK_WHITES: [&str; 2] = ["accent-foreground", "sidebar-accent-foreground"];

/// Every neutral surface and text colour of a theme.
pub fn neutral_tokens_of(family: NeutralFamily, mode: ThemeMode) -> Tokens {
    let (rows, whites) = match mode {
        ThemeMode::Light => (LIGHT_ROWS, LIGHT_WHITES),
        ThemeMode::Dark => (DARK_ROWS, DARK_WHITES),
    };
    let hue = family.hue();
    let tint = family.tint(mode);
    let mut tokens = Tokens::new();
    for (token, saturation, lightness) in rows {
        let color = hsl(hue, saturation * tint, lightness);
        tokens.insert(token, color);
    }
    for token in whites {
        tokens.insert(token, WHITE);
    }
    tokens
}

/// The status texts of the default theme. They never change with a theme:
/// they are only measured on its surfaces.
fn status_tokens_of(mode: ThemeMode) -> [(&'static str, Hsl); 4] {
    match mode {
        ThemeMode::Light => [
            ("success-foreground", hsl(163.0, 100.0, 24.0)),
            ("warning-foreground", hsl(26.0, 100.0, 36.0)),
            ("info-foreground", hsl(201.0, 96.0, 32.0)),
            ("destructive-ink", hsl(0.0, 74.0, 42.0)),
        ],
        ThemeMode::Dark => [
            ("success-foreground", hsl(158.0, 76.0, 64.0)),
            ("warning-foreground", hsl(47.0, 100.0, 61.0)),
            ("info-foreground", hsl(199.0, 95.0, 74.0)),
            ("destructive-ink", hsl(0.0, 91.0, 71.0)),
        ],
    }
}

/// `tokens` over what a theme leaves to the default one: its neutrals, its
/// status texts, and the white of a switch's thumb.
pub fn resolved_tokens_of(tokens: &Tokens, mode: ThemeMode) -> Tokens {
    let mut resolved = neutral_tokens_of(NeutralFamily::Zinc, mode);
    resolved.extend(status_tokens_of(mode));
    resolved.insert("white", WHITE);
    resolved.extend(tokens);
    resolved
}
