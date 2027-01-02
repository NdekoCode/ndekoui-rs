//! CSS declarations: `[clip-path:inset(0)]` in a class, `width: {percent}%` in an inline style.

use super::color::css_color;
use super::context::Context;
use super::grid;
use super::length::{Expr, Length, parse_length, parse_number};
use super::paint::{css_gradients, css_mask, css_shadow, place_of};
use super::scope::{Group, Op, wrapped};
use super::text::{argument, as_f32, call as function, cast, float, split_outside, words};
use super::utility::{
    Ops, Reading, border_width, box_ops, call, css_line_height, css_milliseconds, curve,
    flex_shorthand, font_size, letter_spacing, moves_of, origin, part, radius, ratio, stroke_width,
    translation,
};
use super::words::{property_means_nothing, word};

const PERCENT: f32 = 100.0;

pub fn declaration(property: &str, value: &str, context: &Context) -> Reading {
    let property = property.trim();
    if property_means_nothing(property) {
        return Reading::Nothing;
    }
    let value = context.resolved(value.trim());
    if let Some(name) = property.strip_prefix("--") {
        return match variable(&value, context) {
            Some(value) => {
                let expr = Expr {
                    code: format!("var(\"{name}\", {})", value.code),
                    lazy: value.lazy,
                };
                Reading::Ops(vec![call(&format!("--{name}"), "", 0, expr)])
            }
            None => Reading::Unknown,
        };
    }
    match ops(property, &value, context) {
        Some(ops) => Reading::Ops(ops),
        None => Reading::Unknown,
    }
}

/// A variable's value can be a colour, a length or a number.
fn variable(value: &str, context: &Context) -> Option<Expr> {
    if let Some(expression) = argument(value) {
        return Some(Expr::now(expression));
    }
    if let Some(color) = css_color(value, context) {
        return Some(color);
    }
    if let Some(number) = parse_number(value, context) {
        return Some(number);
    }
    parse_length(value, context)?.code()
}

fn alone(slot: &str, expr: Expr) -> Ops {
    Some(vec![call(slot, "", 0, expr)])
}

fn ops(property: &str, value: &str, context: &Context) -> Ops {
    if let Some(class) = box_class(property) {
        return sides(class, value, context);
    }
    match property {
        "display" | "position" | "visibility" | "flex-direction" | "align-items"
        | "justify-content" | "overflow" | "white-space" | "text-align" | "font-weight" => {
            keyword(property, value)
        }
        "flex" => flex_shorthand(value, context),
        "flex-grow" => {
            let grow = parse_number(value, context)?;
            Some(vec![call("grow", "flex", 1, wrapped("flex_grow", &grow))])
        }
        "opacity" => alone(
            "opacity",
            wrapped("opacity", &parse_number(value, context)?),
        ),
        "color" => alone(
            "text_color",
            wrapped("text_color", &css_color(value, context)?),
        ),
        "background" | "background-color" => {
            if value.contains("-gradient(") {
                return alone("background", css_gradients(value, context)?);
            }
            alone("background", wrapped("bg", &css_color(value, context)?))
        }
        "background-image" => alone("background", css_gradients(value, context)?),
        "border-color" => alone(
            "border_color",
            wrapped("border_color", &css_color(value, context)?),
        ),
        "border-width" => border_width("", &parse_length(value, context)?.absolute_code()),
        "border-radius" => corner("rounded", 0, value, context),
        "border-top-left-radius" => corner("rounded_tl", 2, value, context),
        "border-top-right-radius" => corner("rounded_tr", 2, value, context),
        "border-bottom-left-radius" => corner("rounded_bl", 2, value, context),
        "border-bottom-right-radius" => corner("rounded_br", 2, value, context),
        "box-shadow" => {
            if value == "none" {
                return alone("shadow", Expr::now("shadow_none()"));
            }
            alone("shadow", css_shadow(value, context)?)
        }
        "font-size" => Some(vec![part(Group::Text, "size", font_size(value, context)?)]),
        "line-height" => {
            let leading = css_line_height(value, context)?;
            Some(vec![part(Group::Text, "leading", leading)])
        }
        "letter-spacing" => letter_spacing(value),
        "z-index" => alone("z", integer("z", value)?),
        "order" => alone("order", integer("order", value)?),
        "aspect-ratio" => alone("aspect", aspect(value)?),
        "fill" => alone("fill", wrapped("fill", &css_color(value, context)?)),
        "stroke" => alone("stroke", wrapped("stroke", &css_color(value, context)?)),
        "stroke-width" => {
            let width = stroke_width(value, context)?.pixels_code();
            alone("stroke_width", wrapped("stroke_width", &width))
        }
        "stroke-dasharray" => alone("stroke_dash", dashes(value, context)?),
        "stroke-dashoffset" => {
            let offset = parse_number(value.trim_end_matches("px"), context)?;
            alone("stroke_offset", wrapped("stroke_offset", &offset))
        }
        _ => placed(property, value, context),
    }
}

fn placed(property: &str, value: &str, context: &Context) -> Ops {
    match property {
        "grid-template-columns" => alone("cols", grid::template(value, "cols", context)?),
        "grid-template-rows" => alone("rows", grid::template(value, "rows", context)?),
        "grid-column" => placement(value, "col"),
        "grid-row" => placement(value, "row"),
        "grid-area" => {
            let parts = split_outside(value, '/');
            let mut ops = placement(parts.first()?, "row")?;
            ops.extend(placement(parts.get(1)?, "col")?);
            Some(ops)
        }
        "transform" => transform(value, context),
        "translate" => {
            let parts = words(value);
            let mut ops = Vec::new();
            for (axis, part) in ["x", "y"].into_iter().zip(parts) {
                ops.push(translation(axis, &parse_length(part, context)?)?);
            }
            Some(ops)
        }
        "scale" => scale(value, context),
        "rotate" => alone("rotate", wrapped("rotate", &parse_number(value, context)?)),
        "text-decoration-color" => {
            let color = wrapped("text_decoration_color", &css_color(value, context)?);
            Some(vec![call("decoration_color", "decoration", 1, color)])
        }
        "transition" => transition(value, context),
        "transform-origin" => alone("origin", origin(place_of(value)?)),
        "transition-duration" => {
            let duration = css_milliseconds(value, context)?;
            Some(vec![part(Group::Transition, "duration", duration)])
        }
        "transition-delay" | "animation-delay" | "animation-duration" => {
            let method = property.replace('-', "_");
            alone(
                &method,
                wrapped(&method, &css_milliseconds(value, context)?),
            )
        }
        "transition-timing-function" => {
            let curve = Expr::now(curve(value)?);
            Some(vec![part(Group::Transition, "curve", curve)])
        }
        "transition-property" => {
            let moves = Expr::now(moves_of(value)?);
            Some(vec![part(Group::Transition, "moves", moves)])
        }
        "animation-play-state" => {
            let is_paused = value == "paused";
            if !is_paused {
                return None;
            }
            alone("animation_paused", Expr::now("animation_paused()"))
        }
        "animation" => {
            let is_none = value == "none";
            if !is_none {
                return None;
            }
            alone("animate", Expr::now("animate(Animation::None)"))
        }
        "filter" | "backdrop-filter" => blur(property, value, context),
        "clip-path" => alone("clip", clip(value, context)?),
        "mask-image" => mask(value, context),
        "container-type" => alone("container", Expr::now("container()")),
        _ => None,
    }
}

/// The class that sets the same box property.
fn box_class(property: &str) -> Option<&'static str> {
    let class = match property {
        "width" | "inline-size" => "w",
        "height" | "block-size" => "h",
        "min-width" => "min-w",
        "min-height" => "min-h",
        "max-width" => "max-w",
        "max-height" => "max-h",
        "top" | "inset-block-start" => "top",
        "bottom" | "inset-block-end" => "bottom",
        "left" | "inset-inline-start" => "left",
        "right" | "inset-inline-end" => "right",
        "inset" => "inset",
        "inset-inline" => "inset-x",
        "inset-block" => "inset-y",
        "margin" => "m",
        "margin-top" => "mt",
        "margin-bottom" => "mb",
        "margin-left" | "margin-inline-start" => "ml",
        "margin-right" | "margin-inline-end" => "mr",
        "margin-inline" => "mx",
        "margin-block" => "my",
        "padding" => "p",
        "padding-top" => "pt",
        "padding-bottom" => "pb",
        "padding-left" | "padding-inline-start" => "pl",
        "padding-right" | "padding-inline-end" => "pr",
        "padding-inline" => "px",
        "padding-block" => "py",
        "gap" => "gap",
        "column-gap" => "gap-x",
        "row-gap" => "gap-y",
        "flex-basis" => "basis",
        _ => return None,
    };
    Some(class)
}

/// One to four values, as `margin: 0 auto` has them.
fn sides(class: &str, value: &str, context: &Context) -> Ops {
    let mut lengths = Vec::new();
    for word in words(value) {
        lengths.push(parse_length(word, context)?);
    }
    if let [length] = lengths.as_slice() {
        return box_ops(class, length);
    }
    let names: [&str; 4] = match class {
        "m" => ["mt", "mr", "mb", "ml"],
        "p" => ["pt", "pr", "pb", "pl"],
        "inset" => ["top", "right", "bottom", "left"],
        _ => return None,
    };
    let [top, right, bottom, left] = match lengths.as_slice() {
        [y, x] => [y, x, y, x],
        [top, x, bottom] => [top, x, bottom, x],
        [top, right, bottom, left] => [top, right, bottom, left],
        _ => return None,
    };
    let mut ops = Vec::new();
    for (name, length) in names.into_iter().zip([top, right, bottom, left]) {
        ops.extend(box_ops(name, length)?);
    }
    Some(ops)
}

/// The class with the same meaning as `display: flex` and the like.
fn keyword(property: &str, value: &str) -> Ops {
    let class = match (property, value) {
        ("display", "none") => "hidden".to_string(),
        ("visibility", "hidden") => "invisible".to_string(),
        ("display" | "position" | "visibility", _) => value.to_string(),
        ("flex-direction", _) => format!("flex-{}", value.replace("column", "col")),
        ("align-items", _) => format!("items-{}", value.trim_start_matches("flex-")),
        ("justify-content", _) => {
            let place = value.trim_start_matches("flex-");
            format!("justify-{}", place.trim_start_matches("space-"))
        }
        ("overflow", _) => format!("overflow-{value}"),
        ("white-space", _) => format!("whitespace-{value}"),
        ("text-align", _) => format!("text-{value}"),
        ("font-weight", "400") => "font-normal".to_string(),
        ("font-weight", "500") => "font-medium".to_string(),
        ("font-weight", "600") => "font-semibold".to_string(),
        ("font-weight", "700") => "font-bold".to_string(),
        _ => return None,
    };
    let (_, code, slot, family, rank) = word(&class)?;
    Some(vec![call(slot, family, *rank, Expr::now(*code))])
}

fn corner(method: &'static str, rank: u8, value: &str, context: &Context) -> Ops {
    if let Some(expression) = argument(value) {
        let expr = Expr::now(format!("{method}({expression})"));
        return Some(vec![call(method, "rounded", rank, expr)]);
    }
    let expr = radius(method, value, context)?;
    Some(vec![call(method, "rounded", rank, expr)])
}

fn integer(method: &str, value: &str) -> Option<Expr> {
    if let Some(expression) = argument(value) {
        let number = cast(expression, "i32");
        return Some(Expr::now(format!("{method}({number})")));
    }
    let number: i32 = value.parse().ok()?;
    Some(Expr::now(format!("{method}({number})")))
}

fn aspect(value: &str) -> Option<Expr> {
    if let Some(expression) = argument(value) {
        let ratio = as_f32(expression);
        return Some(Expr::now(format!("aspect_ratio({ratio})")));
    }
    ratio(value)
}

/// `4 5`, `{length} 100`, `none`.
fn dashes(value: &str, context: &Context) -> Option<Expr> {
    if value == "none" {
        return Some(Expr::now("stroke_dash(&[])"));
    }
    let plain = value.replace(',', " ");
    let mut codes = Vec::new();
    let mut lazy = false;
    for word in words(&plain) {
        let number = parse_number(word.trim_end_matches("px"), context)?;
        lazy = lazy || number.lazy;
        codes.push(number.code);
    }
    Some(Expr {
        code: format!("stroke_dash(&[{}])", codes.join(", ")),
        lazy,
    })
}

fn placement(value: &str, axis: &'static str) -> Ops {
    let calls = grid::placement(value, axis)?;
    let ops = calls
        .into_iter()
        .map(|(slot, rank, expr)| call(&slot, axis, rank, expr));
    Some(ops.collect())
}

/// `0.5`, `50%`, `{progress}% 1`.
fn scale(value: &str, context: &Context) -> Ops {
    let parts = words(value);
    if let [both] = parts.as_slice() {
        return alone("scale", wrapped("scale", &factor(both, context)?));
    }
    let [across, down] = parts.as_slice() else {
        return None;
    };
    let across = wrapped("scale_x", &factor(across, context)?);
    let down = wrapped("scale_y", &factor(down, context)?);
    Some(vec![
        call("scale_x", "scale", 1, across),
        call("scale_y", "scale", 1, down),
    ])
}

fn factor(text: &str, context: &Context) -> Option<Expr> {
    parse_number(text, context).or_else(|| share(text, context))
}

/// `opacity 200ms ease-out 40ms, scale 150ms`. The parts share one pace: the first curve and delay,
/// the longest duration.
fn transition(value: &str, context: &Context) -> Ops {
    if value == "none" {
        return alone("no_transition", Expr::now("no_transition()"));
    }
    let mut properties = Vec::new();
    let mut durations = Vec::new();
    let mut delay = None;
    let mut pace = None;
    for part in split_outside(value, ',') {
        let words = words(part);
        let (property, rest) = words.split_first()?;
        properties.push(*property);
        let mut has_duration = false;
        for word in rest {
            if let Some(known) = curve(word) {
                pace.get_or_insert(known);
                continue;
            }
            let is_time = word.ends_with('s');
            if !is_time {
                pace.get_or_insert(argument(word)?.to_string());
                continue;
            }
            if has_duration {
                delay.get_or_insert(css_milliseconds(word, context)?);
                continue;
            }
            has_duration = true;
            durations.push(*word);
        }
    }
    let moves = Expr::now(moves_of(&properties.join(","))?);
    let duration = css_milliseconds(&durations.join(","), context)?;
    let mut ops = vec![
        part(Group::Transition, "moves", moves),
        part(Group::Transition, "duration", duration),
    ];
    if let Some(pace) = pace {
        ops.push(part(Group::Transition, "curve", Expr::now(pace)));
    }
    if let Some(delay) = delay {
        let delay = wrapped("transition_delay", &delay);
        ops.push(call("transition_delay", "", 0, delay));
    }
    Some(ops)
}

/// `translate(-50%, 4px) scale({scale}) rotate(12deg)`. Turns out of the plane are not known.
fn transform(value: &str, context: &Context) -> Ops {
    let mut ops: Vec<Op> = Vec::new();
    if value == "none" {
        return Some(ops);
    }
    for word in words(value) {
        let (name, arguments) = function(word)?;
        let parts = split_outside(arguments, ',');
        let first = parts.first()?;
        match name {
            "translateX" => ops.push(translation("x", &parse_length(first, context)?)?),
            "translateY" => ops.push(translation("y", &parse_length(first, context)?)?),
            "translate" | "translate3d" => {
                ops.push(translation("x", &parse_length(first, context)?)?);
                if let Some(second) = parts.get(1) {
                    ops.push(translation("y", &parse_length(second, context)?)?);
                }
            }
            "scale" | "rotate" => {
                let number = parse_number(first, context)?;
                ops.push(call(name, "", 0, wrapped(name, &number)));
            }
            "scaleX" | "scaleY" => {
                let method = if name == "scaleX" {
                    "scale_x"
                } else {
                    "scale_y"
                };
                let number = parse_number(first, context)?;
                ops.push(call(method, "scale", 1, wrapped(method, &number)));
            }
            "rotateZ" => {
                let number = parse_number(first, context)?;
                ops.push(call("rotate", "", 0, wrapped("rotate", &number)));
            }
            _ => return None,
        }
    }
    Some(ops)
}

fn blur(property: &str, value: &str, context: &Context) -> Ops {
    let is_backdrop = property == "backdrop-filter";
    let method = if is_backdrop { "backdrop_blur" } else { "blur" };
    if value == "none" {
        return alone(method, Expr::now(format!("{method}(px(0.0))")));
    }
    let (name, radius) = function(value)?;
    if name != "blur" {
        return None;
    }
    let radius = parse_length(radius, context)?.pixels_code();
    alone(method, wrapped(method, &radius))
}

/// `inset(0 100% 0 0)`: how much of each side is cut, as shares of the box.
fn clip(value: &str, context: &Context) -> Option<Expr> {
    if value == "none" {
        return Some(Expr::now("clip(0.0, 0.0, 0.0, 0.0)"));
    }
    let (name, arguments) = function(value)?;
    if name != "inset" {
        return None;
    }
    let mut shares = Vec::new();
    for word in words(arguments) {
        shares.push(share(word, context)?);
    }
    let [top, right, bottom, left] = match shares.as_slice() {
        [all] => [all, all, all, all],
        [y, x] => [y, x, y, x],
        [top, x, bottom] => [top, x, bottom, x],
        [top, right, bottom, left] => [top, right, bottom, left],
        _ => return None,
    };
    let lazy = shares.iter().any(|share| share.lazy);
    Some(Expr {
        code: format!(
            "clip({}, {}, {}, {})",
            top.code, right.code, bottom.code, left.code
        ),
        lazy,
    })
}

fn share(word: &str, context: &Context) -> Option<Expr> {
    if let Some(percent) = word.strip_suffix('%')
        && let Ok(percent) = percent.parse::<f32>()
    {
        return Some(Expr::now(float(percent / PERCENT)));
    }
    let length = parse_length(word, context)?;
    let is_nothing = length == Length::default();
    let has_pixels = length.px != 0.0 || length.rem != 0.0;
    if is_nothing {
        return Some(Expr::now("0.0"));
    }
    if has_pixels || length.is_mixed() {
        return None;
    }
    let share = length.share_code();
    let is_free = share.code != "0.0";
    is_free.then_some(share)
}

fn mask(value: &str, context: &Context) -> Ops {
    if value == "none" {
        return alone("mask", Expr::now("no_mask()"));
    }
    let fades = css_mask(value, context)?;
    let ops = fades
        .into_iter()
        .enumerate()
        .map(|(index, fade)| call(&format!("mask_{index}"), "", 0, fade));
    Some(ops.collect())
}
