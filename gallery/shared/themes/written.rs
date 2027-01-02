use super::model::colours::Tokens;
use super::model::css::{TOKEN_ORDER, stylesheet_of};
use super::model::generator::{GeneratedTheme, GeneratorChoice};
use super::model::presets::Preset;
use crate::site::frameworks::Framework;

const PIXELS_IN_REM: f64 = 16.0;

const RADIUS_STEPS: [(&str, f64); 6] = [
    ("radius", 0.0),
    ("radius_sm", -4.0),
    ("radius_md", -2.0),
    ("radius_lg", 0.0),
    ("radius_xl", 4.0),
    ("radius_2xl", 8.0),
];

const RUST_START: &str = r#"use gpui::{Hsla, hsla, px};
use ndekoui_gpui::theme::Theme;

fn hsl(hue: f32, saturation: f32, lightness: f32) -> Hsla {
    hsla(hue / 360.0, saturation / 100.0, lightness / 100.0, 1.0)
}
"#;

fn number_of(value: f64) -> String {
    format!("{value:.1}")
}

fn radii_of(radius: &str) -> String {
    let rem = radius.trim_end_matches("rem").parse::<f64>();
    let base = rem.unwrap_or_default() * PIXELS_IN_REM;
    let mut fields = String::new();
    for (name, step) in RADIUS_STEPS {
        let pixels = (base + step).max(0.0);
        let pixels = number_of(pixels);
        let field = format!("        {name}: px({pixels}),\n");
        fields.push_str(&field);
    }
    fields
}

fn colours_of(tokens: &Tokens) -> String {
    let mut fields = String::new();
    for token in TOKEN_ORDER {
        let Some(color) = tokens.get(token) else {
            continue;
        };
        let name = token.replace('-', "_");
        let hue = number_of(color.hue);
        let saturation = number_of(color.saturation);
        let lightness = number_of(color.lightness);
        let field = format!("        {name}: hsl({hue}, {saturation}, {lightness}),\n");
        fields.push_str(&field);
    }
    fields
}

fn side_of(side: &str, tokens: &Tokens, radius: &str) -> String {
    let radii = radii_of(radius);
    let colours = colours_of(tokens);
    format!(
        "\npub fn {side}() -> Theme {{\n    Theme {{\n        name: \"custom\",\n{radii}{colours}        ..Theme::{side}()\n    }}\n}}\n"
    )
}

fn rust_theme_of(theme: &GeneratedTheme, choice: GeneratorChoice) -> String {
    let light = side_of("light", &theme.light, choice.radius);
    let dark = side_of("dark", &theme.dark, choice.radius);
    format!("{RUST_START}{light}{dark}")
}

fn rust_preset_of(name: &str) -> String {
    format!(
        "use ndekoui_gpui::theme::Theme;\n\n// Light\nTheme::apply(cx, Theme::preset(\"{name}\", false));\n\n// Dark\nTheme::apply(cx, Theme::preset(\"{name}\", true));\n"
    )
}

pub fn preset_code_of(preset: &Preset, framework: Framework) -> String {
    if framework == Framework::Gpui {
        return rust_preset_of(preset.name);
    }
    preset.stylesheet().to_string()
}

pub fn custom_code_of(
    theme: &GeneratedTheme,
    choice: GeneratorChoice,
    framework: Framework,
) -> String {
    if framework == Framework::Gpui {
        return rust_theme_of(theme, choice);
    }
    stylesheet_of(theme, choice)
}

pub fn code_title_of(framework: Framework) -> &'static str {
    if framework == Framework::Gpui {
        return "Rust";
    }
    "Stylesheet"
}

pub fn code_note_of(framework: Framework) -> &'static str {
    if framework == Framework::Gpui {
        return "Paste it in your application, then call Theme::apply(cx, light()) or dark().";
    }
    "Paste it after the ndekoui theme in your stylesheet."
}
