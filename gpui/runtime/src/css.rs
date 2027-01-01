//! Styles worked out as texts while the app runs: `css("transform:scaleX(0.4);opacity:0.5")`.
//! A style known in advance is written as a `Look` instead.

use gpui::prelude::*;
use gpui::{BoxShadow, DefiniteLength, Hsla, Length, Pixels, point, px, relative, rems};

use crate::look::{Curve, Look, Moves, vh, vw};
use crate::paint::{RadialGradient, mix};
use crate::theme::theme;

const REM: f32 = 16.0;

/// Splits outside of parentheses.
fn split_at(text: &str, separator: char) -> Vec<&str> {
    let mut depth = 0;
    let mut start = 0;
    let mut parts = Vec::new();
    for (at, letter) in text.char_indices() {
        match letter {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if letter == separator && depth == 0 => {
                parts.push(text[start..at].trim());
                start = at + letter.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts.retain(|part| !part.is_empty());
    parts
}

fn unit_of(text: &str) -> (f32, &str) {
    let end = text.find(|letter: char| letter.is_alphabetic() || letter == '%');
    let (number, unit) = text.split_at(end.unwrap_or(text.len()));
    (number.trim().parse().unwrap_or(0.0), unit)
}

/// A share of the box and an offset: `calc(-100% + 8px)` is `(-1.0, 8.0)`.
fn length(text: &str) -> (f32, Pixels) {
    let text = text.trim();
    let inside = text
        .strip_prefix("calc(")
        .and_then(|text| text.strip_suffix(')'));
    let Some(inside) = inside else {
        return plain_length(text);
    };
    let mut share = 0.0;
    let mut offset = px(0.0);
    let mut sign = 1.0;
    for word in inside.split_whitespace() {
        match word {
            "+" => sign = 1.0,
            "-" => sign = -1.0,
            word => {
                let (more_share, more_offset) = plain_length(word);
                share += more_share * sign;
                offset += more_offset * sign;
            }
        }
    }
    (share, offset)
}

fn plain_length(text: &str) -> (f32, Pixels) {
    let (number, unit) = unit_of(text);
    match unit {
        "%" => (number / 100.0, px(0.0)),
        "rem" | "em" => (0.0, px(number * REM)),
        "vw" => (0.0, vw(number)),
        "vh" => (0.0, vh(number)),
        "cqw" => (0.0, px(0.0)),
        _ => (0.0, px(number)),
    }
}

/// The percents of the container's width in a length: `calc(50cqw + 2px)` is `50.0`.
fn container_percent(text: &str) -> f32 {
    let inside = text
        .trim()
        .trim_start_matches("calc(")
        .trim_end_matches(')');
    let mut percent = 0.0;
    let mut sign = 1.0;
    for word in inside.split_whitespace() {
        match word {
            "+" => sign = 1.0,
            "-" => sign = -1.0,
            word => {
                let (number, unit) = unit_of(word);
                if unit == "cqw" {
                    percent += number * sign;
                }
            }
        }
    }
    percent
}

/// `40%`, `12px`, `1.5rem`, `auto`.
pub fn css_length(text: &str) -> Length {
    let text = text.trim();
    let (number, unit) = unit_of(text);
    match unit {
        "auto" => Length::Auto,
        "rem" => rems(number).into(),
        "%" => relative(number / 100.0).into(),
        _ => {
            let (_, offset) = length(text);
            offset.into()
        }
    }
}

/// The same, where `auto` has no meaning.
fn css_space(text: &str) -> DefiniteLength {
    match css_length(text) {
        Length::Definite(length) => length,
        Length::Auto => px(0.0).into(),
    }
}

fn hexadecimal(text: &str) -> Option<Hsla> {
    let digits = text.strip_prefix('#')?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        6 => Some(gpui::rgb(value).into()),
        8 => Some(gpui::rgba(value).into()),
        _ => None,
    }
}

/// A colour of the theme. What is not one is the colour of the text.
fn named_color(name: &str) -> Hsla {
    let theme = theme();
    match name {
        "background" => theme.background,
        "foreground" => theme.foreground,
        "card" => theme.card,
        "card-foreground" => theme.card_foreground,
        "popover" => theme.popover,
        "popover-foreground" => theme.popover_foreground,
        "primary" => theme.primary,
        "primary-foreground" => theme.primary_foreground,
        "secondary" => theme.secondary,
        "secondary-foreground" => theme.secondary_foreground,
        "muted" => theme.muted,
        "muted-foreground" => theme.muted_foreground,
        "accent" => theme.accent,
        "accent-foreground" => theme.accent_foreground,
        "destructive" => theme.destructive,
        "destructive-foreground" => theme.destructive_foreground,
        "border" => theme.border,
        "input" => theme.input,
        "ring" => theme.ring,
        "primary-ink" => theme.primary_ink,
        "destructive-ink" => theme.destructive_ink,
        "success" => theme.success,
        "success-foreground" => theme.success_foreground,
        "warning" => theme.warning,
        "warning-foreground" => theme.warning_foreground,
        "info" => theme.info,
        "info-foreground" => theme.info_foreground,
        "sidebar" => theme.sidebar,
        "sidebar-foreground" => theme.sidebar_foreground,
        "sidebar-primary" => theme.sidebar_primary,
        "sidebar-primary-foreground" => theme.sidebar_primary_foreground,
        "sidebar-accent" => theme.sidebar_accent,
        "sidebar-accent-foreground" => theme.sidebar_accent_foreground,
        "sidebar-border" => theme.sidebar_border,
        "sidebar-ring" => theme.sidebar_ring,
        "chart-1" => theme.chart_1,
        "chart-2" => theme.chart_2,
        "chart-3" => theme.chart_3,
        "chart-4" => theme.chart_4,
        "chart-5" => theme.chart_5,
        "series-1" => theme.series_1,
        "series-2" => theme.series_2,
        "series-3" => theme.series_3,
        "series-4" => theme.series_4,
        "series-5" => theme.series_5,
        _ => theme.foreground,
    }
}

/// `color-mix(in oklab, var(--warning) 16%, transparent)`
fn mixed(text: &str) -> Option<Hsla> {
    let inside = text.strip_prefix("color-mix(")?.strip_suffix(')')?;
    let [_, first, second] = split_at(inside, ',')[..] else {
        return None;
    };
    let (color, share) = split_stop(first);
    let (other, _) = split_stop(second);
    let share = share.unwrap_or(0.5);
    let color = css_color(color);
    let is_faded = other == "transparent";
    if is_faded {
        return Some(color.opacity(share));
    }
    Some(mix(color, css_color(other), share))
}

/// A colour and where it stands: `var(--primary) 40%`.
fn split_stop(text: &str) -> (&str, Option<f32>) {
    let words = split_at(text, ' ');
    let last = words.last().copied().unwrap_or(text);
    let is_placed = words.len() > 1 && last.ends_with('%');
    match is_placed {
        true => (text[..text.len() - last.len()].trim(), Some(ratio(last))),
        false => (text, None),
    }
}

/// `hsl(42 38% 93%)`, with commas or not, and `/ 0.5` when it lets the ground through.
fn hue_color(text: &str) -> Option<Hsla> {
    let inside = text.strip_prefix("hsl(")?.strip_suffix(')')?;
    let is_break = |letter: char| letter.is_whitespace() || letter == ',' || letter == '/';
    let mut parts = inside.split(is_break).filter(|part| !part.is_empty());
    let hue = degrees(parts.next()?) / 360.0;
    let saturation = ratio(parts.next()?);
    let lightness = ratio(parts.next()?);
    let alpha = parts.next().map_or(1.0, ratio);
    Some(gpui::hsla(hue, saturation, lightness, alpha))
}

fn rgb_color(text: &str) -> Option<Hsla> {
    let inside = text.strip_prefix("rgba(").or(text.strip_prefix("rgb("))?;
    let inside = inside.strip_suffix(')')?;
    let is_break = |letter: char| letter.is_whitespace() || letter == ',' || letter == '/';
    let mut parts = inside.split(is_break).filter(|part| !part.is_empty());
    let r = channel(parts.next()?);
    let g = channel(parts.next()?);
    let b = channel(parts.next()?);
    let a = parts.next().map_or(1.0, ratio);
    Some(gpui::Rgba { r, g, b, a }.into())
}

fn channel(text: &str) -> f32 {
    let (number, unit) = unit_of(text.trim());
    match unit {
        "%" => number / 100.0,
        _ => number / 255.0,
    }
}

/// `var(--success)`, `#3b82f6`, `currentColor`: the colours an item keeps as texts.
pub fn css_color(text: &str) -> Hsla {
    let text = text.trim();
    if let Some(color) = hexadecimal(text) {
        return color;
    }
    if let Some(color) = mixed(text) {
        return color;
    }
    if let Some(color) = hue_color(text) {
        return color;
    }
    if let Some(color) = rgb_color(text) {
        return color;
    }
    let name = text
        .strip_prefix("var(--")
        .and_then(|text| text.strip_suffix(')'))
        .unwrap_or(text);
    match name.trim_start_matches("color-") {
        "transparent" => gpui::transparent_black(),
        "white" => gpui::white(),
        "black" => gpui::black(),
        name => named_color(name),
    }
}

fn ratio(text: &str) -> f32 {
    let (number, unit) = unit_of(text.trim());
    match unit {
        "%" => number / 100.0,
        _ => number,
    }
}

fn degrees(text: &str) -> f32 {
    let (number, unit) = unit_of(text.trim());
    match unit {
        "turn" => number * 360.0,
        "rad" => number.to_degrees(),
        _ => number,
    }
}

fn moved_across(look: Look, text: &str) -> Look {
    let (share, offset) = length(text);
    let percent = container_percent(text);
    if percent == 0.0 {
        return look.translate_x_calc(share, offset);
    }
    look.using(move |look, vars| look.translate_x_calc(share, offset + vars.cqw(percent)))
}

fn moved_down(look: Look, text: &str) -> Look {
    let (share, offset) = length(text);
    let percent = container_percent(text);
    if percent == 0.0 {
        return look.translate_y_calc(share, offset);
    }
    look.using(move |look, vars| look.translate_y_calc(share, offset + vars.cqw(percent)))
}

fn moved(look: Look, values: &[&str]) -> Look {
    let look = moved_across(look, values.first().unwrap_or(&"0"));
    moved_down(look, values.get(1).unwrap_or(&"0"))
}

fn scaled(look: Look, values: &[&str]) -> Look {
    let across = ratio(values.first().unwrap_or(&"1"));
    let down = values.get(1).map_or(across, |down| ratio(down));
    look.scale_x(across).scale_y(down)
}

/// `translate(4px, 50%) scale(0.9) rotate(4deg)`
fn transformed(mut look: Look, value: &str) -> Look {
    let is_rest = value == "none";
    if is_rest {
        return look.translate(px(0.0), px(0.0)).scale(1.0).rotate(0.0);
    }
    for step in split_at(value, ' ') {
        let Some((name, inside)) = step.split_once('(') else {
            continue;
        };
        let inside = inside.strip_suffix(')').unwrap_or(inside);
        let values = split_at(inside, ',');
        look = match name {
            "translate" | "translate3d" => moved(look, &values),
            "translateX" => moved_across(look, inside),
            "translateY" => moved_down(look, inside),
            "scale" => scaled(look, &values),
            "scaleX" => look.scale_x(ratio(inside)),
            "scaleY" => look.scale_y(ratio(inside)),
            "rotate" | "rotateZ" => look.rotate(degrees(inside)),
            _ => look,
        };
    }
    look
}

fn moves_of(property: &str) -> Moves {
    match property {
        "all" => Moves::ALL,
        "opacity" => Moves::OPACITY,
        "transform" | "translate" | "scale" | "rotate" | "filter" => Moves::MOVE,
        "box-shadow" => Moves::SHADOW,
        "color" | "background-color" | "border-color" | "fill" | "stroke" => Moves::COLORS,
        _ => Moves::SIZE,
    }
}

/// A list has one value by property that moves: the look moves them all with the first.
fn first_of(value: &str) -> &str {
    split_at(value, ',').first().copied().unwrap_or(value)
}

fn milliseconds(text: &str) -> Option<u64> {
    let (number, unit) = unit_of(text);
    match unit {
        "ms" => Some(number.round() as u64),
        "s" => Some((number * 1000.0).round() as u64),
        _ => None,
    }
}

fn curve_of(text: &str) -> Option<Curve> {
    let named = match text {
        "linear" => Curve::Linear,
        "ease" => Curve::Default,
        "ease-in" => Curve::In,
        "ease-out" => Curve::Out,
        "ease-in-out" => Curve::InOut,
        "var(--ease-standard)" => Curve::Standard,
        "var(--ease-out-quint)" => Curve::OutQuint,
        "var(--ease-out-strong)" => Curve::OutStrong,
        "var(--ease-in-out-strong)" => Curve::InOutStrong,
        "var(--ease-drawer)" => Curve::Drawer,
        _ => {
            let inside = text.strip_prefix("cubic-bezier(")?.strip_suffix(')')?;
            let points: Vec<f32> = split_at(inside, ',').into_iter().map(ratio).collect();
            let [x1, y1, x2, y2] = points[..] else {
                return None;
            };
            Curve::Bezier(x1, y1, x2, y2)
        }
    };
    Some(named)
}

/// `opacity 200ms ease-out, transform 300ms cubic-bezier(..)`. A look has one pace: the longest.
fn glided(look: Look, value: &str) -> Look {
    let mut moves = Moves::NONE;
    let mut longest = 0;
    let mut wait = 0;
    let mut pace = Curve::Default;
    for one in split_at(value, ',') {
        let mut ms = None;
        let mut delay = 0;
        let mut curve = Curve::Default;
        for word in split_at(one, ' ') {
            match (milliseconds(word), curve_of(word), ms) {
                (Some(found), _, None) => ms = Some(found),
                (Some(found), _, Some(_)) => delay = found,
                (_, Some(found), _) => curve = found,
                _ if word == "none" => {}
                _ => moves |= moves_of(word),
            }
        }
        let ms = ms.unwrap_or(0);
        if ms >= longest {
            longest = ms;
            wait = delay;
            pace = curve;
        }
    }
    let glides = moves != Moves::NONE;
    if !glides {
        return look.no_transition();
    }
    look.transition(moves, longest, pace).transition_delay(wait)
}

fn dashes(value: &str) -> Vec<f32> {
    let parts = value.split([' ', ',']).filter(|part| !part.is_empty());
    parts.map(|part| unit_of(part).0).collect()
}

fn share_of(word: &str) -> f32 {
    match word {
        "left" | "top" => 0.0,
        "right" | "bottom" => 1.0,
        "center" => 0.5,
        word => ratio(word),
    }
}

fn anchored(look: Look, value: &str) -> Look {
    let words = split_at(value, ' ');
    let across = words.first().map_or(0.5, |word| share_of(word));
    let down = words.get(1).map_or(0.5, |word| share_of(word));
    look.origin(across, down)
}

/// Stops without a place are spread between their neighbours.
fn stops_of(parts: &[&str]) -> Vec<(Hsla, f32)> {
    let last = parts.len().saturating_sub(1).max(1) as f32;
    let mut stops = Vec::new();
    for (position, part) in parts.iter().enumerate() {
        let (color, place) = split_stop(part);
        let place = place.unwrap_or(position as f32 / last);
        stops.push((css_color(color), place));
    }
    stops
}

fn heading_of(text: &str) -> Option<f32> {
    let named = match text {
        "to top" => 0.0,
        "to top right" => 45.0,
        "to right" => 90.0,
        "to bottom right" => 135.0,
        "to bottom" => 180.0,
        "to bottom left" => 225.0,
        "to left" => 270.0,
        "to top left" => 315.0,
        _ => {
            let is_angle = text.ends_with("deg") || text.ends_with("turn");
            return is_angle.then(|| degrees(text));
        }
    };
    Some(named)
}

/// `linear-gradient(..)` and `radial-gradient(circle at 50% 0%, ..)`, the first one on top.
fn pictured(mut look: Look, value: &str) -> Look {
    let is_none = value == "none";
    if is_none {
        return look.no_gradient();
    }
    for image in split_at(value, ',') {
        let Some((name, inside)) = image.split_once('(') else {
            continue;
        };
        let inside = inside.strip_suffix(')').unwrap_or(inside);
        let parts = split_at(inside, ',');
        look = match name {
            "linear-gradient" => {
                let heading = parts.first().and_then(|first| heading_of(first));
                let stops = match heading {
                    Some(_) => stops_of(&parts[1..]),
                    None => stops_of(&parts),
                };
                look.gradient(heading.unwrap_or(180.0), &stops)
            }
            "radial-gradient" => {
                let shape = parts.first().copied().unwrap_or_default();
                let is_shaped = ["at ", "circle", "ellipse", "closest-", "farthest-"]
                    .iter()
                    .any(|start| shape.starts_with(start));
                let stops = match is_shaped {
                    true => stops_of(&parts[1..]),
                    false => stops_of(&parts),
                };
                let gradient = RadialGradient::new(stops);
                let place = shape.split_once("at ").map(|(_, place)| place);
                let place = place.map(|place| split_at(place, ' '));
                let gradient = match place.as_deref() {
                    Some([across, down]) => gradient.at(share_of(across), share_of(down)),
                    _ => gradient,
                };
                look.radial(gradient)
            }
            _ => look,
        };
    }
    look
}

/// `inset(0 40% 0 0)`
fn clipped(look: Look, value: &str) -> Look {
    let inside = value.strip_prefix("inset(");
    let inside = inside.and_then(|inside| inside.strip_suffix(')'));
    let words = split_at(inside.unwrap_or("0"), ' ');
    let shares: Vec<f32> = words.into_iter().map(ratio).collect();
    let [top, right, bottom, left] = match shares[..] {
        [all] => [all, all, all, all],
        [down, across] => [down, across, down, across],
        [top, across, bottom] => [top, across, bottom, across],
        [top, right, bottom, left, ..] => [top, right, bottom, left],
        [] => [0.0; 4],
    };
    look.clip(top, right, bottom, left)
}

/// `0 0 0 2px var(--ring), inset 0 1px 0 #ffffff40`
fn shadowed(look: Look, value: &str) -> Look {
    let mut shadows = Vec::new();
    for one in split_at(value, ',') {
        let mut lengths = Vec::new();
        let mut color = css_color("currentColor");
        let mut is_inset = false;
        for word in split_at(one, ' ') {
            let is_length =
                word.starts_with(|letter: char| letter.is_ascii_digit() || letter == '-');
            match word {
                "inset" => is_inset = true,
                "var(--hairline)" => lengths.push(theme().hairline),
                word if is_length => lengths.push(length(word).1),
                word => color = css_color(word),
            }
        }
        let at = |position: usize| lengths.get(position).copied().unwrap_or(px(0.0));
        let shadow = BoxShadow {
            color,
            offset: point(at(0), at(1)),
            blur_radius: at(2),
            spread_radius: at(3),
            inset: is_inset,
        };
        if !lengths.is_empty() {
            shadows.push(shadow);
        }
    }
    look.shadow_css(&shadows)
}

/// `2 / 5` and `3 / span 2`
fn placed_across(look: Look, value: &str) -> Look {
    let Some((start, end)) = value.split_once('/') else {
        return match value.trim().strip_prefix("span ") {
            Some(count) => look.col_span(unit_of(count.trim()).0 as u16),
            None => look.col_start(unit_of(value.trim()).0 as i16),
        };
    };
    let look = look.col_start(unit_of(start.trim()).0 as i16);
    match end.trim().strip_prefix("span ") {
        Some(count) => look.col_span(unit_of(count.trim()).0 as u16),
        None => look.col_end(unit_of(end.trim()).0 as i16),
    }
}

/// The first family of the list: GPUI falls back on its own when the machine does not have it.
fn lettered(look: Look, value: &str) -> Look {
    let first = split_at(value, ',').first().copied().unwrap_or(value);
    let family = first.trim_matches(['\'', '"']).to_string();
    look.font_family(family)
}

fn radius_of(value: &str) -> Pixels {
    let (_, radius) = length(value);
    radius
}

fn declared(look: Look, property: &str, value: &str) -> Look {
    let inset = || css_length(value);
    match property {
        "transform" => transformed(look, value),
        "translate" => match value {
            "none" => look.translate(px(0.0), px(0.0)),
            value => moved(look, &split_at(value, ' ')),
        },
        "scale" => match value {
            "none" => look.scale(1.0),
            value => scaled(look, &split_at(value, ' ')),
        },
        "rotate" => look.rotate(degrees(value)),
        "transform-origin" => anchored(look, value),
        "transition" => glided(look, value),
        "opacity" => look.opacity(ratio(value)),
        "visibility" if value == "hidden" => look.invisible(),
        "visibility" => look.visible(),
        "color" => look.text_color(css_color(value)),
        "background" | "background-color" => look.bg(css_color(value)),
        "border-color" => look.border_color(css_color(value)),
        "fill" => look.fill(css_color(value)),
        "stroke" => look.stroke(css_color(value)),
        "stroke-dasharray" => look.stroke_dash(&dashes(value)),
        "stroke-dashoffset" => look.stroke_offset(unit_of(value).0),
        "left" => look.left(inset()),
        "right" => look.right(inset()),
        "top" => look.top(inset()),
        "bottom" => look.bottom(inset()),
        "width" => look.w(inset()),
        "height" => look.h(inset()),
        "min-width" => look.min_w(inset()),
        "min-height" => look.min_h(inset()),
        "max-width" => look.max_w(inset()),
        "max-height" => look.max_h(inset()),
        "margin-top" => look.mt(inset()),
        "margin-left" => look.ml(inset()),
        "margin-bottom" => look.mb(inset()),
        "margin-right" => look.mr(inset()),
        "padding-top" => look.pt(css_space(value)),
        "padding-bottom" => look.pb(css_space(value)),
        "padding-left" => look.pl(css_space(value)),
        "padding-right" => look.pr(css_space(value)),
        "inset-inline" => look.left(inset()).right(inset()),
        "inset-block" => look.top(inset()).bottom(inset()),
        "background-image" => pictured(look, value),
        "box-shadow" => shadowed(look, value),
        "flex-grow" => look.flex_grow(unit_of(value).0),
        "font-family" => lettered(look, value),
        "grid-column" => placed_across(look, value),
        "transition-duration" => match milliseconds(first_of(value)) {
            Some(ms) => look.transition_duration(ms),
            None => look,
        },
        "transition-delay" => match milliseconds(first_of(value)) {
            Some(ms) => look.transition_delay(ms),
            None => look,
        },
        "transition-timing-function" => match curve_of(first_of(value)) {
            Some(curve) => look.transition_curve(curve),
            None => look,
        },
        "animation-delay" => match milliseconds(first_of(value)) {
            Some(ms) => look.animation_delay(ms),
            None => look,
        },
        "animation-play-state" if value == "paused" => look.animation_paused(),
        "clip-path" => clipped(look, value),
        "font-style" if value == "italic" => look.italic(),
        "font-style" => look.not_italic(),
        "border-radius" => look.rounded(radius_of(value)),
        "border-top-left-radius" => look.rounded_tl(radius_of(value)),
        "border-top-right-radius" => look.rounded_tr(radius_of(value)),
        "border-bottom-left-radius" => look.rounded_bl(radius_of(value)),
        "border-bottom-right-radius" => look.rounded_br(radius_of(value)),
        "filter" => {
            let radius = value
                .strip_prefix("blur(")
                .and_then(|inside| inside.strip_suffix(')'));
            let (_, radius) = length(radius.unwrap_or("0"));
            look.blur(radius)
        }
        "z-index" => look.z(unit_of(value).0 as i32),
        _ => look,
    }
}

/// The look of some declarations. The translator only sends the properties read above.
pub fn css(declarations: &str) -> Look {
    let mut look = Look::new();
    for declaration in split_at(declarations, ';') {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        look = declared(look, property.trim(), value.trim());
    }
    look
}
