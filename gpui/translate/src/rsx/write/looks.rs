//! Class strings and inline styles as `Look` expressions.

use proc_macro2::Span;
use quote::quote;
use syn::visit_mut::VisitMut;
use syn::{Expr, Ident};

use super::super::infer::{ends_with_space, starts_with_space};
use super::super::markup::{Part, Text};
use super::super::types::Role;
use super::{Writer, excerpt};
use crate::classes;

const COLORS: &[&str] = &[
    "color",
    "background",
    "background-color",
    "border-color",
    "outline-color",
    "fill",
    "stroke",
    "stop-color",
    "text-decoration-color",
    "caret-color",
];

const LENGTHS: &[&str] = &[
    "left",
    "right",
    "top",
    "bottom",
    "inset",
    "width",
    "height",
    "min-width",
    "min-height",
    "max-width",
    "max-height",
    "font-size",
    "gap",
    "padding",
    "margin",
    "border-radius",
];

/// What `css(..)` of the runtime reads.
const READ_AT_RUN_TIME: &[&str] = &[
    "background",
    "background-color",
    "background-image",
    "animation-delay",
    "animation-play-state",
    "box-shadow",
    "flex-grow",
    "font-family",
    "grid-column",
    "transition-delay",
    "transition-duration",
    "transition-timing-function",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "clip-path",
    "font-style",
    "inset-block",
    "inset-inline",
    "margin-bottom",
    "margin-right",
    "padding-bottom",
    "padding-left",
    "padding-right",
    "padding-top",
    "border-color",
    "border-radius",
    "bottom",
    "color",
    "fill",
    "filter",
    "height",
    "left",
    "margin-left",
    "margin-top",
    "max-height",
    "max-width",
    "min-height",
    "min-width",
    "opacity",
    "right",
    "rotate",
    "scale",
    "stroke",
    "stroke-dasharray",
    "stroke-dashoffset",
    "top",
    "transform",
    "transform-origin",
    "transition",
    "translate",
    "visibility",
    "width",
    "z-index",
];

pub const LEFT_OUT_NOTE: &str = "left out: ";

/// Paint and browser hints GPUI has no way to draw: the element is there, without that touch.
const LEFT_OUT: &[&str] = &[
    "PhoneInput",
    "-skew-",
    "[-moz-",
    "[contain-intrinsic-size:",
    "[content-visibility:",
    "[perspective:",
    "[animation-direction:reverse]",
    "[mask-image:",
    "[text-shadow:",
    "[transform:perspective(",
    "[transform:rotateX(14deg)_",
    "aspect-auto",
    "brightness-",
    "contents",
    "contrast-",
    "dark",
    "drop-shadow-",
    "grayscale",
    "justify-items-",
    "line-clamp-none",
    "max-h-[inherit]",
    "list-decimal",
    "list-disc",
    "list-inside",
    "perspective-",
    "saturate-",
    "uppercase",
];

/// The word behind its variants: `data-dragging:drop-shadow-lg` is `drop-shadow-lg`.
fn base_of(word: &str) -> &str {
    let mut depth = 0;
    let mut start = 0;
    for (at, letter) in word.char_indices() {
        match letter {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 => start = at + 1,
            _ => {}
        }
    }
    &word[start..]
}

fn is_tile_size(part: &Part) -> bool {
    matches!(part, Part::Raw(raw) if raw.contains("background-size:"))
}

/// `md:list-item` and `sm:table` only stack what they hold.
fn drawn_as_blocks(words: &str) -> String {
    let block = |word: &str| {
        let base = base_of(word);
        let is_stack = matches!(base, "list-item" | "table");
        match is_stack {
            true => format!("{}block", &word[..word.len() - base.len()]),
            false => word.to_string(),
        }
    };
    let words: Vec<String> = words.split_whitespace().map(block).collect();
    words.join(" ")
}

fn is_left_out(word: &str) -> bool {
    let is_browser_part = word.contains("::-webkit-");
    let base = base_of(word);
    is_browser_part || LEFT_OUT.iter().any(|start| base.starts_with(start))
}

/// Puts the real expressions where `style_of` was given names.
struct Fill<'a> {
    holes: &'a [Expr],
}

fn hole(position: usize) -> String {
    format!("hole_{position}")
}

fn is_tight(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Path(_)
            | Expr::Call(_)
            | Expr::MethodCall(_)
            | Expr::Field(_)
            | Expr::Lit(_)
            | Expr::Paren(_)
            | Expr::Index(_)
    )
}

impl VisitMut for Fill<'_> {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Path(path) = expr
            && let Some(name) = path.path.get_ident()
            && let Some(position) = name.to_string().strip_prefix("hole_")
            && let Ok(position) = position.parse::<usize>()
            && let Some(value) = self.holes.get(position)
        {
            let value = value.clone();
            *expr = match is_tight(&value) {
                true => value,
                false => syn::parse_quote!((#value)),
            };
            return;
        }
        syn::visit_mut::visit_expr_mut(self, expr);
    }
}

fn is_declaration_list(text: &str) -> bool {
    let has_colon = text.contains(':');
    if !has_colon {
        return false;
    }
    classes::style_of(text).unknown.is_empty()
}

impl Writer<'_> {
    pub(super) fn class_look(&mut self, words: &str) -> Expr {
        let words = drawn_as_blocks(words);
        let look = classes::look_of(&words);
        let mut has_even_rows = false;
        let is_tiled = words.contains("bg-size-[");
        for unknown in &look.unknown {
            let is_tile = is_tiled && base_of(unknown).starts_with("bg-");
            if is_tile {
                self.misses.push(format!("{LEFT_OUT_NOTE}{unknown}"));
                continue;
            }
            if is_left_out(unknown) {
                self.misses.push(format!("{LEFT_OUT_NOTE}{unknown}"));
                continue;
            }
            if unknown == "auto-rows-fr" {
                has_even_rows = true;
                continue;
            }
            self.stop(format!("class without a look: {unknown}"));
        }
        let code = self.look_code(&look.code);
        if has_even_rows {
            return syn::parse_quote!(#code.even_rows());
        }
        code
    }

    fn look_code(&mut self, code: &str) -> Expr {
        match syn::parse_str(code) {
            Ok(expr) => expr,
            Err(error) => self.stopped(format!("look code not read: {error} in {code}")),
        }
    }

    pub(super) fn literal_look(&mut self, text: &str, role: Role) -> Expr {
        let is_mixed = role.is_class && role.is_style;
        let is_style = match is_mixed {
            true => is_declaration_list(text),
            false => role.is_style,
        };
        if !is_style {
            return self.class_look(text);
        }
        self.style_look(&Text {
            parts: vec![Part::Raw(text.to_string())],
        })
    }

    pub(super) fn joined_looks(&mut self, mut looks: Vec<Expr>) -> Expr {
        if looks.is_empty() {
            return syn::parse_quote!(Look::new());
        }
        if looks.len() == 1 {
            return looks.remove(0);
        }
        syn::parse_quote!(cn([#(#looks),*]))
    }

    pub(super) fn text_look(&mut self, text: &Text, role: Role) -> Expr {
        let is_style = role.is_style && !role.is_class;
        if is_style {
            return self.style_look(text);
        }
        self.class_words(text)
    }

    /// `"flex {tone} p-2"`: the words around the values, and the values, one after the other.
    fn class_words(&mut self, text: &Text) -> Expr {
        let mut looks = Vec::new();
        let mut words = String::new();
        for (position, part) in text.parts.iter().enumerate() {
            let expr = match part {
                Part::Raw(raw) => {
                    words.push_str(raw);
                    continue;
                }
                Part::Value { expr, .. } => expr,
            };
            let before = position
                .checked_sub(1)
                .and_then(|index| text.parts.get(index));
            let after = text.parts.get(position + 1);
            let starts = before.is_none_or(ends_with_space);
            let ends = after.is_none_or(starts_with_space);
            if !(starts && ends) {
                self.stop(format!("class made from a value: {}", excerpt(expr)));
            }
            self.flush(&mut words, &mut looks);
            let value = self.look_value(expr);
            looks.push(value);
        }
        self.flush(&mut words, &mut looks);
        self.joined_looks(looks)
    }

    fn flush(&mut self, words: &mut String, looks: &mut Vec<Expr>) {
        let taken = std::mem::take(words);
        let is_blank = taken.trim().is_empty();
        if !is_blank {
            looks.push(self.class_look(&taken));
        }
    }

    /// An expression that gives a class or a style, as a `Look`.
    pub(super) fn look_value(&mut self, expr: &Expr) -> Expr {
        let inner = self
            .type_of(expr)
            .and_then(|kind| self.types.argument(kind, "Option"));
        let is_look = match inner {
            Some(inner) => self.types.role_of(inner).is_look(),
            None => self.is_look(expr),
        };
        if !is_look {
            let kind = self.describe(expr);
            return self.stopped(format!("look from {kind}: {}", excerpt(expr)));
        }
        let value = self.expr(expr);
        if inner.is_some() {
            return syn::parse_quote!(#value.unwrap_or_default());
        }
        value
    }

    fn style_look(&mut self, text: &Text) -> Expr {
        let mut looks = Vec::new();
        let mut known: Vec<Part> = Vec::new();
        let mut worked_out: Vec<Part> = Vec::new();
        let is_tiled = text.parts.iter().any(is_tile_size);
        for declaration in declarations_of(text) {
            if let (true, [Part::Raw(raw)]) = (is_tiled, declaration.as_slice())
                && raw.trim_start().starts_with("background-")
            {
                self.misses.push(format!("{LEFT_OUT_NOTE}{raw}"));
                continue;
            }
            if let [Part::Value { expr, .. }] = declaration.as_slice() {
                self.flush_style(&mut known, &mut looks);
                self.flush_css(&mut worked_out, &mut looks);
                let value = self.look_value(expr);
                looks.push(value);
                continue;
            }
            if let Some(url) = picture_of(&declaration) {
                self.flush_style(&mut known, &mut looks);
                self.flush_css(&mut worked_out, &mut looks);
                let url = self.lent_value(url);
                looks.push(syn::parse_quote!(Look::new().picture(#url)));
                continue;
            }
            if let Some(hatch) = self.hatched(&declaration) {
                self.flush_style(&mut known, &mut looks);
                self.flush_css(&mut worked_out, &mut looks);
                looks.push(hatch);
                continue;
            }
            if let Some(variable) = self.named_color(&declaration) {
                self.flush_style(&mut known, &mut looks);
                self.flush_css(&mut worked_out, &mut looks);
                looks.push(variable);
                continue;
            }
            let is_known = self.has_style(&declaration);
            match is_known {
                true => {
                    self.flush_css(&mut worked_out, &mut looks);
                    known.extend(declaration);
                    known.push(Part::Raw(";".to_string()));
                }
                false => {
                    self.flush_style(&mut known, &mut looks);
                    self.check_css(&declaration);
                    if !worked_out.is_empty() {
                        worked_out.push(Part::Raw(";".to_string()));
                    }
                    worked_out.extend(declaration);
                }
            }
        }
        self.flush_style(&mut known, &mut looks);
        self.flush_css(&mut worked_out, &mut looks);
        self.joined_looks(looks)
    }

    /// `background-image:{hatch}`, with `let hatch = hatch_of("var(--warning)", 60.0);` above.
    fn hatched(&mut self, declaration: &[Part]) -> Option<Expr> {
        let [Part::Raw(before), Part::Value { expr, .. }] = declaration else {
            return None;
        };
        if before != "background-image:" {
            return None;
        }
        let Expr::Path(path) = expr else {
            return None;
        };
        let name = path.path.get_ident()?.to_string();
        let call = self.hatch_locals.get(&name)?.clone();
        let [color, strength] = call.args.iter().collect::<Vec<_>>()[..] else {
            return None;
        };
        let function = &call.func;
        let color = self.lent_value(color);
        let strength = self.expr(strength);
        Some(syn::parse_quote!(Look::new().hatch(#function(css_color(#color), #strength))))
    }

    /// `--chip:var(--{token})`
    fn named_color(&mut self, declaration: &[Part]) -> Option<Expr> {
        let [
            Part::Raw(before),
            Part::Value { expr, .. },
            Part::Raw(after),
        ] = declaration
        else {
            return None;
        };
        let name = before.strip_suffix(":var(--")?;
        let is_variable = name.starts_with("--") && after == ")";
        if !is_variable {
            return None;
        }
        let name = name.trim_start_matches("--");
        let token = self.lent_value(expr);
        Some(syn::parse_quote!(Look::new().var(#name, css_color(#token))))
    }

    /// Whether a declaration has a look now, its values being numbers, colours or lengths.
    fn has_style(&self, declaration: &[Part]) -> bool {
        let mut css = String::new();
        for (position, part) in declaration.iter().enumerate() {
            match part {
                Part::Raw(raw) => css.push_str(raw),
                Part::Value { expr, .. } => {
                    let ends = position + 1 == declaration.len();
                    let is_readable = !self.is_text(expr) || reader_of(&css, ends).is_some();
                    if !is_readable {
                        return false;
                    }
                    css.push_str(&format!("{{{}}}", hole(position)));
                }
            }
        }
        classes::style_of(&css).unknown.is_empty()
    }

    fn is_text(&self, expr: &Expr) -> bool {
        let kind = self.type_of(expr);
        kind.is_some_and(|kind| self.types.leaf_of(kind).is_some())
    }

    /// The runtime reads the common properties of a style that is only known as the app runs.
    fn check_css(&mut self, declaration: &[Part]) {
        let shown: String = declaration.iter().map(shown_part).collect();
        let property = shown.split(':').next().unwrap_or("").trim();
        let is_mask = property.starts_with("mask-") || property.starts_with("-webkit-mask");
        if is_mask {
            self.misses.push(format!("{LEFT_OUT_NOTE}{property}"));
            return;
        }
        let is_read = READ_AT_RUN_TIME.contains(&property);
        // Tiles, stripes that repeat and shapes other than a box have nothing to be drawn with.
        let is_beyond = ["repeating-", "url(", "conic-", "px", "circle(", "polygon("]
            .iter()
            .any(|part| property.ends_with("image") && shown.contains(part));
        let is_cut_in_shape = property == "clip-path" && !shown.contains("inset(");
        let is_mixed_background = property == "background" && shown.contains("gradient(");
        if !is_read || is_beyond || is_cut_in_shape || is_mixed_background {
            self.stop(format!("style without a look: {shown}"));
        }
    }

    fn flush_css(&mut self, parts: &mut Vec<Part>, looks: &mut Vec<Expr>) {
        let text = Text {
            parts: std::mem::take(parts),
        };
        if text.parts.is_empty() {
            return;
        }
        looks.push(match text.as_static() {
            Some(whole) => syn::parse_quote!(css(#whole)),
            None => {
                let written = self.format_text(&text);
                syn::parse_quote!(css(&#written))
            }
        });
    }

    fn flush_style(&mut self, parts: &mut Vec<Part>, looks: &mut Vec<Expr>) {
        let mut css = String::new();
        let mut holes: Vec<Expr> = Vec::new();
        for part in std::mem::take(parts) {
            let expr = match part {
                Part::Raw(raw) => {
                    css.push_str(&raw);
                    continue;
                }
                Part::Value { expr, .. } => expr,
            };
            let value = self.style_hole(&expr, &css);
            css.push('{');
            css.push_str(&hole(holes.len()));
            css.push('}');
            holes.push(value);
        }
        let is_blank = css.trim_matches([' ', ';', '\n']).is_empty();
        if is_blank {
            return;
        }
        let look = classes::style_of(&css);
        let is_tiled = css.contains("background-size:");
        for unknown in &look.unknown {
            let is_tile = is_tiled && unknown.starts_with("background-");
            let is_mask = unknown.starts_with("mask-") || unknown.starts_with("-webkit-mask");
            if is_tile || is_mask {
                self.misses.push(format!("{LEFT_OUT_NOTE}{unknown}"));
                continue;
            }
            self.stop(format!("style without a look: {unknown}"));
        }
        let mut code = self.look_code(&look.code);
        Fill { holes: &holes }.visit_expr_mut(&mut code);
        looks.push(code);
    }

    /// A number goes in as it is. A text that holds a whole colour or length is read as one.
    fn style_hole(&mut self, expr: &Expr, css: &str) -> Expr {
        let value = self.expr(expr);
        if !self.is_text(expr) {
            return value;
        }
        let last = css.rsplit(';').next().unwrap_or(css);
        let Some(reader) = reader_of(last, true) else {
            return self.stopped(format!("style made from a text: {last}"));
        };
        let reader = Ident::new(reader, Span::call_site());
        let kind = self.type_of(expr);
        let is_reference = kind.is_some_and(|kind| self.types.is_borrowed_text(kind));
        if is_reference {
            return self.parsed(quote!(#reader(#value)));
        }
        self.parsed(quote!(#reader(&#value)))
    }
}

/// `background-image:url({url})`
fn picture_of(declaration: &[Part]) -> Option<&Expr> {
    let [
        Part::Raw(before),
        Part::Value { expr, .. },
        Part::Raw(after),
    ] = declaration
    else {
        return None;
    };
    let before = before.trim_end_matches('"');
    let after = after.trim_start_matches('"');
    let is_picture = before == "background-image:url(" && after == ")";
    is_picture.then_some(expr)
}

/// What reads the whole value of a declaration from a text.
fn reader_of(declaration: &str, ends: bool) -> Option<&'static str> {
    let (property, written) = declaration.split_once(':')?;
    let property = property.trim();
    let is_alone = written.trim().is_empty() && ends;
    if !is_alone {
        return None;
    }
    let is_color = COLORS.contains(&property) || property.starts_with("--");
    if is_color {
        return Some("css_color");
    }
    LENGTHS.contains(&property).then_some("css_length")
}

fn shown_part(part: &Part) -> String {
    match part {
        Part::Raw(raw) => raw.clone(),
        Part::Value { expr, .. } => format!("{{{}}}", excerpt(expr)),
    }
}

/// The declarations of a style, split at the semicolons of its own text.
fn declarations_of(text: &Text) -> Vec<Vec<Part>> {
    let mut declarations = Vec::new();
    let mut current: Vec<Part> = Vec::new();
    for part in &text.parts {
        let Part::Raw(raw) = part else {
            current.push(part.clone());
            continue;
        };
        for (position, piece) in raw.split(';').enumerate() {
            if position > 0 {
                declarations.push(std::mem::take(&mut current));
            }
            let is_first = current.is_empty();
            let piece = match is_first {
                true => piece.trim_start(),
                false => piece,
            };
            if !piece.is_empty() {
                current.push(Part::Raw(piece.to_string()));
            }
        }
    }
    declarations.push(current);
    declarations.retain(|declaration| !declaration.is_empty());
    declarations
}
