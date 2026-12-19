//! ndekoui-rs wears Rust's own oranges, those of Ferris, where ndekoui wears
//! its indigo: `rgb(247 76 0)`, `rgb(244 150 0)`, `rgb(204 58 0)` and
//! `rgb(165 43 0)`. `cargo xtask sync-theme` applies these changes to
//! ndekoui's `ndeko.css`. The colour presets keep ndekoui's values.
//!
//! Each change names the line it replaces, value included. So a colour that
//! changes in ndekoui stops the sync, and its orange is chosen again.

/// Where the dark tokens start. What comes before holds the light ones.
const DARK_BLOCK: &str = "\n.dark {\n";

type Change = (&'static str, &'static str);

const LIGHT_CHANGES: [Change; 10] = [
    (
        "The fill tokens fail AA as text on the page (indigo-500 is 4.28:1 on #f9f9fa).",
        "The fill tokens can fail AA as text on the page (the primary is 3.74:1 on the dark one).",
    ),
    (
        "  --primary: hsl(239 84% 67%);",
        "  --primary: rgb(204 58 0);",
    ),
    ("  --ring: hsl(239 84% 67%);", "  --ring: rgb(204 58 0);"),
    (
        "  --primary-ink: hsl(243 75% 59%);",
        "  --primary-ink: rgb(165 43 0);",
    ),
    (
        "  --sidebar-ring: hsl(239 84% 67%);",
        "  --sidebar-ring: rgb(204 58 0);",
    ),
    (
        "  --chart-1: hsl(239 84% 67%);",
        "  --chart-1: rgb(204 58 0);",
    ),
    (
        "  --chart-2: hsl(234 89% 74%);",
        "  --chart-2: rgb(247 76 0);",
    ),
    (
        "  --chart-3: hsl(230 94% 82%);",
        "  --chart-3: rgb(244 150 0);",
    ),
    // The palest step of the ramp, as in ndekoui: a tint of the lightest
    // orange.
    (
        "  --chart-4: hsl(228 96% 89%);",
        "  --chart-4: hsl(37 100% 80%);",
    ),
    ("  --series-1: #6366f1;", "  --series-1: rgb(165 43 0);"),
];

const DARK_CHANGES: [Change; 5] = [
    (
        "  --primary: hsl(239 84% 67%);",
        "  --primary: rgb(204 58 0);",
    ),
    (
        "  --primary-ink: hsl(234 89% 74%);",
        "  --primary-ink: rgb(247 76 0);",
    ),
    (
        "  --sidebar-primary: hsl(239 84% 67%);",
        "  --sidebar-primary: rgb(204 58 0);",
    ),
    ("  --series-1: #7177f4;", "  --series-1: rgb(204 58 0);"),
    // ndekoui's second series is an orange too close to the first one here,
    // so it takes the lightest of the four.
    ("  --series-2: #e8692f;", "  --series-2: rgb(244 150 0);"),
];

/// ndekoui's stylesheet, with Rust's oranges in place of its indigo.
pub fn with_rust_oranges(stylesheet: &str) -> Result<String, String> {
    let (light, dark) = stylesheet
        .split_once(DARK_BLOCK)
        .ok_or("ndekoui's theme has no .dark block")?;
    let light = apply(light, &LIGHT_CHANGES)?;
    let dark = apply(dark, &DARK_CHANGES)?;
    Ok(format!("{light}{DARK_BLOCK}{dark}"))
}

fn apply(part: &str, changes: &[Change]) -> Result<String, String> {
    let mut changed = part.to_string();
    for (from, to) in changes {
        let count = changed.matches(from).count();
        if count != 1 {
            return Err(format!(
                "ndekoui's theme has `{from}` {count} times instead of once: \
                 choose its orange again in xtask/src/rust_colours.rs"
            ));
        }
        changed = changed.replace(from, to);
    }
    Ok(changed)
}
