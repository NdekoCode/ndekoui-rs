#![allow(dead_code, reason = "an item uses only some of the helpers")]

use crate::components::ui::color_picker::Color;

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const ENTER: &str = "transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 motion-reduce:transition-opacity motion-reduce:starting:scale-100";

pub const CHIP: &str = "hairline-ring ring-foreground/15 shrink-0 rounded-md";

pub fn fill_style_of(color: Color) -> String {
    let css = color.css();
    format!("background:{css}")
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
