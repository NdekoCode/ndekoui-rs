//! CSS colours as Rust expressions of type `Hsla`.

use super::context::{Context, theme_color, variable_name};
use super::length::Expr;
use super::text::{argument, call, float, free_value, matching, split_outside, words};

const FULL: f32 = 255.0;

/// A colour as a class names it: `primary`, `primary/10`, `[#fff]/50`, `(--tone)`.
pub fn named_color(name: &str, context: &Context) -> Option<Expr> {
    let pieces = split_outside(name, '/');
    let (base, share) = match pieces.as_slice() {
        [base] => (*base, None),
        [base, share] => (*base, Some(share_of(share)?)),
        _ => return None,
    };
    let color = base_color(base, context)?;
    let Some(share) = share else {
        return Some(color);
    };
    let is_whole = share == 1.0;
    if is_whole {
        return Some(color);
    }
    Some(faded(&color, &float(share)))
}

/// `10`, `[0.03]`, `[3%]`.
fn share_of(text: &str) -> Option<f32> {
    let Some(inner) = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    else {
        let percent: f32 = text.parse().ok()?;
        return Some(percent / 100.0);
    };
    alpha(inner)
}

fn alpha(text: &str) -> Option<f32> {
    let text = text.trim();
    if let Some(percent) = text.strip_suffix('%') {
        let percent: f32 = percent.parse().ok()?;
        return Some(percent / 100.0);
    }
    text.parse().ok()
}

fn base_color(base: &str, context: &Context) -> Option<Expr> {
    if let Some(value) = free_value(base) {
        let value = value.strip_prefix("color:").unwrap_or(&value).to_string();
        return css_color(&value, context);
    }
    let is_redefined = context.defined(base).is_some();
    if is_redefined {
        return css_color(&format!("var(--{base})"), context);
    }
    let neutral = match base {
        "neutral-200" => Some("rgb(229 229 229)"),
        "neutral-300" => Some("rgb(212 212 212)"),
        "neutral-400" => Some("rgb(161 161 161)"),
        _ => None,
    };
    if let Some(css) = neutral {
        return css_color(css, context);
    }
    keyword(base).or_else(|| theme_color(base).map(Expr::now))
}

fn keyword(name: &str) -> Option<Expr> {
    let expr = match name {
        "white" => Expr::now("white()"),
        "black" => Expr::now("black()"),
        "transparent" => Expr::now("transparent_black()"),
        "current" | "currentcolor" | "currentColor" => Expr::lazy("vars.current()"),
        "CanvasText" => Expr::now("theme().foreground"),
        _ => return None,
    };
    Some(expr)
}

pub fn is_transparent(color: &Expr) -> bool {
    color.code == "transparent_black()"
}

/// A colour as CSS writes it.
pub fn css_color(text: &str, context: &Context) -> Option<Expr> {
    let text = context.resolved(text.trim());
    let text = text.as_str();
    if let Some(expression) = argument(text) {
        return Some(Expr::now(expression));
    }
    if let Some(color) = keyword(text) {
        return Some(color);
    }
    if let Some(hex) = text.strip_prefix('#') {
        return hex_color(hex);
    }
    let (name, arguments) = call(text)?;
    match name {
        "var" => variable(arguments, context),
        "color-mix" => color_mix(arguments, context),
        "rgb" | "rgba" => {
            let (numbers, alpha) = channels(arguments)?;
            solid(numbers, alpha)
        }
        "hsl" | "hsla" => {
            let (numbers, alpha) = channels(arguments)?;
            let [hue, saturation, lightness] = numbers;
            let code = format!(
                "hsla({} / 360.0, {}, {}, {})",
                float(hue),
                float(saturation / 100.0),
                float(lightness / 100.0),
                float(alpha)
            );
            Some(Expr::now(code))
        }
        "oklch" => {
            let (numbers, alpha) = channels(arguments)?;
            solid(oklch_to_rgb(numbers), alpha)
        }
        _ => None,
    }
}

fn variable(arguments: &str, context: &Context) -> Option<Expr> {
    let name = variable_name(arguments);
    if let Some(code) = theme_color(name) {
        return Some(Expr::now(code));
    }
    let fallback = split_outside(arguments, ',')
        .get(1..)
        .map(|rest| rest.join(","));
    let fallback = fallback.filter(|value| !value.trim().is_empty());
    let code = match fallback {
        Some(value) => {
            let fallback = css_color(&value, context)?;
            format!("vars.color_or(\"{name}\", {})", fallback.code)
        }
        None => format!("vars.color(\"{name}\")"),
    };
    Some(Expr::lazy(code))
}

/// The three channels and the alpha of `rgb(0 0 0 / 0.04)` or `rgb(0, 0, 0, 0.04)`.
fn channels(arguments: &str) -> Option<([f32; 3], f32)> {
    let plain = arguments.replace([',', '/'], " ");
    let parts = words(&plain);
    let mut numbers = [0.0; 3];
    for (number, part) in numbers.iter_mut().zip(&parts) {
        let part = part.trim_end_matches("deg");
        *number = part.trim_end_matches('%').parse().ok()?;
    }
    let is_complete = parts.len() >= numbers.len();
    if !is_complete {
        return None;
    }
    let alpha = match parts.get(3) {
        Some(part) => alpha(part)?,
        None => 1.0,
    };
    Some((numbers, alpha))
}

fn solid(channels: [f32; 3], alpha: f32) -> Option<Expr> {
    let is_opaque = alpha == 1.0;
    let is_black = channels == [0.0; 3];
    let is_white = channels == [FULL; 3];
    let base = if is_black {
        "black()".to_string()
    } else if is_white {
        "white()".to_string()
    } else {
        let [red, green, blue] = channels.map(|channel| channel.round() as u8);
        format!("Hsla::from(rgb(0x{red:02x}{green:02x}{blue:02x}))")
    };
    if is_opaque {
        return Some(Expr::now(base));
    }
    Some(Expr::now(format!("{base}.opacity({})", float(alpha))))
}

fn hex_color(hex: &str) -> Option<Expr> {
    let is_short = hex.len() == 3 || hex.len() == 4;
    let hex = if is_short {
        hex.chars().flat_map(|digit| [digit, digit]).collect()
    } else {
        hex.to_string()
    };
    let byte = |start: usize| -> Option<f32> {
        let digits = hex.get(start..start + 2)?;
        let value = u8::from_str_radix(digits, 16).ok()?;
        Some(f32::from(value))
    };
    let channels = [byte(0)?, byte(2)?, byte(4)?];
    let alpha = match byte(6) {
        Some(value) => value / FULL,
        None => 1.0,
    };
    solid(channels, alpha)
}

fn color_mix(arguments: &str, context: &Context) -> Option<Expr> {
    let parts = split_outside(arguments, ',');
    let [_, first, second] = parts.as_slice() else {
        return None;
    };
    let (first, first_share) = mix_part(first)?;
    let (second, second_share) = mix_part(second)?;
    let share = match (first_share, second_share) {
        (Some(share), _) => share,
        (None, Some(share)) => complement(&share),
        (None, None) => "0.5".to_string(),
    };
    let first = css_color(&first, context)?;
    let second = css_color(&second, context)?;
    if is_transparent(&second) {
        return Some(faded(&first, &share));
    }
    if is_transparent(&first) {
        return Some(faded(&second, &complement(&share)));
    }
    Some(Expr {
        code: format!("mix({}, {}, {share})", first.code, second.code),
        lazy: first.lazy || second.lazy,
    })
}

fn complement(share: &str) -> String {
    match share.parse::<f32>() {
        Ok(share) => float(1.0 - share),
        Err(_) => format!("1.0 - {share}"),
    }
}

/// `var(--primary) 35%` or `35% red`: the colour and its share.
fn mix_part(text: &str) -> Option<(String, Option<String>)> {
    let mut color = None;
    let mut share = None;
    for word in words(text) {
        let Some(percent) = word.strip_suffix('%') else {
            color = Some(word.to_string());
            continue;
        };
        share = match argument(percent) {
            Some(expression) => Some(format!("{} / 100.0", super::text::as_f32(expression))),
            None => {
                let percent: f32 = percent.parse().ok()?;
                Some(float(percent / 100.0))
            }
        };
    }
    Some((color?, share))
}

/// The colour with only a share of its opacity left.
pub fn faded(color: &Expr, share: &str) -> Expr {
    if is_transparent(color) {
        return color.clone();
    }
    let is_erased = share == "0.0";
    let written = color.code.rfind(".opacity(").filter(|start| {
        let open = start + ".opacity".len();
        let is_last = matching(&color.code, open) == Some(color.code.len() - 1);
        is_erased && is_last
    });
    let base = match written {
        Some(end) => &color.code[..end],
        None => &color.code,
    };
    Expr {
        code: format!("{base}.opacity({share})"),
        lazy: color.lazy,
    }
}

fn oklch_to_rgb([lightness, chroma, hue]: [f32; 3]) -> [f32; 3] {
    let lightness = if lightness > 1.0 {
        lightness / 100.0
    } else {
        lightness
    };
    let angle = hue.to_radians();
    let a = chroma * angle.cos();
    let b = chroma * angle.sin();
    let long = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let medium = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let short = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let red = 4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short;
    let green = -1.268_438 * long + 2.609_757_4 * medium - 0.341_319_38 * short;
    let blue = -0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short;
    [red, green, blue].map(encoded)
}

fn encoded(linear: f32) -> f32 {
    let linear = linear.clamp(0.0, 1.0);
    let is_dark = linear <= 0.003_130_8;
    let value = if is_dark {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    value * FULL
}
