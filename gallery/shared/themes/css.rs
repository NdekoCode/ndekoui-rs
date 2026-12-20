//! A generated theme as a stylesheet, as `lib/theme-css.ts` writes it.

use super::colours::Tokens;
use super::generator::{GeneratedTheme, GeneratorChoice};

/// The scope of the theme the generator draws. The presets are scoped by
/// their own names.
pub const CUSTOM_SCOPE: &str = "custom";

/// The order of `ndeko.css`, so a theme reads like the stylesheet it
/// overrides.
const TOKEN_ORDER: [&str; 31] = [
    "background",
    "foreground",
    "card",
    "card-foreground",
    "popover",
    "popover-foreground",
    "primary",
    "primary-foreground",
    "primary-ink",
    "secondary",
    "secondary-foreground",
    "muted",
    "muted-foreground",
    "accent",
    "accent-foreground",
    "border",
    "input",
    "ring",
    "sidebar",
    "sidebar-foreground",
    "sidebar-primary",
    "sidebar-primary-foreground",
    "sidebar-accent",
    "sidebar-accent-foreground",
    "sidebar-border",
    "sidebar-ring",
    "chart-1",
    "chart-2",
    "chart-3",
    "chart-4",
    "chart-5",
];

const CHART_PREFIX: &str = "chart-";

fn declarations_of(tokens: &Tokens) -> String {
    let mut declarations = String::new();
    for name in TOKEN_ORDER {
        let Some(color) = tokens.get(name) else {
            continue;
        };
        let value = color.css();
        let line = format!("  --{name}: {value};\n");
        declarations.push_str(&line);
    }
    declarations
}

/// The default theme gives `.dark` no chart colours, so a dark chart colour
/// equal to the light one is left to inherit.
fn without_inherited_charts(dark: &Tokens, light: &Tokens) -> Tokens {
    let mut kept = dark.clone();
    kept.retain(|name, color| {
        let is_chart = name.starts_with(CHART_PREFIX);
        let is_same_as_light = light.get(name) == Some(color);
        let is_inherited = is_chart && is_same_as_light;
        !is_inherited
    });
    kept
}

/// The stylesheet of a generated theme, to paste after ndekoui's.
pub fn stylesheet_of(theme: &GeneratedTheme, choice: GeneratorChoice) -> String {
    let radius = choice.radius;
    let light = declarations_of(&theme.light);
    let dark_tokens = without_inherited_charts(&theme.dark, &theme.light);
    let dark = declarations_of(&dark_tokens);
    format!(":root {{\n  --radius: {radius};\n{light}}}\n\n.dark {{\n{dark}}}\n")
}

/// A stylesheet whose two rules only reach what sits under
/// `data-theme="<scope>"`, in light and in dark. Picking another scope
/// recolours the same elements in place.
pub fn scoped(stylesheet: &str, scope: &str) -> String {
    let light_selector = format!("[data-theme='{scope}'] {{");
    let dark_selector = format!(".dark [data-theme='{scope}'] {{");
    let light_scoped = stylesheet.replace(":root {", &light_selector);
    light_scoped.replace("\n.dark {", &format!("\n{dark_selector}"))
}
