//! Shadows, gradients and masks.

use super::color::{css_color, faded, is_transparent};
use super::context::Context;
use super::length::{Expr, Length, parse_length};
use super::text::{call, float, split_outside, words};

/// Tailwind's shadows: down, blur, spread, opacity.
const PRESETS: [(&str, &[[f32; 4]]); 7] = [
    ("2xs", &[[1.0, 0.0, 0.0, 0.05]]),
    ("xs", &[[1.0, 2.0, 0.0, 0.05]]),
    ("sm", &[[1.0, 3.0, 0.0, 0.1], [1.0, 2.0, -1.0, 0.1]]),
    ("md", &[[4.0, 6.0, -1.0, 0.1], [2.0, 4.0, -2.0, 0.1]]),
    ("lg", &[[10.0, 15.0, -3.0, 0.1], [4.0, 6.0, -4.0, 0.1]]),
    ("xl", &[[20.0, 25.0, -5.0, 0.1], [8.0, 10.0, -6.0, 0.1]]),
    ("2xl", &[[25.0, 50.0, -12.0, 0.25]]),
];

pub fn is_shadow_preset(name: &str) -> bool {
    PRESETS.iter().any(|(known, _)| *known == name)
}

/// A named shadow in another colour, for `shadow-lg shadow-black/8`.
pub fn tinted_shadow(name: &str, color: &Expr) -> Option<Expr> {
    let (_, layers) = PRESETS.iter().find(|(known, _)| *known == name)?;
    let layers = layers.iter().map(|[down, blur, spread, _]| Layer {
        x: Length::default(),
        y: Length::px(*down),
        blur: Length::px(*blur),
        spread: Length::px(*spread),
        color: color.clone(),
        is_inset: false,
    });
    Some(shadow_list(layers.collect()))
}

struct Layer {
    x: Length,
    y: Length,
    blur: Length,
    spread: Length,
    color: Expr,
    is_inset: bool,
}

impl Layer {
    fn code(&self) -> String {
        let x = self.x.pixels_code().code;
        let y = self.y.pixels_code().code;
        let mut code = format!("BoxShadow::new({x}, {y}, {})", self.color.code);
        let is_blurred = self.blur != Length::default();
        if is_blurred {
            code.push_str(&format!(".blur_radius({})", self.blur.pixels_code().code));
        }
        let is_spread = self.spread != Length::default();
        if is_spread {
            code.push_str(&format!(
                ".spread_radius({})",
                self.spread.pixels_code().code
            ));
        }
        if self.is_inset {
            code.push_str(".inset()");
        }
        code
    }

    fn is_lazy(&self) -> bool {
        let lengths = [&self.x, &self.y, &self.blur, &self.spread];
        let has_lazy_length = lengths.iter().any(|length| length.pixels_code().lazy);
        self.color.lazy || has_lazy_length
    }
}

fn shadow_list(layers: Vec<Layer>) -> Expr {
    let lazy = layers.iter().any(Layer::is_lazy);
    let codes: Vec<String> = layers.iter().map(Layer::code).collect();
    Expr {
        code: format!("shadow_css(&[{}])", codes.join(", ")),
        lazy,
    }
}

/// `0 1px 2px rgb(0 0 0/0.04), inset 0 1px 0 white`, in the same order.
pub fn css_shadow(text: &str, context: &Context) -> Option<Expr> {
    let text = context.resolved(text);
    let mut layers = Vec::new();
    for part in split_outside(&text, ',') {
        layers.push(layer(part, context)?);
    }
    Some(shadow_list(layers))
}

fn layer(text: &str, context: &Context) -> Option<Layer> {
    let mut lengths = Vec::new();
    let mut color = Expr::now("theme().foreground");
    let mut is_inset = false;
    for word in words(text) {
        if word == "inset" {
            is_inset = true;
            continue;
        }
        let is_whole = lengths.len() == 4;
        let length = parse_length(word, context).filter(|_| !is_whole && !is_color(word));
        match length {
            Some(length) => lengths.push(length),
            None => color = css_color(word, context)?,
        }
    }
    let is_mixed = lengths.iter().any(|length| length.code().is_none());
    if lengths.len() < 2 || is_mixed {
        return None;
    }
    lengths.resize(4, Length::default());
    let mut lengths = lengths.into_iter();
    Some(Layer {
        x: lengths.next()?,
        y: lengths.next()?,
        blur: lengths.next()?,
        spread: lengths.next()?,
        color,
        is_inset,
    })
}

/// A variable can be either: only the theme's lengths and sums are lengths here.
fn is_color(word: &str) -> bool {
    let is_variable = word.starts_with("var(");
    let is_known_length = word.contains("--hairline") || word.contains("--radius");
    is_variable && !is_known_length
}

/// The degrees of `to right` or of `110deg`.
pub fn degrees(text: &str) -> Option<f32> {
    let degrees = match text.trim() {
        "to top" | "to-t" => 0.0,
        "to top right" | "to right top" | "to-tr" => 45.0,
        "to right" | "to-r" => 90.0,
        "to bottom right" | "to right bottom" | "to-br" => 135.0,
        "to bottom" | "to-b" => 180.0,
        "to bottom left" | "to left bottom" | "to-bl" => 225.0,
        "to left" | "to-l" => 270.0,
        "to top left" | "to left top" | "to-tl" => 315.0,
        other => other.strip_suffix("deg")?.parse().ok()?,
    };
    Some(degrees)
}

/// One gradient, or several of them, the first one on top.
pub fn css_gradients(text: &str, context: &Context) -> Option<Expr> {
    let text = context.resolved(text);
    let mut codes = Vec::new();
    let mut lazy = false;
    for part in split_outside(&text, ',') {
        let gradient = css_gradient(part.trim(), context)?;
        lazy = lazy || gradient.lazy;
        codes.push(gradient.code);
    }
    Some(Expr {
        code: codes.join("."),
        lazy,
    })
}

fn css_gradient(text: &str, context: &Context) -> Option<Expr> {
    let (name, arguments) = call(text)?;
    let mut parts = split_outside(arguments, ',');
    match name {
        "linear-gradient" => {
            let angle = degrees(parts.first()?);
            if angle.is_some() {
                parts.remove(0);
            }
            let stops = stops(&parts, context)?;
            let angle = float(angle.unwrap_or(180.0));
            Some(Expr {
                code: format!("gradient({angle}, &[{}])", stops.code),
                lazy: stops.lazy,
            })
        }
        "radial-gradient" => {
            let first = parts.first()?.trim();
            let has_shape = first.contains(" at ") || first.starts_with("closest-side");
            let shape = if has_shape {
                parts.remove(0).trim()
            } else {
                "circle at center"
            };
            let (center, radius) = radial_shape(shape)?;
            let stops = stops(&parts, context)?;
            let center = pair(center);
            let radius = pair(radius);
            Some(Expr {
                code: format!(
                    "radial(RadialGradient {{ center: {center}, radius: {radius}, stops: vec![{}] }})",
                    stops.code
                ),
                lazy: stops.lazy,
            })
        }
        _ => None,
    }
}

fn pair((first, second): (f32, f32)) -> String {
    format!("({}, {})", float(first), float(second))
}

type Shares = (f32, f32);

fn radial_shape(text: &str) -> Option<(Shares, Shares)> {
    let is_closest = text.starts_with("closest-side");
    let (size, place) = match text.split_once(" at ") {
        Some((size, place)) => (size.trim(), place.trim()),
        None => (text, "center"),
    };
    let center = place_of(place)?;
    if is_closest {
        return Some((center, (0.5, 0.5)));
    }
    let sizes = words(size);
    if let [width, height] = sizes.as_slice() {
        return Some((center, (percent(width)?, percent(height)?)));
    }
    let (x, y) = center;
    let across = x.max(1.0 - x);
    let down = y.max(1.0 - y);
    let is_circle = size == "circle";
    let corner = if is_circle {
        across.hypot(down)
    } else {
        std::f32::consts::SQRT_2
    };
    let radius = if is_circle {
        (corner, corner)
    } else {
        (across * corner, down * corner)
    };
    Some((center, radius))
}

/// `50% 18%`, `center`, `left bottom`.
pub fn place_of(text: &str) -> Option<Shares> {
    let place = match text {
        "center" => (0.5, 0.5),
        "top" => (0.5, 0.0),
        "bottom" => (0.5, 1.0),
        "left" => (0.0, 0.5),
        "right" => (1.0, 0.5),
        "top left" | "left top" => (0.0, 0.0),
        "top right" | "right top" => (1.0, 0.0),
        "bottom left" | "left bottom" => (0.0, 1.0),
        "bottom right" | "right bottom" => (1.0, 1.0),
        other => {
            let parts = words(other);
            let [x, y] = parts.as_slice() else {
                return None;
            };
            (percent(x)?, percent(y)?)
        }
    };
    Some(place)
}

fn percent(text: &str) -> Option<f32> {
    let number: f32 = text.strip_suffix('%')?.parse().ok()?;
    Some(number / 100.0)
}

/// The stops as a list of pairs. A stop without a place is put between its neighbours.
fn stops(parts: &[&str], context: &Context) -> Option<Expr> {
    let mut stops: Vec<(Expr, Option<f32>)> = Vec::new();
    for part in parts {
        let words = words(part);
        let (color, places) = words.split_first()?;
        let color = css_color(color, context)?;
        if places.is_empty() {
            stops.push((color, None));
            continue;
        }
        for place in places {
            stops.push((color.clone(), Some(percent(place)?)));
        }
    }
    let is_gradient = stops.len() > 1;
    if !is_gradient {
        return None;
    }
    let places: Vec<Option<f32>> = stops.iter().map(|(_, place)| *place).collect();
    let places = spread(&places);
    let colors = stops.into_iter().map(|(color, _)| color);
    Some(stop_list(colors.zip(places).collect()))
}

/// A see-through stop takes the hue of its neighbour, or the blend turns grey.
pub fn stop_list(stops: Vec<(Expr, f32)>) -> Expr {
    let lazy = stops.iter().any(|(color, _)| color.lazy);
    let mut codes = Vec::new();
    for (index, (color, place)) in stops.iter().enumerate() {
        let before = stops[..index].iter().rev();
        let after = stops[index + 1..].iter();
        let hue = after
            .chain(before)
            .find(|(color, _)| !is_transparent(color));
        let color = match hue {
            Some((hue, _)) if is_transparent(color) => faded(hue, "0.0"),
            _ => color.clone(),
        };
        codes.push(format!("({}, {})", color.code, float(*place)));
    }
    Expr {
        code: codes.join(", "),
        lazy,
    }
}

fn spread(places: &[Option<f32>]) -> Vec<f32> {
    let last = places.len() - 1;
    let mut known: Vec<(usize, f32)> = Vec::new();
    for (index, place) in places.iter().enumerate() {
        let default = match index {
            0 => Some(0.0),
            _ if index == last => Some(1.0),
            _ => None,
        };
        if let Some(place) = place.or(default) {
            known.push((index, place));
        }
    }
    let mut result = Vec::new();
    for index in 0..places.len() {
        let before = known.iter().rev().find(|(place, _)| *place <= index);
        let after = known.iter().find(|(place, _)| *place >= index);
        let (Some((left, start)), Some((right, end))) = (before, after) else {
            continue;
        };
        let is_known = left == right;
        if is_known {
            result.push(*start);
            continue;
        }
        let share = (index - left) as f32 / (right - left) as f32;
        result.push(start + (end - start) * share);
    }
    result
}

/// `linear-gradient(to right, transparent, black 2rem, black calc(100% - 2rem), transparent)`.
/// One fade for each end that is see-through.
pub fn css_mask(text: &str, context: &Context) -> Option<Vec<Expr>> {
    let (name, arguments) = call(text.trim())?;
    if name != "linear-gradient" {
        return None;
    }
    let mut parts = split_outside(arguments, ',');
    let angle = degrees(parts.first()?);
    if angle.is_some() {
        parts.remove(0);
    }
    let (start, end) = match angle.unwrap_or(180.0) as u32 {
        0 => ("Bottom", "Top"),
        90 => ("Left", "Right"),
        180 => ("Top", "Bottom"),
        270 => ("Right", "Left"),
        _ => return None,
    };
    let mut stops = Vec::new();
    let last = parts.len().checked_sub(1)?;
    for (index, part) in parts.iter().enumerate() {
        let words = words(part);
        let (color, place) = words.split_first()?;
        let place = match place.first() {
            Some(place) => parse_length(place, context)?,
            None => Length::share(index as f32 / last as f32),
        };
        stops.push((*color == "transparent", place));
    }
    let mut fades = Vec::new();
    if let [(true, from), (false, to), ..] = stops.as_slice() {
        fades.push(fade(start, from.code()?, to.code()?));
    }
    if let [.., (false, to), (true, from)] = stops.as_slice() {
        fades.push(fade(end, from_end(from)?, from_end(to)?));
    }
    (!fades.is_empty()).then_some(fades)
}

/// A place counted from the start, counted from the end instead.
fn from_end(place: &Length) -> Option<Expr> {
    let mut rest = place.clone().negated();
    rest.share += 1.0;
    let is_end = rest.share.abs() < 0.0001;
    if is_end {
        rest.share = 0.0;
    }
    rest.code()
}

pub fn fade(side: &str, from: Expr, to: Expr) -> Expr {
    Expr {
        code: format!("mask_fade(Edge::{side}, {}, {})", from.code, to.code),
        lazy: from.lazy || to.lazy,
    }
}
