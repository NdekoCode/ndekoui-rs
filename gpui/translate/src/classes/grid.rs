//! `grid-template-*`: a plain count when the tracks are equal, a list of tracks otherwise.

use super::context::{Context, variable_name};
use super::length::{Expr, Length, parse_length};
use super::text::{argument, call, cast, float, split_outside, words};

const REM: f32 = 16.0;

/// The call for `grid-cols-[..]` (`axis` is `cols`) or `grid-rows-[..]` (`rows`).
pub fn template(text: &str, axis: &str, context: &Context) -> Option<Expr> {
    let text = text.trim();
    if let Some(expr) = repeated(text, axis, context) {
        return Some(expr);
    }
    let mut tracks = Vec::new();
    for word in words(text) {
        read_track(word, context, &mut tracks)?;
    }
    let first = tracks.first()?;
    let is_even = first == "Track::Fr(1.0)" && tracks.iter().all(|track| track == first);
    if is_even {
        return Some(Expr::now(format!("grid_{axis}({})", tracks.len())));
    }
    let method = if axis == "cols" {
        "grid_columns"
    } else {
        "grid_lines"
    };
    Some(Expr::now(format!("{method}(&[{}])", tracks.join(", "))))
}

/// `repeat({days}, 1fr)` and `repeat(auto-fill, minmax(9rem, 1fr))`: a count known later.
fn repeated(text: &str, axis: &str, context: &Context) -> Option<Expr> {
    let (name, arguments) = call(text)?;
    if name != "repeat" {
        return None;
    }
    let parts = split_outside(arguments, ',');
    let (count, track) = parts.split_first()?;
    let track = track.join(",");
    if let Some(expression) = argument(count.trim()) {
        let count = cast(expression, "u16");
        return Some(Expr::now(format!("grid_{axis}({count})")));
    }
    let is_fill = matches!(count.trim(), "auto-fill" | "auto-fit");
    if !is_fill {
        return None;
    }
    let (_, bounds) = call(track.trim())?;
    let least = split_outside(bounds, ',').first().copied()?;
    let least = parse_length(least, context)?.absolute_code();
    Some(Expr {
        code: format!("grid_fill({})", least.code),
        lazy: least.lazy,
    })
}

fn read_track(word: &str, context: &Context, tracks: &mut Vec<String>) -> Option<()> {
    if let Some(("repeat", arguments)) = call(word) {
        let parts = split_outside(arguments, ',');
        let (count, inner) = parts.split_first()?;
        let count: usize = count.trim().parse().ok()?;
        let inner = inner.join(",");
        for _ in 0..count {
            for word in words(&inner) {
                read_track(word, context, tracks)?;
            }
        }
        return Some(());
    }
    tracks.push(track(word, context)?);
    Some(())
}

fn track(word: &str, context: &Context) -> Option<String> {
    if let Some(fraction) = word.strip_suffix("fr") {
        let fraction: f32 = fraction.parse().ok()?;
        return Some(format!("Track::Fr({})", float(fraction)));
    }
    let fixed = match word {
        "auto" => Some("Track::Auto"),
        "min-content" => Some("Track::MinContent"),
        "max-content" => Some("Track::MaxContent"),
        _ => None,
    };
    if let Some(track) = fixed {
        return Some(track.to_string());
    }
    match call(word) {
        Some(("minmax", bounds)) => bounded(bounds, context),
        Some(("var", arguments)) => {
            let name = variable_name(arguments);
            Some(format!("Track::Var(\"{name}\")"))
        }
        _ => {
            let length = parse_length(word, context)?;
            let is_rem = length.rem != 0.0 && length.px == 0.0;
            if is_rem {
                return Some(format!("Track::Rem({})", float(length.rem)));
            }
            let is_px = length == Length::px(length.px);
            is_px.then(|| format!("Track::Px({})", float(length.px)))
        }
    }
}

fn bounded(bounds: &str, context: &Context) -> Option<String> {
    let parts = split_outside(bounds, ',');
    let [least, most] = parts.as_slice() else {
        return None;
    };
    let (least, most) = (least.trim(), most.trim());
    if least == "max-content" {
        return Some("Track::MaxContent".to_string());
    }
    let least = in_rems(least, context)?;
    let is_free = least == 0.0;
    let Some(fraction) = most.strip_suffix("fr") else {
        let most = in_rems(most, context)?;
        return Some(format!("Track::UpTo({})", float(most)));
    };
    let fraction: f32 = fraction.parse().ok()?;
    if is_free {
        return Some(format!("Track::Fr({})", float(fraction)));
    }
    Some(format!(
        "Track::AtLeast({}, {})",
        float(least),
        float(fraction)
    ))
}

fn in_rems(text: &str, context: &Context) -> Option<f32> {
    let length = parse_length(text, context)?;
    Some(length.rem + length.px / REM)
}

/// `1/-2`, `2 / 4`, `span 2`, `{column}`: the calls that place an element on the grid.
pub fn placement(text: &str, axis: &str) -> Option<Vec<(String, u8, Expr)>> {
    let mut calls = Vec::new();
    for (index, part) in split_outside(text, '/').into_iter().enumerate() {
        let part = part.trim();
        let end = if index == 0 { "start" } else { "end" };
        if part == "auto" {
            calls.push((
                format!("{axis}_{end}"),
                1,
                Expr::now(format!("{axis}_{end}_auto()")),
            ));
            continue;
        }
        if let Some(count) = part.strip_prefix("span ") {
            let count = line(count, "u16")?;
            calls.push((
                format!("{axis}_span"),
                0,
                Expr::now(format!("{axis}_span({count})")),
            ));
            continue;
        }
        let line = line(part, "i16")?;
        calls.push((
            format!("{axis}_{end}"),
            1,
            Expr::now(format!("{axis}_{end}({line})")),
        ));
    }
    Some(calls)
}

fn line(text: &str, kind: &str) -> Option<String> {
    let text = text.trim();
    if let Some(expression) = argument(text) {
        return Some(cast(expression, kind));
    }
    let number: i16 = text.parse().ok()?;
    Some(number.to_string())
}
