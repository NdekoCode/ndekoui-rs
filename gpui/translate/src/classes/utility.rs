//! One class without its states: `px-2.5`, `bg-primary/10`, `transition-[opacity,scale]`.

use super::color::{css_color, named_color};
use super::context::Context;
use super::declaration::declaration;
use super::grid;
use super::length::{Expr, Length, parse_length, parse_number};
use super::paint::{css_gradients, css_shadow, degrees, fade, is_shadow_preset, place_of};
use super::scope::{Call, Group, Op, number_call, wrapped};
use super::text::{float, free_value, split_outside};
use super::words::{means_nothing, word};

pub enum Reading {
    Ops(Vec<Op>),
    /// The class has no meaning in GPUI.
    Nothing,
    Unknown,
}

pub type Ops = Option<Vec<Op>>;

/// Rem for one step of Tailwind's spacing scale.
const STEP: f32 = 0.25;

pub fn read(name: &str, context: &Context) -> Reading {
    if means_nothing(name) {
        return Reading::Nothing;
    }
    if let Some((_, code, slot, family, rank)) = word(name) {
        return Reading::Ops(vec![call(slot, family, *rank, Expr::now(*code))]);
    }
    let property = name
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .and_then(|rest| rest.split_once(':'));
    if let Some((property, value)) = property {
        let value = value.replace('_', " ");
        return declaration(property, &value, context);
    }
    let ops = READERS.iter().find_map(|reader| reader(name, context));
    match ops {
        Some(ops) => Reading::Ops(ops),
        None => Reading::Unknown,
    }
}

type Reader = fn(&str, &Context) -> Ops;

const READERS: [Reader; 26] = [
    names,
    inset_ring,
    boxes,
    flex,
    grid_classes,
    text,
    leading,
    tracking,
    background,
    gradient_stop,
    border,
    rounded,
    ring,
    outline,
    shadow,
    drawing,
    decoration,
    between,
    moves,
    turns,
    transition,
    animation,
    numbers,
    filters,
    masks,
    content,
];

pub fn call(slot: &str, family: &'static str, rank: u8, expr: Expr) -> Op {
    Op::Call(Call {
        slot: slot.to_string(),
        family,
        rank,
        expr,
        borrowed: None,
    })
}

fn alone(slot: &str, expr: Expr) -> Ops {
    Some(vec![call(slot, "", 0, expr)])
}

pub fn part(group: Group, key: &'static str, value: Expr) -> Op {
    Op::Part { group, key, value }
}

fn quoted(method: &str, name: &str) -> Expr {
    Expr::now(format!("{method}(\"{name}\")"))
}

/// `group/item`, `peer`, `@container/page`, and the utilities of the theme that take a colour.
fn names(name: &str, context: &Context) -> Ops {
    let (base, own_name) = match name.split_once('/') {
        Some((base, own_name)) => (base, Some(own_name)),
        None => (name, None),
    };
    match base {
        "group" => return alone("group", quoted("group", own_name.unwrap_or("group"))),
        "peer" => return alone("peer", quoted("peer", own_name.unwrap_or("peer"))),
        "@container" => {
            let expr = match own_name {
                Some(own_name) => quoted("container_named", own_name),
                None => Expr::now("container()"),
            };
            return alone("container", expr);
        }
        _ => {}
    }
    let (method, variable, default) = match name {
        "chip-3d" => ("chip_3d", "chip", "currentcolor"),
        "gem-plate" => ("gem_plate", "gem", "currentcolor"),
        "mesh-fill" => ("mesh_fill", "mesh", "var(--primary)"),
        "grain-wash" => ("grain_wash", "wash", "var(--primary)"),
        _ => return None,
    };
    let color = css_color(&format!("var(--{variable},{default})"), context)?;
    alone("surface", wrapped(method, &color))
}

/// How a box setting takes a length GPUI cannot hold, a share and pixels together.
#[derive(Clone, Copy, PartialEq)]
enum Mixed {
    /// `w_calc(1.0, px(-32.0))`
    Calc,
    /// `left(relative(0.5)).ml(px(-8.0))`
    Margin(&'static str),
    No,
}

/// class, methods, family, rank, mixed lengths.
type BoxClass = (
    &'static str,
    &'static [&'static str],
    &'static str,
    u8,
    Mixed,
);

const BOXES: [BoxClass; 40] = [
    ("m", &["m"], "margin", 0, Mixed::No),
    ("mx", &["mx"], "margin", 1, Mixed::No),
    ("my", &["my"], "margin", 1, Mixed::No),
    ("mt", &["mt"], "margin", 2, Mixed::No),
    ("mr", &["mr"], "margin", 2, Mixed::No),
    ("mb", &["mb"], "margin", 2, Mixed::No),
    ("ml", &["ml"], "margin", 2, Mixed::No),
    ("ms", &["ml"], "margin", 2, Mixed::No),
    ("me", &["mr"], "margin", 2, Mixed::No),
    ("p", &["p"], "padding", 0, Mixed::No),
    ("px", &["px"], "padding", 1, Mixed::No),
    ("py", &["py"], "padding", 1, Mixed::No),
    ("pt", &["pt"], "padding", 2, Mixed::No),
    ("pr", &["pr"], "padding", 2, Mixed::No),
    ("pb", &["pb"], "padding", 2, Mixed::No),
    ("pl", &["pl"], "padding", 2, Mixed::No),
    ("ps", &["pl"], "padding", 2, Mixed::No),
    ("pe", &["pr"], "padding", 2, Mixed::No),
    ("inset", &["inset"], "inset", 0, Mixed::No),
    ("inset-x", &["left", "right"], "inset", 1, Mixed::No),
    ("inset-y", &["top", "bottom"], "inset", 1, Mixed::No),
    ("top", &["top"], "inset", 2, Mixed::Margin("mt")),
    ("right", &["right"], "inset", 2, Mixed::Margin("mr")),
    ("bottom", &["bottom"], "inset", 2, Mixed::Margin("mb")),
    ("left", &["left"], "inset", 2, Mixed::Margin("ml")),
    ("start", &["left"], "inset", 2, Mixed::Margin("ml")),
    ("end", &["right"], "inset", 2, Mixed::Margin("mr")),
    ("size", &["size"], "size", 0, Mixed::No),
    ("w", &["w"], "size", 1, Mixed::Calc),
    ("h", &["h"], "size", 1, Mixed::Calc),
    ("min-w", &["min_w"], "min", 1, Mixed::Calc),
    ("min-h", &["min_h"], "min", 1, Mixed::Calc),
    ("min-size", &["min_size"], "min", 0, Mixed::No),
    ("max-w", &["max_w"], "max", 1, Mixed::Calc),
    ("max-h", &["max_h"], "max", 1, Mixed::Calc),
    ("max-size", &["max_size"], "max", 0, Mixed::No),
    ("gap", &["gap"], "gap", 0, Mixed::No),
    ("gap-x", &["gap_x"], "gap", 1, Mixed::No),
    ("gap-y", &["gap_y"], "gap", 1, Mixed::No),
    ("basis", &["flex_basis"], "flex", 1, Mixed::No),
];

const WIDTHS: [(&str, f32); 14] = [
    ("3xs", 16.0),
    ("2xs", 18.0),
    ("xs", 20.0),
    ("sm", 24.0),
    ("md", 28.0),
    ("lg", 32.0),
    ("xl", 36.0),
    ("2xl", 42.0),
    ("3xl", 48.0),
    ("4xl", 56.0),
    ("5xl", 64.0),
    ("6xl", 72.0),
    ("7xl", 80.0),
    ("prose", 35.0),
];

fn boxes(name: &str, context: &Context) -> Ops {
    let (is_negative, name) = signed(name);
    if name == "size-fit" {
        let width = call("w", "size", 1, Expr::now("w_fit()"));
        let height = call("h", "size", 1, Expr::now("h_fit()"));
        return Some(vec![width, height]);
    }
    for (class, ..) in BOXES {
        let value = name
            .strip_prefix(class)
            .and_then(|rest| rest.strip_prefix('-'));
        let Some(value) = value else {
            continue;
        };
        let is_width = class.ends_with('w') || class == "basis";
        let named = WIDTHS.iter().find(|(known, _)| *known == value);
        let named = named.filter(|_| is_width);
        let length = match named {
            Some((_, rem)) => Some(Length::rem(*rem)),
            None => spacing(value, context).or_else(|| screen(class, value)),
        };
        if let Some(length) = length {
            let length = if is_negative {
                length.negated()
            } else {
                length
            };
            return box_ops(class, &length);
        }
    }
    None
}

fn signed(name: &str) -> (bool, &str) {
    match name.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, name),
    }
}

fn screen(class: &str, value: &str) -> Option<Length> {
    let is_known = matches!(value, "screen" | "dvh" | "svh" | "lvh");
    if !is_known {
        return None;
    }
    let is_width = class.ends_with('w');
    let unit = if is_width { "100vw" } else { "100dvh" };
    let context = Context {
        definitions: &[],
        path: &[],
    };
    parse_length(unit, &context)
}

/// `2.5`, `1/2`, `full`, `px`, `auto`, `none`, `[12px]`, `(--x)`.
pub fn spacing(value: &str, context: &Context) -> Option<Length> {
    match value {
        "auto" | "none" => return Some(Length::auto()),
        "full" => return Some(Length::share(1.0)),
        "px" => return Some(Length::px(1.0)),
        _ => {}
    }
    if let Some(value) = free_value(value) {
        let value = context.resolved(&value);
        let is_word = value == "inherit";
        if is_word {
            return None;
        }
        return parse_length(&value, context);
    }
    if let Some((part, whole)) = value.split_once('/') {
        let part: f32 = part.parse().ok()?;
        let whole: f32 = whole.parse().ok()?;
        return Some(Length::share(part / whole));
    }
    let steps: f32 = value.parse().ok()?;
    Some(Length::rem(steps * STEP))
}

/// The calls for a box class (`w`, `mx`, `inset-x`) and a length.
pub fn box_ops(class: &str, length: &Length) -> Ops {
    let (_, methods, family, rank, mixed) = BOXES.iter().find(|(known, ..)| *known == class)?;
    let takes_auto = !matches!(*family, "padding" | "gap");
    if length.auto && !takes_auto {
        return None;
    }
    if length.is_mixed() {
        return mixed_ops(methods.first()?, family, *rank, *mixed, length);
    }
    let mut ops = Vec::new();
    for method in *methods {
        let expr = setter(method, length)?;
        ops.push(call(method, family, *rank, expr));
    }
    Some(ops)
}

fn mixed_ops(method: &str, family: &'static str, rank: u8, mixed: Mixed, length: &Length) -> Ops {
    let share = length.share_code();
    let pixels = length.pixels_code();
    match mixed {
        Mixed::No => None,
        Mixed::Calc => {
            let expr = Expr {
                code: format!("{method}_calc({}, {})", share.code, pixels.code),
                lazy: share.lazy || pixels.lazy,
            };
            Some(vec![call(method, family, rank, expr)])
        }
        Mixed::Margin(margin) => {
            let place = Expr {
                code: format!("{method}(relative({}))", share.code),
                lazy: share.lazy,
            };
            let offset = wrapped(margin, &length.absolute_code());
            let place = Op::Call(Call {
                slot: method.to_string(),
                family,
                rank,
                expr: place,
                borrowed: Some(margin),
            });
            let offset = call(margin, "margin", 2, offset);
            Some(vec![place, offset])
        }
    }
}

/// `w_4()` when GPUI has the name, `w(rems(3.5))` otherwise.
fn setter(method: &str, length: &Length) -> Option<Expr> {
    let has_names = method != "flex_basis";
    if let Some((is_negative, suffix)) = length.suffix().filter(|_| has_names) {
        let sign = if is_negative { "_neg" } else { "" };
        return Some(Expr::now(format!("{method}{sign}_{suffix}()")));
    }
    Some(wrapped(method, &length.code()?))
}

fn flex(name: &str, context: &Context) -> Ops {
    if let Some(value) = name.strip_prefix("grow-") {
        let value = parse_number(&free_value(value)?, context)?;
        return Some(vec![call("grow", "flex", 1, wrapped("flex_grow", &value))]);
    }
    if let Some(value) = name.strip_prefix("shrink-") {
        let value = parse_number(&free_value(value)?, context)?;
        return Some(vec![call(
            "shrink",
            "flex",
            1,
            wrapped("flex_shrink", &value),
        )]);
    }
    let value = name.strip_prefix("flex-")?;
    flex_shorthand(&free_value(value)?, context)
}

/// `1 1 10rem`, `1`.
pub fn flex_shorthand(text: &str, context: &Context) -> Ops {
    let parts = super::text::words(text);
    let (grow, shrink, basis) = match parts.as_slice() {
        [grow] => (*grow, "1", "0%"),
        [grow, shrink] => (*grow, *shrink, "0%"),
        [grow, shrink, basis] => (*grow, *shrink, *basis),
        _ => return None,
    };
    let grow = parse_number(grow, context)?;
    let shrink = parse_number(shrink, context)?;
    let basis = parse_length(basis, context)?.code()?;
    Some(vec![
        call("grow", "flex", 1, wrapped("flex_grow", &grow)),
        call("shrink", "flex", 1, wrapped("flex_shrink", &shrink)),
        call("flex_basis", "flex", 1, wrapped("flex_basis", &basis)),
    ])
}

fn grid_classes(name: &str, context: &Context) -> Ops {
    // One centred child, or children one under the other: a centred column does the same.
    if name == "place-items-center" {
        return Some(vec![
            call("display", "", 1, Expr::now("flex()")),
            call("direction", "", 0, Expr::now("flex_col()")),
            call("items", "", 0, Expr::now("items_center()")),
            call("justify", "", 0, Expr::now("justify_center()")),
        ]);
    }
    for (class, axis) in [("grid-cols-", "cols"), ("grid-rows-", "rows")] {
        let Some(value) = name.strip_prefix(class) else {
            continue;
        };
        if let Ok(count) = value.parse::<u16>() {
            return alone(axis, Expr::now(format!("grid_{axis}({count})")));
        }
        let value = context.resolved(&free_value(value)?);
        return alone(axis, grid::template(&value, axis, context)?);
    }
    for axis in ["col", "row"] {
        let Some(value) = name
            .strip_prefix(axis)
            .and_then(|rest| rest.strip_prefix('-'))
        else {
            continue;
        };
        return grid_place(axis, value);
    }
    None
}

fn grid_place(axis: &'static str, value: &str) -> Ops {
    if value == "span-full" {
        let expr = Expr::now(format!("{axis}_span_full()"));
        return Some(vec![call(&format!("{axis}_span"), axis, 0, expr)]);
    }
    let text = if let Some(count) = value.strip_prefix("span-") {
        format!("span {count}")
    } else if let Some(line) = value.strip_prefix("start-") {
        line.to_string()
    } else if let Some(line) = value.strip_prefix("end-") {
        let method = format!("{axis}_end");
        let line: i16 = line.parse().ok()?;
        return Some(vec![call(
            &method,
            axis,
            1,
            Expr::now(format!("{method}({line})")),
        )]);
    } else {
        free_value(value)?
    };
    let calls = grid::placement(&text, axis)?;
    let ops = calls
        .into_iter()
        .map(|(slot, rank, expr)| call(&slot, axis, rank, expr));
    Some(ops.collect())
}

/// name, the size's code, the line height's code.
const TEXT_SIZES: [(&str, &str, &str); 13] = [
    ("xs", "text_xs()", "rems(1.0)"),
    ("sm", "text_sm()", "rems(1.25)"),
    ("base", "text_base()", "rems(1.5)"),
    ("lg", "text_lg()", "rems(1.75)"),
    ("xl", "text_xl()", "rems(1.75)"),
    ("2xl", "text_2xl()", "rems(2.0)"),
    ("3xl", "text_3xl()", "rems(2.25)"),
    ("4xl", "text_size(rems(2.25))", "rems(2.5)"),
    ("5xl", "text_size(rems(3.0))", "relative(1.0)"),
    ("6xl", "text_size(rems(3.75))", "relative(1.0)"),
    ("7xl", "text_size(rems(4.5))", "relative(1.0)"),
    ("8xl", "text_size(rems(6.0))", "relative(1.0)"),
    ("9xl", "text_size(rems(8.0))", "relative(1.0)"),
];

fn text(name: &str, context: &Context) -> Ops {
    let value = name.strip_prefix("text-")?;
    let pieces = split_outside(value, '/');
    let size = pieces.first()?;
    let known = TEXT_SIZES.iter().find(|(known, ..)| known == size);
    let size_code = match known {
        Some((_, code, _)) => Some(Expr::now(*code)),
        None => free_size(size, context),
    };
    let Some(size_code) = size_code else {
        let color = named_color(value, context)?;
        return alone("text_color", wrapped("text_color", &color));
    };
    let mut ops = vec![part(Group::Text, "size", size_code)];
    if let Some(leading) = pieces.get(1) {
        ops.push(part(Group::Text, "leading", line_height(leading, context)?));
        return Some(ops);
    }
    if let Some((.., leading)) = known {
        ops.push(part(Group::Text, "implied", Expr::now(*leading)));
    }
    Some(ops)
}

/// `[13px]` or `[length:20cqw]`; a colour in brackets gives None.
fn free_size(text: &str, context: &Context) -> Option<Expr> {
    let value = super::text::arbitrary(text)?;
    let value = value.strip_prefix("length:").unwrap_or(&value);
    let is_variable = value.starts_with("var(");
    if is_variable {
        return None;
    }
    font_size(value, context)
}

pub fn font_size(value: &str, context: &Context) -> Option<Expr> {
    let length = parse_length(value, context)?;
    let is_relative = length.share != 0.0 || length.is_mixed();
    if is_relative {
        return None;
    }
    Some(wrapped("text_size", &length.code()?))
}

fn leading(name: &str, context: &Context) -> Ops {
    let value = name.strip_prefix("leading-")?;
    let value = line_height(value, context)?;
    Some(vec![part(Group::Text, "leading", value)])
}

pub fn line_height(value: &str, context: &Context) -> Option<Expr> {
    let ratio = match value {
        "none" => Some(1.0),
        "tight" => Some(1.25),
        "snug" => Some(1.375),
        "normal" => Some(1.5),
        "relaxed" => Some(1.625),
        "loose" => Some(2.0),
        _ => None,
    };
    if let Some(ratio) = ratio {
        return Some(Expr::now(format!("relative({})", float(ratio))));
    }
    if let Some(value) = free_value(value) {
        return css_line_height(&value, context);
    }
    let steps: f32 = value.parse().ok()?;
    Length::rem(steps * STEP).code()
}

/// `1.15` is a share of the text size, `1.375rem` a length.
pub fn css_line_height(value: &str, context: &Context) -> Option<Expr> {
    if let Some(number) = parse_number(value, context) {
        return Some(wrapped("relative", &number));
    }
    parse_length(value, context)?.code()
}

fn tracking(name: &str, _: &Context) -> Ops {
    let value = name.strip_prefix("tracking-")?;
    let em = match value {
        "tighter" => -0.05,
        "tight" => -0.025,
        "normal" => 0.0,
        "wide" => 0.025,
        "wider" => 0.05,
        "widest" => 0.1,
        _ => {
            let value = free_value(value)?;
            return letter_spacing(&value);
        }
    };
    alone("tracking", number_call("tracking", em))
}

pub fn letter_spacing(value: &str) -> Ops {
    let em: f32 = value.strip_suffix("em")?.parse().ok()?;
    alone("tracking", number_call("tracking", em))
}

/// `before:content-['/']`: the text a pseudo-element draws. An empty one draws nothing.
fn content(name: &str, _: &Context) -> Ops {
    let value = name.strip_prefix("content-[")?.strip_suffix(']')?;
    let text = value.trim_matches(['\'', '"', '\\']).replace('_', " ");
    if text.is_empty() {
        return Some(Vec::new());
    }
    alone("content", Expr::now(format!("content({text:?})")))
}

fn background(name: &str, context: &Context) -> Ops {
    let value = name.strip_prefix("bg-")?;
    if let Some(direction) = value.strip_prefix("linear-") {
        let angle = Expr::now(float(degrees(direction)?));
        return Some(vec![part(Group::Gradient, "angle", angle)]);
    }
    if value.contains("-gradient(") {
        return alone("background", css_gradients(&free_value(value)?, context)?);
    }
    let color = named_color(value, context)?;
    alone("background", wrapped("bg", &color))
}

fn gradient_stop(name: &str, context: &Context) -> Ops {
    let (key, place_key, value) = if let Some(value) = name.strip_prefix("from-") {
        ("from", "from_at", value)
    } else if let Some(value) = name.strip_prefix("via-") {
        ("via", "via_at", value)
    } else {
        ("to", "to_at", name.strip_prefix("to-")?)
    };
    if let Some(percent) = value.strip_suffix('%') {
        let percent: f32 = percent.parse().ok()?;
        let place = Expr::now(float(percent / 100.0));
        return Some(vec![part(Group::Gradient, place_key, place)]);
    }
    let color = named_color(value, context)?;
    Some(vec![part(Group::Gradient, key, color)])
}

/// side in the class, end of GPUI's method, rank.
const SIDES: [(&str, &str, u8); 9] = [
    ("", "", 0),
    ("x", "_x", 1),
    ("y", "_y", 1),
    ("t", "_t", 2),
    ("r", "_r", 2),
    ("b", "_b", 2),
    ("l", "_l", 2),
    ("s", "_l", 2),
    ("e", "_r", 2),
];

fn border(name: &str, context: &Context) -> Ops {
    let rest = name.strip_prefix("border")?;
    if rest.is_empty() {
        return border_width("", &Expr::now("px(1.0)"));
    }
    let rest = rest.strip_prefix('-')?;
    let (side, value) = match rest.split_once('-') {
        Some((side, value)) if is_side(side) => (side, Some(value)),
        _ if is_side(rest) => (rest, None),
        _ => ("", Some(rest)),
    };
    let Some(value) = value else {
        return border_width(side, &Expr::now("px(1.0)"));
    };
    let width = match value.parse::<f32>() {
        Ok(pixels) => Some(Length::px(pixels)),
        Err(_) => free_length(value, context),
    };
    if let Some(width) = width {
        return border_width(side, &width.absolute_code());
    }
    let color = named_color(value, context)?;
    let is_whole = side.is_empty();
    if !is_whole {
        return None;
    }
    alone("border_color", wrapped("border_color", &color))
}

/// A length in brackets that is surely one: `[3px]`, `(length:--hairline)`.
fn free_length(value: &str, context: &Context) -> Option<Length> {
    let text = free_value(value)?;
    let is_declared = value.contains("length:");
    let is_bare_variable = text.starts_with("var(") && !text.contains("--hairline");
    if is_bare_variable && !is_declared {
        return None;
    }
    let length = parse_length(&context.resolved(&text), context)?;
    let is_share = length.share != 0.0;
    (!is_share).then_some(length)
}

fn is_side(text: &str) -> bool {
    !text.is_empty() && side_method(text).is_some()
}

fn side_method(side: &str) -> Option<(&'static str, u8)> {
    let (_, method, rank) = SIDES.iter().find(|(known, ..)| *known == side)?;
    Some((method, *rank))
}

pub fn border_width(side: &str, width: &Expr) -> Ops {
    let (end, rank) = side_method(side)?;
    let method = format!("border{end}");
    let pixels = width
        .code
        .strip_prefix("px(")
        .and_then(|rest| rest.strip_suffix(".0)"));
    let named = pixels.filter(|pixels| pixels.len() == 1);
    let expr = match named {
        Some(pixels) => Expr::now(format!("{method}_{pixels}()")),
        None => wrapped(&method, width),
    };
    Some(vec![call(&method, "border", rank, expr)])
}

/// side in the class, ends of GPUI's methods, rank.
const CORNERS: [(&str, &str, u8); 15] = [
    ("", "", 0),
    ("t", "_t", 1),
    ("b", "_b", 1),
    ("l", "_l", 1),
    ("r", "_r", 1),
    ("s", "_l", 1),
    ("e", "_r", 1),
    ("tl", "_tl", 2),
    ("tr", "_tr", 2),
    ("bl", "_bl", 2),
    ("br", "_br", 2),
    ("ss", "_tl", 2),
    ("se", "_tr", 2),
    ("es", "_bl", 2),
    ("ee", "_br", 2),
];

fn rounded(name: &str, context: &Context) -> Ops {
    let rest = name.strip_prefix("rounded")?;
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    let (side, value) = match rest.split_once('-') {
        Some((side, value)) if corner(side).is_some() => (side, value),
        _ if corner(rest).is_some() => (rest, ""),
        _ => ("", rest),
    };
    let (end, rank) = corner(side)?;
    let method = format!("rounded{end}");
    let code = match value {
        "" => format!("{method}(px(4.0))"),
        "none" | "xs" | "3xl" | "full" => format!("{method}_{value}()"),
        "sm" | "md" | "lg" | "xl" | "2xl" => format!("{method}(theme().radius_{value})"),
        "4xl" => format!("{method}(rems(2.0))"),
        "[inherit]" => {
            let has_method = matches!(side, "" | "t");
            let expr = if has_method {
                Expr::now(format!("{method}_inherit()"))
            } else {
                Expr::lazy(format!("{method}(vars.radius())"))
            };
            return Some(vec![call(&method, "rounded", rank, expr)]);
        }
        _ => {
            let value = context.resolved(&free_value(value)?);
            let expr = radius(&method, &value, context)?;
            return Some(vec![call(&method, "rounded", rank, expr)]);
        }
    };
    Some(vec![call(&method, "rounded", rank, Expr::now(code))])
}

pub fn radius(method: &str, value: &str, context: &Context) -> Option<Expr> {
    let length = parse_length(value, context)?;
    let is_share = length.share != 0.0;
    if !is_share {
        return Some(wrapped(method, &length.absolute_code()));
    }
    let is_round = length.share >= 0.5;
    is_round.then(|| Expr::now(format!("{method}_full()")))
}

fn corner(side: &str) -> Option<(&'static str, u8)> {
    let (_, method, rank) = CORNERS.iter().find(|(known, ..)| *known == side)?;
    Some((method, *rank))
}

fn width_or_color(group: Group, value: &str, context: &Context) -> Ops {
    let width = match value.parse::<f32>() {
        Ok(pixels) => Some(Length::px(pixels)),
        Err(_) => free_length(value, context),
    };
    if let Some(width) = width {
        return Some(vec![part(group, "width", width.pixels_code())]);
    }
    let color = named_color(value, context)?;
    Some(vec![part(group, "color", color)])
}

fn inset_ring(name: &str, context: &Context) -> Ops {
    let rest = name.strip_prefix("inset-ring")?;
    if rest.is_empty() {
        return Some(vec![part(Group::InsetRing, "width", Expr::now("px(1.0)"))]);
    }
    width_or_color(Group::InsetRing, rest.strip_prefix('-')?, context)
}

fn ring(name: &str, context: &Context) -> Ops {
    match name {
        "ring" => return Some(vec![part(Group::Ring, "width", Expr::now("px(1.0)"))]),
        "hairline-ring" => {
            let hairline = Expr::now("theme().hairline");
            return Some(vec![part(Group::Ring, "width", hairline)]);
        }
        _ => {}
    }
    if let Some(value) = name.strip_prefix("ring-offset-") {
        return width_or_color(Group::RingOffset, value, context);
    }
    width_or_color(Group::Ring, name.strip_prefix("ring-")?, context)
}

fn outline(name: &str, context: &Context) -> Ops {
    let (is_negative, name) = signed(name);
    if name == "outline" {
        return Some(vec![part(Group::Outline, "width", Expr::now("px(1.0)"))]);
    }
    if let Some(value) = name.strip_prefix("outline-offset-") {
        let pixels: f32 = value.parse().ok()?;
        let pixels = if is_negative { -pixels } else { pixels };
        let offset = Expr::now(format!("outline_offset(px({}))", float(pixels)));
        return alone("outline_offset", offset);
    }
    width_or_color(Group::Outline, name.strip_prefix("outline-")?, context)
}

fn shadow(name: &str, context: &Context) -> Ops {
    let value = name.strip_prefix("shadow-")?;
    if is_shadow_preset(value) {
        return Some(vec![part(Group::Shadow, "name", Expr::now(value))]);
    }
    let is_list = value.starts_with('[');
    if is_list {
        return alone("shadow", css_shadow(&free_value(value)?, context)?);
    }
    let color = named_color(value, context)?;
    Some(vec![part(Group::Shadow, "color", color)])
}

fn drawing(name: &str, context: &Context) -> Ops {
    if let Some(value) = name.strip_prefix("fill-") {
        let color = named_color(value, context)?;
        return alone("fill", wrapped("fill", &color));
    }
    let value = name.strip_prefix("stroke-")?;
    let width = match value.parse::<f32>() {
        Ok(pixels) => Some(Length::px(pixels)),
        Err(_) => free_value(value).and_then(|value| stroke_width(&value, context)),
    };
    if let Some(width) = width {
        return alone(
            "stroke_width",
            wrapped("stroke_width", &width.pixels_code()),
        );
    }
    let color = named_color(value, context)?;
    alone("stroke", wrapped("stroke", &color))
}

/// `1.5` and `1.5px` are the same width.
pub fn stroke_width(value: &str, context: &Context) -> Option<Length> {
    if let Ok(pixels) = value.parse::<f32>() {
        return Some(Length::px(pixels));
    }
    parse_length(value, context)
}

fn decoration(name: &str, context: &Context) -> Ops {
    let color = named_color(name.strip_prefix("decoration-")?, context)?;
    let expr = wrapped("text_decoration_color", &color);
    Some(vec![call("decoration_color", "decoration", 1, expr)])
}

fn between(name: &str, context: &Context) -> Ops {
    let (is_negative, name) = signed(name);
    if let Some(axis) = name.strip_prefix("hairline-divide-") {
        let key = if axis == "x" { "x" } else { "y" };
        let hairline = Expr::now("theme().hairline");
        return Some(vec![part(Group::Divide, key, hairline)]);
    }
    if let Some(value) = name.strip_prefix("divide-") {
        let width = Expr::now("px(1.0)");
        return match value {
            "x" => Some(vec![part(Group::Divide, "x", width)]),
            "y" => Some(vec![part(Group::Divide, "y", width)]),
            _ => {
                let color = named_color(value, context)?;
                Some(vec![part(Group::Divide, "color", color)])
            }
        };
    }
    let rest = name.strip_prefix("space-")?;
    let (axis, value) = rest.split_once('-')?;
    let length = spacing(value, context)?;
    let is_across = axis == "x";
    let (gap_key, margin_key) = if is_across {
        ("gap_x", "margin_x")
    } else {
        ("gap_y", "margin_y")
    };
    let gap_method = gap_key;
    let margin_method = if is_across { "ml" } else { "mt" };
    if is_negative {
        let margin = setter(margin_method, &length.negated())?;
        return Some(vec![part(Group::Space, margin_key, margin)]);
    }
    let gap = setter(gap_method, &length)?;
    let mut ops = vec![part(Group::Space, gap_key, gap)];
    if is_across {
        let margin = setter(margin_method, &length)?;
        ops.push(part(Group::Space, margin_key, margin));
    }
    Some(ops)
}

fn moves(name: &str, context: &Context) -> Ops {
    let (is_negative, name) = signed(name);
    let value = name.strip_prefix("translate-")?;
    let (axes, value): (&[&'static str], &str) = match value.split_once('-') {
        Some(("x", value)) => (&["x"], value),
        Some(("y", value)) => (&["y"], value),
        _ => (&["x", "y"], value),
    };
    let length = spacing(value, context)?;
    let length = if is_negative {
        length.negated()
    } else {
        length
    };
    let mut ops = Vec::new();
    for axis in axes {
        ops.push(translation(axis, &length)?);
    }
    Some(ops)
}

pub fn translation(axis: &'static str, length: &Length) -> Option<Op> {
    if length.is_mixed() {
        let share = length.share_code();
        let pixels = length.pixels_code();
        let expr = Expr {
            code: format!("translate_{axis}_calc({}, {})", share.code, pixels.code),
            lazy: share.lazy || pixels.lazy,
        };
        return Some(call(&format!("translate_{axis}"), "", 0, expr));
    }
    Some(part(Group::Translate, axis, length.code()?))
}

fn turns(name: &str, context: &Context) -> Ops {
    let (is_negative, name) = signed(name);
    let sign = if is_negative { -1.0 } else { 1.0 };
    if let Some(value) = name.strip_prefix("rotate-") {
        if let Ok(degrees) = value.parse::<f32>() {
            return alone("rotate", number_call("rotate", degrees * sign));
        }
        let value = parse_number(&free_value(value)?, context)?;
        return alone("rotate", wrapped("rotate", &value));
    }
    if let Some(value) = name.strip_prefix("scale-") {
        let (method, rank, value) = match value.split_once('-') {
            Some(("x", value)) => ("scale_x", 1, value),
            Some(("y", value)) => ("scale_y", 1, value),
            _ => ("scale", 0, value),
        };
        let expr = match value.parse::<f32>() {
            Ok(percent) => number_call(method, percent * sign / 100.0),
            Err(_) => {
                let value = context.resolved(&free_value(value)?);
                wrapped(method, &parse_number(&value, context)?)
            }
        };
        return Some(vec![call(method, "scale", rank, expr)]);
    }
    let value = name.strip_prefix("origin-")?;
    let place = match super::text::arbitrary(value) {
        Some(value) => place_of(&value)?,
        None => place_of(&value.replace('-', " "))?,
    };
    alone("origin", origin(place))
}

pub fn origin((x, y): (f32, f32)) -> Expr {
    Expr::now(format!("origin({}, {})", float(x), float(y)))
}

fn transition(name: &str, context: &Context) -> Ops {
    if let Some(value) = name.strip_prefix("duration-") {
        let duration = milliseconds(value, context)?;
        return Some(vec![part(Group::Transition, "duration", duration)]);
    }
    if let Some(value) = name.strip_prefix("delay-") {
        let delay = milliseconds(value, context)?;
        return alone("transition_delay", wrapped("transition_delay", &delay));
    }
    if let Some(value) = name.strip_prefix("ease-") {
        let curve = Expr::now(curve(value)?);
        return Some(vec![part(Group::Transition, "curve", curve)]);
    }
    let rest = name.strip_prefix("transition")?;
    let moves = match rest {
        "" => "Moves::USUAL".to_string(),
        "-all" => "Moves::ALL".to_string(),
        "-colors" => "Moves::COLORS".to_string(),
        "-opacity" => "Moves::OPACITY".to_string(),
        "-shadow" => "Moves::SHADOW".to_string(),
        "-transform" => "Moves::MOVE".to_string(),
        _ => moves_of(&free_value(rest.strip_prefix('-')?)?)?,
    };
    Some(vec![part(Group::Transition, "moves", Expr::now(moves))])
}

/// `150`, `[250ms,150ms]` (the longest), `(--duration)`.
fn milliseconds(value: &str, context: &Context) -> Option<Expr> {
    if let Ok(known) = value.parse::<u64>() {
        return Some(Expr::now(known.to_string()));
    }
    css_milliseconds(&context.resolved(&free_value(value)?), context)
}

pub fn css_milliseconds(value: &str, context: &Context) -> Option<Expr> {
    let mut longest = 0.0_f32;
    let mut free = None;
    for part in split_outside(value, ',') {
        let number = parse_number(part, context)?;
        match number.code.parse::<f32>() {
            Ok(known) => longest = longest.max(known),
            Err(_) => free = Some(number),
        }
    }
    let Some(free) = free else {
        return Some(Expr::now((longest as u64).to_string()));
    };
    let code = match free.code.strip_suffix(" as f32") {
        Some(expression) if !expression.contains(" as ") => format!("{expression} as u64"),
        _ => format!("({}) as u64", free.code),
    };
    Some(Expr {
        code,
        lazy: free.lazy,
    })
}

pub fn moves_of(properties: &str) -> Option<String> {
    let mut moves: Vec<&str> = Vec::new();
    for property in properties.split(',') {
        let kind = match property.trim() {
            "all" => "Moves::ALL",
            "box-shadow" => "Moves::SHADOW",
            "color"
            | "background-color"
            | "background"
            | "border-color"
            | "fill"
            | "stroke"
            | "text-decoration-color"
            | "outline-color"
            | "background-image" => "Moves::COLORS",
            "opacity" | "clip-path" | "mask-image" => "Moves::OPACITY",
            "width"
            | "height"
            | "max-width"
            | "max-height"
            | "min-width"
            | "min-height"
            | "padding"
            | "margin"
            | "margin-top"
            | "gap"
            | "flex-grow"
            | "flex-basis"
            | "font-size"
            | "border-radius"
            | "grid-template-rows"
            | "grid-template-columns"
            | "background-size"
            | "top"
            | "left"
            | "right"
            | "bottom"
            | "inset-inline-start"
            | "inset-inline-end"
            | "stroke-dashoffset"
            | "stroke-dasharray"
            | "d" => "Moves::SIZE",
            "translate" | "scale" | "rotate" | "transform" | "filter" | "backdrop-filter" => {
                "Moves::MOVE"
            }
            _ => return None,
        };
        if !moves.contains(&kind) {
            moves.push(kind);
        }
    }
    Some(moves.join(" | "))
}

/// `out-strong`, `(--ease-out-strong)`, `[cubic-bezier(..)]`, `linear`.
pub fn curve(value: &str) -> Option<String> {
    let free = free_value(value);
    let value = free.as_deref().unwrap_or(value);
    let inner = value
        .strip_prefix("var(--ease-")
        .and_then(|rest| rest.strip_suffix(')'));
    let name = inner.unwrap_or(value);
    let curve = match name {
        "linear" => "Linear",
        "in" | "ease-in" => "In",
        "out" | "ease-out" => "Out",
        "in-out" | "ease-in-out" => "InOut",
        "ease" => "Default",
        "standard" => "Standard",
        "out-quint" => "OutQuint",
        "out-strong" => "OutStrong",
        "in-out-strong" => "InOutStrong",
        "drawer" => "Drawer",
        _ => {
            let (function, arguments) = super::text::call(name)?;
            if function != "cubic-bezier" {
                return None;
            }
            let mut numbers = Vec::new();
            for number in arguments.split(',') {
                let number: f32 = number.trim().parse().ok()?;
                numbers.push(float(number));
            }
            return Some(format!("Curve::Bezier({})", numbers.join(", ")));
        }
    };
    Some(format!("Curve::{curve}"))
}

fn animation(name: &str, _: &Context) -> Ops {
    let kind = match name.strip_prefix("animate-")? {
        "spin" => "Spin",
        "ping" => "Ping",
        "pulse" => "Pulse",
        "float" => "Float",
        "marquee" => "Marquee",
        "marquee-y" => "MarqueeY",
        "orb-arrive" => "OrbArrive",
        _ => return None,
    };
    alone("animate", Expr::now(format!("animate(Animation::{kind})")))
}

fn numbers(name: &str, context: &Context) -> Ops {
    let (is_negative, name) = signed(name);
    let sign = if is_negative { "-" } else { "" };
    if let Some(value) = name.strip_prefix("opacity-") {
        let expr = match value.parse::<f32>() {
            Ok(percent) => number_call("opacity", percent / 100.0),
            Err(_) => wrapped("opacity", &parse_number(&free_value(value)?, context)?),
        };
        return alone("opacity", expr);
    }
    if let Some(value) = name.strip_prefix("line-clamp-") {
        let lines: usize = value.parse().ok()?;
        return alone("line_clamp", Expr::now(format!("line_clamp({lines})")));
    }
    if let Some(value) = name.strip_prefix("aspect-") {
        let value = free_value(value).unwrap_or_else(|| value.to_string());
        return alone("aspect", ratio(&value)?);
    }
    if let Some(value) = name.strip_prefix("cursor-") {
        return alone("cursor", Expr::now(cursor(value)?));
    }
    let order = match name {
        "order-first" => Some("-9999"),
        "order-last" => Some("9999"),
        "order-none" => Some("0"),
        _ => name.strip_prefix("order-"),
    };
    if let Some(order) = order {
        let order: i32 = order.parse().ok()?;
        return alone("order", Expr::now(format!("order({sign}{order})")));
    }
    let value = name.strip_prefix("z-")?;
    let value = free_value(value).unwrap_or_else(|| value.to_string());
    let level: i32 = value.parse().ok()?;
    alone("z", Expr::now(format!("z({sign}{level})")))
}

/// `16/9`, `1.586`.
pub fn ratio(value: &str) -> Option<Expr> {
    let mut numbers = Vec::new();
    for number in value.split('/') {
        let number: f32 = number.trim().parse().ok()?;
        numbers.push(float(number));
    }
    Some(Expr::now(format!("aspect_ratio({})", numbers.join(" / "))))
}

fn cursor(value: &str) -> Option<String> {
    let method = match value {
        "cell" => "crosshair",
        "zoom-in" | "zoom-out" => "pointer",
        "default" | "pointer" | "text" | "move" | "not-allowed" | "crosshair" | "copy" | "grab"
        | "grabbing" | "ew-resize" | "ns-resize" | "nesw-resize" | "nwse-resize" | "col-resize"
        | "row-resize" => value,
        _ => return None,
    };
    let method = method.replace('-', "_");
    Some(format!("cursor_{method}()"))
}

const BLURS: [(&str, f32); 8] = [
    ("none", 0.0),
    ("xs", 4.0),
    ("sm", 8.0),
    ("md", 12.0),
    ("lg", 16.0),
    ("xl", 24.0),
    ("2xl", 40.0),
    ("3xl", 64.0),
];

fn filters(name: &str, context: &Context) -> Ops {
    let (method, value) = match name.strip_prefix("backdrop-blur-") {
        Some(value) => ("backdrop_blur", value),
        None => ("blur", name.strip_prefix("blur-")?),
    };
    let known = BLURS.iter().find(|(known, _)| *known == value);
    let radius = match known {
        Some((_, radius)) => Length::px(*radius),
        None => parse_length(&free_value(value)?, context)?,
    };
    alone(method, wrapped(method, &radius.pixels_code()))
}

/// `mask-x-from-85%`: opaque up to 85 % of the way to each side.
fn masks(name: &str, _: &Context) -> Ops {
    let value = name.strip_prefix("mask-")?;
    let (side, value) = value.split_once("-from-")?;
    let percent: f32 = value.strip_suffix('%')?.parse().ok()?;
    let sides: &[&str] = match side {
        "x" => &["Left", "Right"],
        "y" => &["Top", "Bottom"],
        "t" => &["Top"],
        "b" => &["Bottom"],
        "l" => &["Left"],
        "r" => &["Right"],
        _ => return None,
    };
    let from = Expr::now("relative(0.0)");
    let to = Expr::now(format!("relative({})", float(1.0 - percent / 100.0)));
    let fades = sides.iter().map(|side| {
        let slot = format!("mask_{side}");
        call(&slot, "", 0, fade(side, from.clone(), to.clone()))
    });
    Some(fades.collect())
}
