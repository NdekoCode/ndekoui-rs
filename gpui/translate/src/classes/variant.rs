//! What stands before a colon: `hover`, `dark`, `@3xl/app`, `group-data-[state=open]/item`.

use super::context::Context;
use super::length::parse_length;
use super::text::{matching, split_outside};

/// One level of a state: the method that opens it, such as `hover(`, and its place in the cascade.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub open: String,
    pub rank: u32,
}

pub enum Variant {
    /// Holds in a desktop window: its classes are written as plain ones.
    Always,
    /// Cannot hold there (touch, right to left, print): its classes are dropped.
    Never,
    Levels(Vec<Level>),
}

/// Tailwind's own order: a later state wins over an earlier one.
mod rank {
    pub const CHILDREN: u32 = 1;
    pub const NOT: u32 = 2;
    pub const GROUP: u32 = 3;
    pub const PEER: u32 = 4;
    pub const SELECTION: u32 = 5;
    pub const PLACEHOLDER: u32 = 6;
    pub const BEFORE: u32 = 7;
    pub const AFTER: u32 = 8;
    pub const PLACE: u32 = 9;
    pub const READ_ONLY: u32 = 13;
    pub const EMPTY: u32 = 14;
    pub const FOCUS_WITHIN: u32 = 15;
    pub const HOVER: u32 = 16;
    pub const FOCUS: u32 = 17;
    pub const FOCUS_VISIBLE: u32 = 18;
    pub const ACTIVE: u32 = 19;
    pub const ENABLED: u32 = 20;
    pub const DISABLED: u32 = 21;
    pub const IN: u32 = 22;
    pub const HAS: u32 = 23;
    pub const ARIA: u32 = 24;
    pub const DATA: u32 = 25;
    pub const MOTION: u32 = 26;
    pub const BELOW: u32 = 100_000;
    pub const FROM: u32 = 200_000;
    pub const CONTAINER_BELOW: u32 = 300_000;
    pub const CONTAINER_FROM: u32 = 400_000;
    pub const DARK: u32 = 500_000;
    pub const STARTING: u32 = 500_001;
    pub const SELECTOR: u32 = 500_002;
}

const NEVER: [&str; 14] = [
    "rtl",
    "print",
    "forced-colors",
    "contrast-more",
    "pointer-coarse",
    "any-pointer-coarse",
    "file",
    "marker",
    "backdrop",
    "[@media(hover:none)]",
    "[&::-webkit-scrollbar]",
    "[&::-webkit-search-cancel-button]",
    "[&::-webkit-inner-spin-button]",
    "[&::-webkit-outer-spin-button]",
];

const ALWAYS: [&str; 4] = [
    "ltr",
    "pointer-fine",
    "any-pointer-fine",
    "[@media(hover:hover)]",
];

const STATES: [(&str, &str, u32); 37] = [
    ("*", "children_look(", rank::CHILDREN),
    ("**", "descendants(\"*\", ", rank::CHILDREN),
    ("not-first", "not_first(", rank::NOT),
    ("not-first-of-type", "not_first(", rank::NOT),
    ("not-last", "not_last(", rank::NOT),
    ("not-last-of-type", "not_last(", rank::NOT),
    ("not-disabled", "enabled(", rank::NOT),
    ("selection", "selection(", rank::SELECTION),
    ("placeholder", "placeholder(", rank::PLACEHOLDER),
    ("before", "before(", rank::BEFORE),
    ("after", "after(", rank::AFTER),
    ("first", "first(", rank::PLACE),
    ("first-of-type", "first(", rank::PLACE),
    ("last", "last(", rank::PLACE),
    ("last-of-type", "last(", rank::PLACE),
    ("odd", "odd(", rank::PLACE),
    ("even", "even(", rank::PLACE),
    ("open", "when_data(\"open\", ", rank::PLACE),
    ("read-only", "when_data(\"readonly\", ", rank::READ_ONLY),
    ("empty", "empty(", rank::EMPTY),
    ("focus-within", "focus_within(", rank::FOCUS_WITHIN),
    ("hover", "hover(", rank::HOVER),
    ("focus", "focus(", rank::FOCUS),
    ("focus-visible", "focus_visible(", rank::FOCUS_VISIBLE),
    ("active", "active(", rank::ACTIVE),
    ("enabled", "enabled(", rank::ENABLED),
    ("disabled", "disabled(", rank::DISABLED),
    ("motion-safe", "motion_safe(", rank::MOTION),
    ("motion-reduce", "motion_reduce(", rank::MOTION),
    ("dark", "dark(", rank::DARK),
    ("starting", "starting(", rank::STARTING),
    ("data-starting-style", "starting(", rank::STARTING),
    ("data-ending-style", "ending(", rank::STARTING),
    ("[&_svg]", "svg_look(", rank::SELECTOR),
    ("[&>svg]", "svg_look(", rank::SELECTOR),
    (
        "[&:fullscreen]",
        "when_data(\"fullscreen\", ",
        rank::SELECTOR,
    ),
    ("[&_*]", "descendants(\"*\", ", rank::SELECTOR),
];

const WINDOWS: [(&str, f32, &str, &str); 5] = [
    ("sm", 640.0, "sm(", "max_sm("),
    ("md", 768.0, "md(", "max_md("),
    ("lg", 1024.0, "lg(", "max_lg("),
    ("xl", 1280.0, "xl(", "max_xl("),
    ("2xl", 1536.0, "xl2(", "below_width(px(1536.0), "),
];

const CONTAINERS: [(&str, f32); 13] = [
    ("3xs", 256.0),
    ("2xs", 288.0),
    ("xs", 320.0),
    ("sm", 384.0),
    ("md", 448.0),
    ("lg", 512.0),
    ("xl", 576.0),
    ("2xl", 672.0),
    ("3xl", 768.0),
    ("4xl", 896.0),
    ("5xl", 1024.0),
    ("6xl", 1152.0),
    ("7xl", 1280.0),
];

fn one(open: impl Into<String>, rank: u32) -> Option<Variant> {
    let level = Level {
        open: open.into(),
        rank,
    };
    Some(Variant::Levels(vec![level]))
}

/// Reads one variant. None when it is not known.
pub fn read(text: &str) -> Option<Variant> {
    if NEVER.contains(&text) {
        return Some(Variant::Never);
    }
    if ALWAYS.contains(&text) {
        return Some(Variant::Always);
    }
    if let Some((_, open, rank)) = STATES.iter().find(|(name, ..)| *name == text) {
        return one(*open, *rank);
    }
    if let Some((_, width, open, _)) = WINDOWS.iter().find(|(name, ..)| *name == text) {
        return one(*open, rank::FROM + *width as u32);
    }
    if let Some(size) = text.strip_prefix('@') {
        return container(size);
    }
    if let Some(size) = text.strip_prefix("max-@") {
        return container(&format!("max-{size}"));
    }
    if let Some(size) = text.strip_prefix("max-") {
        return below_window(size);
    }
    if let Some(size) = text.strip_prefix("min-") {
        let width = pixels_of(size)?;
        return one(
            format!("from_width(px({width:?}), "),
            rank::FROM + width as u32,
        );
    }
    if let Some(state) = text.strip_prefix("group-") {
        return relative_state("group", state, rank::GROUP);
    }
    if let Some(state) = text.strip_prefix("peer-") {
        return relative_state("peer", state, rank::PEER);
    }
    if let Some(state) = text.strip_prefix("has-") {
        return has(state);
    }
    if let Some(state) = text.strip_prefix("not-in-") {
        let key = data_key(state)?;
        return one(format!("unless_in_data(\"{key}\", "), rank::NOT);
    }
    if let Some(state) = text.strip_prefix("not-") {
        let key = data_key(state)?;
        return one(format!("unless_data(\"{key}\", "), rank::NOT);
    }
    if let Some(state) = text.strip_prefix("in-") {
        let is_focus = state.contains("focus-visible");
        let key = if is_focus {
            "focus-visible".to_string()
        } else {
            data_key(state)?
        };
        return one(format!("in_data(\"{key}\", "), rank::IN);
    }
    if let Some(key) = data_key(text) {
        let is_aria = text.starts_with("aria-");
        let rank = if is_aria { rank::ARIA } else { rank::DATA };
        return one(format!("when_data(\"{key}\", "), rank);
    }
    selector(text)
}

fn below_window(size: &str) -> Option<Variant> {
    let known = WINDOWS.iter().find(|(name, ..)| *name == size);
    if let Some((_, width, _, open)) = known {
        return one(*open, rank::BELOW - *width as u32);
    }
    let width = pixels_of(size)?;
    one(
        format!("below_width(px({width:?}), "),
        rank::BELOW - width as u32,
    )
}

/// `[30rem]` in pixels.
fn pixels_of(size: &str) -> Option<f32> {
    let inner = size.strip_prefix('[')?.strip_suffix(']')?;
    let context = Context {
        definitions: &[],
        path: &[],
    };
    let length = parse_length(inner, &context)?;
    Some(length.px + length.rem * 16.0)
}

/// `3xl`, `3xl/app`, `max-md`, `[40rem]`.
fn container(text: &str) -> Option<Variant> {
    let (size, name) = named(text);
    let below = size.strip_prefix("max-");
    let size = below.unwrap_or(size);
    let known = CONTAINERS.iter().find(|(known, _)| *known == size);
    let width = match known {
        Some((_, width)) => *width,
        None => pixels_of(size)?,
    };
    let is_below = below.is_some();
    let method = if is_below {
        "below_container"
    } else {
        "at_container"
    };
    let open = match name {
        Some(name) => format!("{method}_named(\"{name}\", px({width:?}), "),
        None => format!("{method}(px({width:?}), "),
    };
    let rank = if is_below {
        rank::CONTAINER_BELOW - width as u32
    } else {
        rank::CONTAINER_FROM + width as u32
    };
    one(open, rank)
}

/// Cuts `data-open/item` into the state and the name of the group.
fn named(text: &str) -> (&str, Option<&str>) {
    let pieces = split_outside(text, '/');
    match pieces.as_slice() {
        [state, name] => (*state, Some(*name)),
        _ => (text, None),
    }
}

fn relative_state(relation: &str, text: &str, rank: u32) -> Option<Variant> {
    let (state, name) = named(text);
    let name = name.unwrap_or(relation);
    let own_method = match state {
        "hover" => Some("hover"),
        "focus" => Some("focus"),
        "focus-visible" => Some("focus_visible"),
        "focus-within" => Some("focus_within"),
        "active" => Some("active"),
        _ => None,
    };
    let is_group = relation == "group";
    let is_peer_method = matches!(own_method, Some("hover" | "focus" | "focus_visible"));
    let has_method = is_group || is_peer_method;
    if let (Some(method), true) = (own_method, has_method) {
        return one(format!("{relation}_{method}(\"{name}\", "), rank);
    }
    let key = relative_key(state)?;
    one(format!("{relation}_data(\"{name}\", \"{key}\", "), rank)
}

fn relative_key(state: &str) -> Option<String> {
    if let Some(inner) = state.strip_prefix("has-") {
        let key = has_key(inner)?;
        return Some(format!("has-{key}"));
    }
    if let Some(key) = data_key(state) {
        return Some(key);
    }
    if let Some(class) = state
        .strip_prefix("[.")
        .and_then(|rest| rest.strip_suffix(']'))
    {
        let is_simple = !class.contains(':');
        return is_simple.then(|| class.to_string());
    }
    let is_word = matches!(
        state,
        "first" | "last" | "disabled" | "hover" | "focus" | "focus-visible" | "checked" | "open"
    );
    is_word.then(|| state.to_string())
}

/// `data-open` is `open`, `data-[state=active]` is `state=active`, `aria-[current=page]` is `aria-current=page`.
fn data_key(text: &str) -> Option<String> {
    if let Some(name) = text.strip_prefix("data-") {
        return attribute(name);
    }
    let name = text.strip_prefix("aria-")?;
    let key = attribute(name)?;
    Some(format!("aria-{key}"))
}

fn attribute(name: &str) -> Option<String> {
    let inner = name
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'));
    let key = inner.unwrap_or(name).replace(['\'', '"', '\\'], "");
    let is_plain = key
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '=' | '_'));
    (is_plain && !key.is_empty()).then_some(key)
}

fn has(state: &str) -> Option<Variant> {
    let is_focus_visible = state.contains("focus-visible");
    if is_focus_visible {
        return one("has_focus_visible(", rank::HAS);
    }
    let is_field_focus = matches!(state, "[textarea:focus]" | "[input:focus]" | "focus");
    if is_field_focus {
        return one("focus_within(", rank::FOCUS_WITHIN);
    }
    let key = has_key(state)?;
    one(format!("has_data(\"{key}\", "), rank::HAS)
}

/// `[:checked]`, `checked`, `data-checked`, `[[data-slot=badge]]`.
fn has_key(state: &str) -> Option<String> {
    if let Some(key) = data_key(state) {
        return Some(key);
    }
    let inner = state
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(state);
    let inner = inner.strip_prefix(':').unwrap_or(inner);
    let bracketed = inner
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'));
    if let Some(attribute) = bracketed {
        return bracket_key(attribute);
    }
    let is_word = matches!(inner, "checked" | "disabled" | "focus-visible" | "invalid");
    is_word.then(|| inner.to_string())
}

/// The key of `[data-slot=x]` or `[role=checkbox]`, brackets taken off.
fn bracket_key(text: &str) -> Option<String> {
    let name = text.strip_prefix("data-").unwrap_or(text);
    attribute(name)
}

/// `[&_tr:not(:last-child)_td]`: one level for each step down, and for each condition.
fn selector(text: &str) -> Option<Variant> {
    let inner = text.strip_prefix('[')?.strip_suffix(']')?;
    let inner = inner.replace('\\', "");
    let icon_default = inner
        .strip_prefix("&_svg:not([class*=")
        .or_else(|| inner.strip_prefix("&>svg:not([class*="));
    if icon_default.is_some() {
        return one("svg_default(", rank::SELECTOR);
    }
    let Some(rest) = inner.strip_prefix('&') else {
        let mut levels = Vec::new();
        conditions(&inner, &mut levels)?;
        return Some(Variant::Levels(levels));
    };
    let mut levels = Vec::new();
    let mut rest = rest;
    let own_end = step_end(rest);
    conditions(&rest[..own_end], &mut levels)?;
    rest = &rest[own_end..];
    while !rest.is_empty() {
        let is_child = rest.starts_with('>');
        rest = &rest[1..];
        let end = step_end(rest);
        step(&rest[..end], is_child, &mut levels)?;
        rest = &rest[end..];
    }
    if levels.is_empty() {
        return None;
    }
    Some(Variant::Levels(levels))
}

fn step_end(text: &str) -> usize {
    let mut depth = 0i32;
    for (index, character) in text.char_indices() {
        match character {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            '_' | '>' if depth == 0 => return index,
            _ => {}
        }
    }
    text.len()
}

fn step(text: &str, is_child: bool, levels: &mut Vec<Level>) -> Option<()> {
    let name_end = text.find([':', '[', '.']).unwrap_or(text.len());
    let (name, mut rest) = text.split_at(name_end);
    let mut target = name.to_string();
    if name.is_empty() {
        let is_class = rest.starts_with('.');
        if is_class {
            let end = rest[1..]
                .find([':', '[', '.'])
                .map_or(rest.len(), |end| end + 1);
            target = rest[1..end].to_string();
            rest = &rest[end..];
        } else if rest.starts_with('[') {
            let close = matching(rest, 0)?;
            target = bracket_key(&rest[1..close])?;
            rest = &rest[close + 1..];
        } else {
            target = "*".to_string();
        }
    }
    let is_every_child = target == "*" && is_child;
    let open = match target.as_str() {
        "svg" => "svg_look(".to_string(),
        _ if is_every_child => "children_look(".to_string(),
        _ => format!("descendants(\"{target}\", "),
    };
    levels.push(Level {
        open,
        rank: rank::SELECTOR,
    });
    conditions(rest, levels)
}

/// `[data-selected]:not(.range-middle)`: what the element itself must be.
fn conditions(text: &str, levels: &mut Vec<Level>) -> Option<()> {
    let mut rest = text;
    while !rest.is_empty() {
        let (open, length) = condition(rest)?;
        levels.push(Level {
            open,
            rank: rank::SELECTOR,
        });
        rest = &rest[length..];
    }
    Some(())
}

fn condition(text: &str) -> Option<(String, usize)> {
    if text.starts_with('[') {
        let close = matching(text, 0)?;
        let key = bracket_key(&text[1..close])?;
        return Some((format!("when_data(\"{key}\", "), close + 1));
    }
    if let Some(class) = text.strip_prefix('.') {
        let end = class.find([':', '[', '.']).unwrap_or(class.len());
        let key = &class[..end];
        return Some((format!("when_data(\"{key}\", "), end + 1));
    }
    let fixed = [
        (":first-child", "first("),
        (":last-child", "last("),
        (":not(:first-child)", "not_first("),
        (":not(:last-child)", "not_last("),
        (":checked", "when_data(\"checked\", "),
    ];
    for (name, open) in fixed {
        if text.starts_with(name) {
            return Some((open.to_string(), name.len()));
        }
    }
    if text.starts_with(":nth-child(n+") {
        let close = matching(text, ":nth-child".len())?;
        let from: u32 = text[":nth-child(n+".len()..close].parse().ok()?;
        return Some((format!("from_child({from}, "), close + 1));
    }
    let is_negation = text.starts_with(":not(");
    let is_having = text.starts_with(":has(");
    if !is_negation && !is_having {
        return None;
    }
    let close = matching(text, ":not".len())?;
    let inner = &text[":not(".len()..close];
    let key = match inner.strip_prefix('.') {
        Some(class) => class.to_string(),
        None => bracket_key(inner.strip_prefix('[')?.strip_suffix(']')?)?,
    };
    let method = if is_negation {
        "unless_data"
    } else {
        "has_data"
    };
    Some((format!("{method}(\"{key}\", "), close + 1))
}
