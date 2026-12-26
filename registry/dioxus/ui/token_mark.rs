use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::seeded::{hash_of, picked_from};

const MARK: &str = "relative inline-flex shrink-0";

const DISC: &str = "size-full rounded-full";

const BADGE: &str = "ring-card absolute -right-1 -bottom-1 rounded-full ring-2";

const VIEW_BOX: &str = "0 0 32 32";

const GLYPHS: [&str; 8] = [
    "M10 21 16 9l6 12M12.4 17h7.2",
    "M9 13h14M9 19h14M16 9v14",
    "M10 10h12v12H10zM16 10v12",
    "M16 8a8 8 0 1 0 8 8M16 12v4h8",
    "M9 21V11l7 6 7-6v10",
    "M16 8l8 8-8 8-8-8zM16 13v6",
    "M10 22c0-7 5-12 12-12M10 10c7 0 12 5 12 12",
    "M8 16h4l3-6 3 12 2-6h4",
];

const GLYPH_SHIFT: u32 = 9;

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenMarkSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

impl TokenMarkSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Xs => "size-4",
            Self::Sm => "size-6",
            Self::Md => "size-8",
            Self::Lg => "size-11",
        }
    }

    pub fn badge_class(self) -> &'static str {
        match self {
            Self::Xs => "size-2",
            Self::Sm => "size-3",
            Self::Md => "size-3.5",
            Self::Lg => "size-5",
        }
    }
}

fn fill_of(seed: &str) -> String {
    let hash = hash_of(seed);
    let hue = hash % 360;
    format!("oklch(0.56 0.14 {hue})")
}

fn glyph_of(seed: &str) -> &'static str {
    let hash = hash_of(seed);
    let glyph = picked_from(&GLYPHS, hash, GLYPH_SHIFT);
    glyph.copied().unwrap_or(GLYPHS[0])
}

fn role_of(has_title: bool) -> Option<&'static str> {
    has_title.then_some("img")
}

#[component]
fn Disc(#[props(into)] seed: String, #[props(into)] class: String) -> Element {
    let fill = fill_of(&seed);
    let glyph = glyph_of(&seed);
    rsx! {
        svg { "viewBox": VIEW_BOX, "aria-hidden": "true", class,
            circle {
                "cx": "16",
                "cy": "16",
                "r": "16",
                "fill": fill,
            }
            path {
                "d": glyph,
                "fill": "none",
                "stroke": "white",
                "stroke-width": "2.25",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
            }
        }
    }
}

#[component]
pub fn TokenMark(
    #[props(into)] seed: String,
    #[props(into)] badge: Option<String>,
    #[props(default)] size: TokenMarkSize,
    #[props(into)] title: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MARK, size.class(), &caller_classes]);
    let badge_classes = cn(&[BADGE, size.badge_class()]);
    let has_title = title.is_some();
    let is_decorative = !has_title;
    rsx! {
        span {
            "data-slot": "token-mark",
            role: role_of(has_title),
            "aria-label": title,
            "aria-hidden": "{is_decorative}",
            class: classes,
            Disc { seed, class: DISC }
            if let Some(badge) = badge {
                Disc { seed: badge, class: badge_classes }
            }
        }
    }
}
