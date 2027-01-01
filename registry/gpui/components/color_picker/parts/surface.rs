use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

use crate::components::ui::color_picker::Color;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn enter_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| {
            look.transition_moves(Moves::OPACITY)
                .starting(|look| look.scale(1.0))
        })
        .starting(|look| look.scale(0.95).opacity(0.0))
}

pub fn chip_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .flex_shrink_0()
        .rounded(theme().radius_md)
}

pub fn fill_style_of(color: Color) -> Look {
    let css = color.css();
    Look::new().bg(css_color(&css))
}

pub fn color_of(text: &str) -> Color {
    Color::parse(text).unwrap_or(Color::new(0.0, 0.0, 0.0))
}

pub fn ratio_text_of(ratio: f64) -> String {
    let floored = (ratio * 100.0).floor() / 100.0;
    format!("{floored:.2} to 1")
}

pub fn grade_of(ratio: f64) -> &'static str {
    if ratio >= 7.0 {
        return "AAA";
    }
    if ratio >= 4.5 {
        return "AA";
    }
    if ratio >= 3.0 {
        return "Large text only";
    }
    "Too low"
}

pub fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}
