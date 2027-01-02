//! The colours that a visitor picks on the site, a preset or their own.

use gpui::{Hsla, Pixels, hsla, px};
use ndekoui_gpui::theme::Theme;

use crate::themes::colours::{Hsl, Tokens};
use crate::themes::generator::{GeneratorChoice, generate_theme};
use crate::themes::share::choice_from_search;

const FULL_TURN: f64 = 360.0;
const PERCENT: f64 = 100.0;
const REM: f32 = 16.0;

/// `theme=rust` names a preset. `hue=17&neutral=zinc&radius=0.625rem` is what the generator makes.
pub fn theme_asked(query: &str, preset: &str, is_dark: bool) -> Theme {
    match choice_from_search(query) {
        Some(choice) => generated(choice, is_dark),
        None => Theme::preset(preset, is_dark),
    }
}

fn colour_of(color: Hsl) -> Hsla {
    let hue = color.hue / FULL_TURN;
    let saturation = color.saturation / PERCENT;
    let lightness = color.lightness / PERCENT;
    hsla(hue as f32, saturation as f32, lightness as f32, 1.0)
}

fn radius_of(choice: GeneratorChoice) -> Pixels {
    let rems: f32 = choice
        .radius
        .trim_end_matches("rem")
        .parse()
        .expect("the generator's radii are in rem");
    px(rems * REM)
}

fn moved(radius: Pixels, change: Pixels) -> Pixels {
    (radius + change).max(px(0.0))
}

fn generated(choice: GeneratorChoice, is_dark: bool) -> Theme {
    let made = generate_theme(choice);
    let mut theme = Theme::preset("", is_dark);
    let shape = theme.radius;
    let radius = radius_of(choice);
    theme.radius_sm = moved(radius, theme.radius_sm - shape);
    theme.radius_md = moved(radius, theme.radius_md - shape);
    theme.radius_lg = moved(radius, theme.radius_lg - shape);
    theme.radius_xl = moved(radius, theme.radius_xl - shape);
    theme.radius_2xl = moved(radius, theme.radius_2xl - shape);
    theme.radius = radius;
    if is_dark {
        wear(&mut theme, &made.dark);
    } else {
        wear(&mut theme, &made.light);
    }
    theme
}

fn wear(theme: &mut Theme, tokens: &Tokens) {
    for (name, color) in tokens {
        let field = match *name {
            "background" => &mut theme.background,
            "foreground" => &mut theme.foreground,
            "card" => &mut theme.card,
            "card-foreground" => &mut theme.card_foreground,
            "popover" => &mut theme.popover,
            "popover-foreground" => &mut theme.popover_foreground,
            "primary" => &mut theme.primary,
            "primary-foreground" => &mut theme.primary_foreground,
            "primary-ink" => &mut theme.primary_ink,
            "secondary" => &mut theme.secondary,
            "secondary-foreground" => &mut theme.secondary_foreground,
            "muted" => &mut theme.muted,
            "muted-foreground" => &mut theme.muted_foreground,
            "accent" => &mut theme.accent,
            "accent-foreground" => &mut theme.accent_foreground,
            "border" => &mut theme.border,
            "input" => &mut theme.input,
            "ring" => &mut theme.ring,
            "sidebar" => &mut theme.sidebar,
            "sidebar-foreground" => &mut theme.sidebar_foreground,
            "sidebar-primary" => &mut theme.sidebar_primary,
            "sidebar-primary-foreground" => &mut theme.sidebar_primary_foreground,
            "sidebar-accent" => &mut theme.sidebar_accent,
            "sidebar-accent-foreground" => &mut theme.sidebar_accent_foreground,
            "sidebar-border" => &mut theme.sidebar_border,
            "sidebar-ring" => &mut theme.sidebar_ring,
            "chart-1" => &mut theme.chart_1,
            "chart-2" => &mut theme.chart_2,
            "chart-3" => &mut theme.chart_3,
            "chart-4" => &mut theme.chart_4,
            "chart-5" => &mut theme.chart_5,
            _ => continue,
        };
        *field = colour_of(*color);
    }
}
