//! The Rust around the markup: expressions, patterns and blocks.

use std::collections::{HashMap, HashSet};

use proc_macro2::Span;
use quote::{ToTokens, format_ident, quote};
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::visit_mut::{self, VisitMut};
use syn::{Block, Expr, Ident, Lit, Pat, Stmt};

use super::super::facts::key_of;
use super::super::infer::{arguments_of, mark_call};
use super::super::markup::{Part, Text};
use super::super::types::{Node, TextKind, Type};
use super::names::{look_function_name, look_name};
use super::{Writer, excerpt, text_of};

/// The hooks of the runtime that take the window and the app.
const STATE_HOOKS: &[&str] = &[
    "use_signal",
    "use_hook",
    "use_memo",
    "use_effect",
    "use_callback",
    "use_drop",
    "use_context",
    "try_use_context",
];

/// What outlives the draw.
const KEEPERS: &[&str] = &[
    "use_effect",
    "use_memo",
    "use_callback",
    "use_drop",
    "spawn",
];

const HANDLES: &[&str] = &["Signal", "CopyValue"];

#[derive(Clone, Copy, Default)]
pub(super) struct Place {
    /// A field or an element of a constant: a look there is a function.
    pub is_held: bool,
    /// Before a dot: a borrow is enough.
    pub is_receiver: bool,
}

/// Stands for an empty line until the code is printed.
pub const BLANK: &str = "blank_line_here";

fn blank_line() -> Stmt {
    let name = Ident::new(BLANK, Span::call_site());
    syn::parse_quote!(#name!();)
}

pub fn gap_before(previous_end: usize, start: usize) -> bool {
    start > previous_end + 1
}

/// The first line of something, without the comments above it.
fn start_of(node: &impl ToTokens) -> usize {
    node.span().start().line
}

fn end_of(node: &impl ToTokens) -> usize {
    let last = node.to_token_stream().into_iter().last();
    last.map_or(0, |token| token.span().end().line)
}

fn is_unit(expr: &Expr) -> bool {
    matches!(expr, Expr::Tuple(tuple) if tuple.elems.is_empty())
}

/// Turns the marks of `taken_later` into what the name is in the end: a copy, lent again.
struct Unlend<'a> {
    copied: &'a HashSet<String>,
}

impl VisitMut for Unlend<'_> {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        visit_mut::visit_expr_mut(self, expr);
        let Expr::Macro(found) = expr else {
            return;
        };
        if !found.mac.path.is_ident("__lent") {
            return;
        }
        let name = &found.mac.tokens;
        let is_copied = self.copied.contains(&name.to_string());
        *expr = match is_copied {
            true => syn::parse_quote!(&#name),
            false => syn::parse_quote!(#name),
        };
    }

    fn visit_macro_mut(&mut self, found: &mut syn::Macro) {
        let is_text = ["format", "vec", "matches"]
            .iter()
            .any(|name| found.path.is_ident(name));
        let has_mark = found.tokens.to_string().contains("__lent");
        if !(is_text && has_mark) {
            return;
        }
        let parser = syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated;
        if let Ok(mut arguments) = found.parse_body_with(parser) {
            for argument in &mut arguments {
                self.visit_expr_mut(argument);
            }
            found.tokens = quote!(#arguments);
        }
    }
}

impl VisitMut for Writer<'_> {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        self.rewrite(expr, Place::default());
    }

    fn visit_pat_mut(&mut self, pattern: &mut Pat) {
        self.rewrite_pattern(pattern);
    }

    fn visit_type_mut(&mut self, written: &mut syn::Type) {
        *written = self.written_type(written, None);
    }

    fn visit_block_mut(&mut self, block: &mut Block) {
        self.rewrite_block(block);
    }

    fn visit_macro_mut(&mut self, _: &mut syn::Macro) {}
}

impl Writer<'_> {
    pub(super) fn expr(&mut self, expr: &Expr) -> Expr {
        let mut expr = expr.clone();
        self.rewrite(&mut expr, Place::default());
        expr
    }

    pub(super) fn held(&mut self, expr: &Expr) -> Expr {
        let mut expr = expr.clone();
        let place = Place {
            is_held: true,
            ..Place::default()
        };
        self.rewrite(&mut expr, place);
        expr
    }

    pub(super) fn receiver(&mut self, expr: &Expr) -> Expr {
        let mut expr = expr.clone();
        let place = Place {
            is_receiver: true,
            ..Place::default()
        };
        self.rewrite(&mut expr, place);
        expr
    }

    fn rewrite(&mut self, expr: &mut Expr, place: Place) {
        let is_single_exit = self.facts.single_exits.remove(&key_of(expr));
        if is_single_exit {
            self.rewrite(expr, place);
            *expr = syn::parse_quote!(Roots::new().child(#expr));
            return;
        }
        let new = match &*expr {
            Expr::Lit(literal) => self.literal(expr, literal, place),
            Expr::Path(path) => self.path(expr, path, place),
            Expr::Reference(reference) => self.reference(expr, reference, place),
            Expr::Unary(unary) => self.unary(expr, unary),
            Expr::Field(field) => Some(self.field(expr, field, place)),
            Expr::Index(indexed) => Some(self.indexed(expr, indexed, place)),
            Expr::MethodCall(call) => self.method_call(expr, call, place),
            Expr::Call(call) => self.call(expr, call, place),
            Expr::Macro(found) => Some(self.invoked(&found.mac, place)),
            Expr::Struct(made) => Some(self.made(made)),
            Expr::Closure(closure) => Some(self.closure(closure, place)),
            Expr::Async(waiting) => Some(self.waiting(waiting)),
            Expr::Await(waited) => self.awaited(waited),
            Expr::Binary(binary) => self.binary(binary),
            Expr::Tuple(tuple) if place.is_held => {
                let elems: Vec<Expr> = tuple.elems.iter().map(|elem| self.held(elem)).collect();
                let mut tuple = tuple.clone();
                tuple.elems = elems.into_iter().collect();
                Some(Expr::Tuple(tuple))
            }
            Expr::Array(array) if place.is_held => {
                let elems: Vec<Expr> = array.elems.iter().map(|elem| self.held(elem)).collect();
                let mut array = array.clone();
                array.elems = elems.into_iter().collect();
                Some(Expr::Array(array))
            }
            Expr::Paren(inner) if place.is_held => {
                let inner = self.held(&inner.expr);
                Some(syn::parse_quote!((#inner)))
            }
            Expr::If(_) | Expr::Match(_) | Expr::Block(_) if place.is_held => {
                self.held_choice(expr);
                None
            }
            _ => None,
        };
        match new {
            Some(new) => *expr = new,
            None => visit_mut::visit_expr_mut(self, expr),
        }
    }

    fn held_choice(&mut self, expr: &Expr) {
        if self.is_look(expr) {
            self.stop(format!(
                "a class chosen inside a constant: {}",
                excerpt(expr)
            ));
        }
    }

    fn literal(&mut self, expr: &Expr, literal: &syn::ExprLit, place: Place) -> Option<Expr> {
        let Lit::Str(text) = &literal.lit else {
            return None;
        };
        let role = self.role_of(expr);
        if !role.is_look() {
            return None;
        }
        if role.is_text {
            let text: String = text.value().chars().take(40).collect();
            self.stop(format!("both a look and a shown text: {text}"));
            return None;
        }
        let look = self.literal_look(&text.value(), role);
        if place.is_held {
            return Some(syn::parse_quote!(|| #look));
        }
        Some(look)
    }

    /// The name of a look function of a module, as its author wrote it.
    fn look_function(&mut self, id: &str) -> String {
        let (module, name) = id.rsplit_once("::").unwrap_or(("", id));
        let made = look_function_name(name);
        let here = self.rules.twins.module_here(module);
        let is_by_hand = self.rules.twins.modules.contains(&here);
        if !is_by_hand {
            return made;
        }
        let lower = name.to_lowercase();
        let candidates = [
            made.clone(),
            lower,
            look_name(&name.to_lowercase()),
            name.to_string(),
        ];
        for candidate in candidates {
            let is_there = self
                .rules
                .twins
                .names
                .contains(&format!("{here}::{candidate}"));
            if is_there {
                return candidate;
            }
        }
        self.misses.push(format!("{here}::{made}"));
        made
    }

    pub(super) fn constant_look_name(&mut self, id: &str) -> String {
        self.look_function(id)
    }

    fn path(&mut self, expr: &Expr, path: &syn::ExprPath, place: Place) -> Option<Expr> {
        let key = key_of(&path.path);
        let is_local = self.facts.locals.contains(&key);
        let kind = self.type_of(expr)?;
        let is_look = self.types.role_of(kind).is_look();
        if is_local {
            return self.local(path, kind, place);
        }
        if let Some(id) = self.facts.constants.get(&key).cloned() {
            return self.constant(&id, path, is_look, place);
        }
        if let Some(function) = self.facts.callees.get(&key).cloned() {
            let needs = self.needs_of(&function);
            let asks = needs.window || needs.app;
            if asks {
                self.stop(format!("{}: handed on as a value", function.name));
            }
            return Some(Expr::Path(self.function_path(path, &function)));
        }
        let first = path.path.segments.first()?;
        let is_key = first.ident == "Key" && path.path.segments.len() == 2;
        if is_key && self.resolved_type("Key").is_none() {
            let mut path = path.clone();
            path.path.segments[0].ident = format_ident!("WebKey");
            return Some(Expr::Path(path));
        }
        let is_button = first.ident == "MouseButton" && self.resolved_type("MouseButton").is_none();
        if is_button {
            let last = path.path.segments.last()?;
            let button = match last.ident.to_string().as_str() {
                "Primary" => "Left",
                "Secondary" => "Right",
                "Auxiliary" => "Middle",
                _ => return None,
            };
            let button = format_ident!("{button}");
            return Some(syn::parse_quote!(MouseButton::#button));
        }
        let count = path.path.segments.len();
        let is_own_constant = is_look && count == 2;
        if is_own_constant {
            let mut path = path.clone();
            let last = path.path.segments.last_mut()?;
            last.ident = format_ident!("{}", look_function_name(&last.ident.to_string()));
            if place.is_held {
                return Some(Expr::Path(path));
            }
            return Some(syn::parse_quote!(#path()));
        }
        None
    }

    fn resolved_type(&self, name: &str) -> Option<super::Entry> {
        self.index.resolve(&self.module, &[name.to_string()])
    }

    fn local(&mut self, path: &syn::ExprPath, kind: Type, place: Place) -> Option<Expr> {
        let name = path.path.get_ident()?.to_string();
        let is_children = self.children_name.as_deref() == Some(name.as_str());
        if is_children {
            return Some(syn::parse_quote!(Roots::from(children).into_any_element()));
        }
        let is_named = matches!(self.mark_locals.get(&name), Some(Expr::MethodCall(_)));
        if is_named {
            return Some(Expr::Path(path.clone()));
        }
        let is_mark = self.mark_locals.contains_key(&name) || self.handed_mark.contains(&name);
        let is_handed = self.handed_mark.contains(&name);
        if is_handed {
            return Some(syn::parse_quote!(page::mark()));
        }
        if is_mark {
            return Some(self.stopped(format!("a mark used as a value: {name}")));
        }
        let quoted = self.quoted_texts.get(&name);
        let is_quoted = quoted.is_some_and(|quoted| text_of(quoted) != name);
        let is_script = self.scripts.contains_key(&name) || is_quoted;
        if is_script {
            return Some(self.stopped(format!("a script used as a value: {name}")));
        }
        if let Some(kept) = self.kept_names.get(&name) {
            let kept = format_ident!("{}", kept);
            return Some(syn::parse_quote!(#kept.__own()));
        }
        let expr = Expr::Path(path.clone());
        let is_called = self.is_called(&expr);
        let mut path = path.clone();
        if self.holds_look(kind) {
            path.path = Ident::new(&self.local_look(&name), Span::call_site()).into();
        }
        let is_look = self.types.role_of(kind).is_look();
        if is_look && is_called && !place.is_held {
            return Some(syn::parse_quote!(#path()));
        }
        if self.lent.is_some() {
            return Some(self.taken_later(path, kind, place));
        }
        Some(Expr::Path(path))
    }

    /// A local read by something drawn later, which takes its own copy.
    fn taken_later(&mut self, path: syn::ExprPath, kind: Type, place: Place) -> Expr {
        let name = text_of(&path);
        if self.types.is_named(kind, "Element") {
            self.drawn_locals.insert(name.clone());
        }
        let is_fixed = matches!(
            self.types.text_kind(kind),
            Some(TextKind::Static | TextKind::Given)
        );
        let is_lent = self.types.is_reference(kind) && !is_fixed;
        if !is_lent {
            if !self.is_copied(kind) {
                self.tracked.insert(name);
            }
            return Expr::Path(path);
        }
        if let Some(lent) = &mut self.lent {
            lent.insert(name, kind);
        }
        match place.is_receiver {
            true => Expr::Path(path),
            false => syn::parse_quote!(__lent!(#path)),
        }
    }

    /// Something drawn, as a closure that can draw it again.
    pub(super) fn drawn_later(&mut self, draw: impl FnOnce(&mut Self) -> Expr) -> Expr {
        let outer = self.lent.replace(HashMap::new());
        self.kept_depth += 1;
        let mut drawn = draw(self);
        self.kept_depth -= 1;
        let lent = std::mem::replace(&mut self.lent, outer).unwrap_or_default();
        let bound = super::print::bound_in(&drawn);
        let mut copies: Vec<proc_macro2::TokenStream> = Vec::new();
        let mut names: Vec<(&String, &Type)> = lent.iter().collect();
        names.sort_by_key(|(name, _)| name.as_str());
        let mut copied = HashSet::new();
        for (name, kind) in names {
            if bound.contains(name) {
                continue;
            }
            copied.insert(name.clone());
            let copy = super::props::raw_name(name);
            let is_text = self.types.leaf_of(*kind).is_some();
            let is_list = self.types.is_named(*kind, "Vec");
            copies.push(match (is_text, is_list) {
                (true, _) => quote!(let #copy = #copy.to_string();),
                (_, true) => quote!(let #copy = #copy.to_vec();),
                _ => quote!(let #copy = #copy.clone();),
            });
            if let Some(outer) = &mut self.lent {
                outer.insert(name.clone(), *kind);
            }
        }
        Unlend { copied: &copied }.visit_expr_mut(&mut drawn);
        if copies.is_empty() {
            return syn::parse_quote!(move || #drawn);
        }
        syn::parse_quote!({
            #(#copies)*
            move || #drawn
        })
    }

    fn constant(
        &mut self,
        id: &str,
        path: &syn::ExprPath,
        is_look: bool,
        place: Place,
    ) -> Option<Expr> {
        let expr = Expr::Path(path.clone());
        let is_text = self.is_called(&expr);
        if !(is_look && is_text) {
            let mut path = path.clone();
            let last = path.path.segments.last_mut()?;
            last.ident = format_ident!("{}", look_name(&last.ident.to_string()));
            return Some(Expr::Path(path));
        }
        let glides = id.ends_with("::POPOVER_GLIDE") || id.ends_with("::TOOLTIP_GLIDE");
        if glides {
            self.misses.push(format!("{}{id}", super::LEFT_OUT_NOTE));
            return Some(syn::parse_quote!(Look::new()));
        }
        let name = self.look_function(id);
        let mut path = path.clone();
        let last = path.path.segments.last_mut()?;
        last.ident = format_ident!("{}", name);
        if place.is_held {
            return Some(Expr::Path(path));
        }
        Some(syn::parse_quote!(#path()))
    }

    fn reference(
        &mut self,
        _: &Expr,
        reference: &syn::ExprReference,
        place: Place,
    ) -> Option<Expr> {
        let kind = self.type_of(&reference.expr)?;
        let is_text_look = {
            let is_plain = matches!(self.types.node(kind), Node::Text(..));
            is_plain && self.types.role_of(kind).is_look()
        };
        if is_text_look {
            let mut inner = (*reference.expr).clone();
            self.rewrite(&mut inner, place);
            return Some(inner);
        }
        if place.is_held {
            let inner = self.held(&reference.expr);
            return Some(syn::parse_quote!(&#inner));
        }
        let mutability = &reference.mutability;
        let inner = self.receiver(&reference.expr);
        Some(syn::parse_quote!(&#mutability #inner))
    }

    fn unary(&mut self, expr: &Expr, unary: &syn::ExprUnary) -> Option<Expr> {
        let is_deref = matches!(unary.op, syn::UnOp::Deref(_));
        if !is_deref {
            return None;
        }
        let kind = self.type_of(expr)?;
        let is_look = self.types.role_of(kind).is_look();
        if is_look && self.is_called(&unary.expr) {
            return Some(self.expr(&unary.expr));
        }
        let is_owned = is_look || self.became_owned(kind);
        if !is_owned {
            return None;
        }
        let inner = self.receiver(&unary.expr);
        Some(syn::parse_quote!(#inner.clone()))
    }

    fn field(&mut self, expr: &Expr, field: &syn::ExprField, place: Place) -> Expr {
        let base = self.receiver(&field.base);
        let mut member = field.member.clone();
        let kind = self.type_of(expr);
        let holds_look = kind.is_some_and(|kind| self.holds_look(kind));
        if let (true, syn::Member::Named(name)) = (holds_look, &member) {
            let name = name.to_string();
            member = syn::Member::Named(format_ident!("{}", look_name(&name)));
        }
        let read: Expr = syn::parse_quote!(#base.#member);
        self.taken_from(expr, read, place)
    }

    fn indexed(&mut self, expr: &Expr, indexed: &syn::ExprIndex, place: Place) -> Expr {
        let base = self.receiver(&indexed.expr);
        let index = self.expr(&indexed.index);
        let read: Expr = syn::parse_quote!(#base[#index]);
        self.taken_from(expr, read, place)
    }

    /// A value read inside another one: what was `Copy` and no longer is gets cloned.
    fn taken_from(&mut self, expr: &Expr, read: Expr, place: Place) -> Expr {
        let Some(kind) = self.type_of(expr) else {
            return read;
        };
        let is_look = self.types.role_of(kind).is_look();
        if is_look && self.is_called(expr) {
            if place.is_held {
                return read;
            }
            return syn::parse_quote!((#read)());
        }
        let is_borrow = place.is_receiver;
        if !is_borrow && self.became_owned(kind) {
            return syn::parse_quote!(#read.clone());
        }
        read
    }

    fn binary(&mut self, binary: &syn::ExprBinary) -> Option<Expr> {
        let kind = self.type_of(&binary.left)?;
        let is_handle = HANDLES.iter().any(|name| self.types.is_named(kind, name));
        let is_change = matches!(
            binary.op,
            syn::BinOp::AddAssign(_)
                | syn::BinOp::SubAssign(_)
                | syn::BinOp::MulAssign(_)
                | syn::BinOp::DivAssign(_)
        );
        if !(is_handle && is_change) {
            return None;
        }
        let left = self.receiver(&binary.left);
        let right = self.expr(&binary.right);
        let op = &binary.op;
        Some(syn::parse_quote!(*#left.write() #op #right))
    }

    fn awaited(&mut self, waited: &syn::ExprAwait) -> Option<Expr> {
        let Expr::MethodCall(call) = &*waited.base else {
            return None;
        };
        let owner = self.type_name(&call.receiver);
        let is_node = matches!(owner.as_str(), "MountedData" | "MountedEvent");
        is_node.then(|| self.expr(&waited.base))
    }

    fn waiting(&mut self, waiting: &syn::ExprAsync) -> Expr {
        let mut waiting = waiting.clone();
        self.kept_depth += 1;
        self.rewrite_block(&mut waiting.block);
        self.kept_depth -= 1;
        Expr::Async(waiting)
    }

    /// The value of a field that keeps something drawn.
    fn drawing(&mut self, value: &Expr) -> Expr {
        if let Expr::Path(path) = value
            && let Some(name) = path.path.get_ident()
        {
            if let Some(kept) = self.kept_names.get(&name.to_string()) {
                let kept = format_ident!("{}", kept);
                return syn::parse_quote!(#kept);
            }
            return self.stopped(format!("drawn once and kept: {name}"));
        }
        if matches!(value, Expr::Field(_)) {
            let kept = self.receiver(value);
            return syn::parse_quote!(#kept.clone());
        }
        let draw = self.drawn_later(|writer| writer.expr(value));
        syn::parse_quote!(Drawing::new(#draw))
    }

    fn made(&mut self, made: &syn::ExprStruct) -> Expr {
        let mut made = made.clone();
        self.rename_type_path(&mut made.path);
        for field in &mut made.fields {
            let holds_look = self
                .type_of(&field.expr)
                .is_some_and(|kind| self.holds_look(kind));
            let value = match self.named(&field.expr, "Element") {
                true => self.drawing(&field.expr),
                false => self.held_field(&field.expr),
            };
            if let (true, syn::Member::Named(name)) = (holds_look, &field.member) {
                let name = look_name(&name.to_string());
                field.member = syn::Member::Named(format_ident!("{}", name));
            }
            let is_same = text_of(&value) == text_of(&field.member);
            field.colon_token = (!is_same).then(Default::default);
            field.expr = value;
        }
        if let Some(rest) = &mut made.rest {
            self.rewrite(rest, Place::default());
        }
        Expr::Struct(made)
    }

    /// A field typed `&'static str` that holds a look wants a function, a `String` wants a look.
    fn held_field(&mut self, expr: &Expr) -> Expr {
        let owned = self
            .type_of(expr)
            .and_then(|kind| self.types.text_kind(kind))
            == Some(TextKind::Owned);
        if owned || self.is_static_choice(expr) {
            return self.expr(expr);
        }
        self.held(expr)
    }

    /// A function written by hand gives what the field wants.
    fn is_call_by_hand(&self, expr: &Expr) -> bool {
        let Expr::Call(call) = expr else {
            return false;
        };
        let name = text_of(&call.func);
        let pieces = self.rules.by_hand.of(&self.module);
        pieces.is_some_and(|pieces| !pieces.named(&name).is_empty())
    }

    /// A look worked out while drawing, given to a field that wants a function.
    fn is_static_choice(&mut self, expr: &Expr) -> bool {
        if !self.is_look(expr) || self.is_called(expr) {
            return false;
        }
        let is_constant = match expr {
            Expr::Lit(_) => true,
            Expr::Path(path) => self.facts.constants.contains_key(&key_of(&path.path)),
            _ => false,
        };
        if is_constant {
            return false;
        }
        if self.is_call_by_hand(expr) {
            return true;
        }
        self.stop(format!(
            "a field takes a class worked out: {}",
            excerpt(expr)
        ));
        true
    }

    pub(super) fn rename_type_path(&mut self, path: &mut syn::Path) {
        let written = syn::TypePath {
            qself: None,
            path: path.clone(),
        };
        let name = text_of(path);
        let is_own = self.resolved_type(&name).is_some();
        let is_event = super::names::EVENTS.contains(&name.as_str()) && !is_own;
        if is_event {
            self.stop(format!("an event built by hand: {}", text_of(path)));
        }
        if let syn::Type::Path(written) = self.written_type(&syn::Type::Path(written), None) {
            *path = written.path;
        }
    }

    pub(super) fn invoked(&mut self, found: &syn::Macro, place: Place) -> Expr {
        let name = found.path.segments.last();
        let name = name.map(|last| last.ident.to_string()).unwrap_or_default();
        match name.as_str() {
            "rsx" => self.drawn(found),
            "format" => self.formatted(found),
            "concat" => self.concatenated(found, place),
            "vec" => self.listed(found, place),
            "matches" => self.matched(found),
            "use_reactive" => self.stopped("use_reactive! outside an effect"),
            "panic" | "unreachable" | "assert" | "debug_assert" | "todo" => {
                Expr::Macro(syn::ExprMacro {
                    attrs: Vec::new(),
                    mac: found.clone(),
                })
            }
            other => self.stopped(format!("macro: {other}!")),
        }
    }

    fn matched(&mut self, found: &syn::Macro) -> Expr {
        let Ok(tested) = found.parse_body::<super::super::infer::Matches>() else {
            return self.stopped("matches! not read");
        };
        let subject = self.receiver(&tested.subject);
        let mut pattern = tested.pattern;
        self.rewrite_pattern(&mut pattern);
        match &tested.guard {
            Some(guard) => {
                let guard = self.expr(guard);
                syn::parse_quote!(matches!(#subject, #pattern if #guard))
            }
            None => syn::parse_quote!(matches!(#subject, #pattern)),
        }
    }

    fn listed(&mut self, found: &syn::Macro, place: Place) -> Expr {
        if let Ok(repeated) = found.parse_body::<super::super::infer::Repeated>() {
            let item = self.expr(&repeated.item);
            let count = self.expr(&repeated.count);
            return syn::parse_quote!(vec![#item; #count]);
        }
        let mut items = Vec::new();
        for argument in arguments_of(found) {
            let mut item = argument;
            self.rewrite(&mut item, place);
            items.push(item);
        }
        syn::parse_quote!(vec![#(#items),*])
    }

    fn concatenated(&mut self, found: &syn::Macro, place: Place) -> Expr {
        let mut whole = String::new();
        for argument in arguments_of(found) {
            let text = match &argument {
                Expr::Lit(literal) => match &literal.lit {
                    Lit::Str(text) => Some(text.value()),
                    _ => None,
                },
                _ => None,
            };
            let Some(text) = text else {
                return self.stopped("concat! of something else than texts");
            };
            whole.push_str(&text);
        }
        let expr = Expr::Macro(syn::ExprMacro {
            attrs: Vec::new(),
            mac: found.clone(),
        });
        let role = self.role_of(&expr);
        if !role.is_look() {
            return expr;
        }
        let look = self.literal_look(&whole, role);
        if place.is_held {
            return syn::parse_quote!(|| #look);
        }
        look
    }

    fn formatted(&mut self, found: &syn::Macro) -> Expr {
        let expr = Expr::Macro(syn::ExprMacro {
            attrs: Vec::new(),
            mac: found.clone(),
        });
        let role = self.role_of(&expr);
        let Some(format) = self.facts.format_of(found) else {
            return self.stopped(format!("format not followed: {}", excerpt(found)));
        };
        if role.is_look() {
            if role.is_text {
                self.stop(format!("both a look and a shown text: {}", excerpt(found)));
            }
            return self.text_look(&format.text, role);
        }
        self.format_text(&format.text)
    }

    /// `format!("{name} of {}", plan.total)`: plain names stay inside the text.
    pub(super) fn format_text(&mut self, text: &Text) -> Expr {
        let mut literal = String::new();
        let mut arguments: Vec<Expr> = Vec::new();
        for part in &text.parts {
            match part {
                Part::Raw(raw) => {
                    let escaped = raw.replace('{', "{{").replace('}', "}}");
                    literal.push_str(&escaped);
                }
                Part::Value { expr, format } => {
                    let value = self.receiver(expr);
                    let suffix = match format.is_empty() {
                        true => String::new(),
                        false => format!(":{format}"),
                    };
                    let name = match &value {
                        Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
                        _ => None,
                    };
                    match name {
                        Some(name) => literal.push_str(&format!("{{{name}{suffix}}}")),
                        None => {
                            literal.push_str(&format!("{{{suffix}}}"));
                            arguments.push(value);
                        }
                    }
                }
            }
        }
        let has_arguments = !arguments.is_empty();
        if has_arguments {
            return syn::parse_quote!(format!(#literal, #(#arguments),*));
        }
        syn::parse_quote!(format!(#literal))
    }

    fn call(&mut self, expr: &Expr, call: &syn::ExprCall, place: Place) -> Option<Expr> {
        if self.is_look(expr) {
            let made = text_of(&call.func);
            let given = call.args.first();
            match (made.as_str(), given) {
                ("String :: new", None) => return Some(syn::parse_quote!(Look::new())),
                (
                    "String :: from" | "Cow :: from" | "Cow :: Borrowed" | "Cow :: Owned",
                    Some(given),
                ) => {
                    return Some(self.look_value(given));
                }
                _ => {}
            }
        }
        if let Some(icon) = self.icon_call(call) {
            return Some(icon);
        }
        let Expr::Path(path) = &*call.func else {
            return self.called_value(call);
        };
        let key = key_of(&path.path);
        if self.facts.locals.contains(&key) {
            return self.called_value(call);
        }
        let name = path.path.segments.last()?.ident.to_string();
        if name == "use_cleanup_effect"
            && let Some(call) = self.reactive(&name, call)
        {
            return Some(call);
        }
        if let Some(function) = self.facts.callees.get(&key).cloned() {
            let needs = self.needs_of(&function);
            let mut arguments = self.handed(needs, &function.name);
            for (position, argument) in call.args.iter().enumerate() {
                let parameter = function.parameters.get(position);
                let is_mark = parameter.is_some_and(|parameter| parameter.is_mark.get());
                if !is_mark {
                    arguments.push(self.expr(argument));
                }
            }
            let func = self.function_path(path, &function);
            if name == "cn" {
                return Some(self.merged(&call.args));
            }
            return Some(syn::parse_quote!(#func(#(#arguments),*)));
        }
        match name.as_str() {
            "cn" => return Some(self.merged(&call.args)),
            "Some" => {
                let inner = call.args.first()?;
                let mut inner = inner.clone();
                self.rewrite(&mut inner, place);
                return Some(syn::parse_quote!(Some(#inner)));
            }
            "use_context_provider" => {
                return Some(self.stopped("a context given below"));
            }
            "eval" => {
                if let Some(run) = call
                    .args
                    .first()
                    .and_then(|given| self.script_by_hand(given))
                {
                    return Some(run);
                }
                let script = call.args.first().map(excerpt).unwrap_or_default();
                return Some(self.stopped(format!("script: {script}")));
            }
            "use_effect" | "use_memo" => {
                if let Some(call) = self.reactive(&name, call) {
                    return Some(call);
                }
            }
            "schedule_update" | "use_future" | "use_resource" | "use_coroutine" => {
                return Some(self.stopped(format!("hook of Dioxus: {name}")));
            }
            _ => {}
        }
        let is_hook = STATE_HOOKS.contains(&name.as_str());
        let is_keeper = KEEPERS.contains(&name.as_str());
        if !(is_hook || is_keeper) {
            return None;
        }
        let mut arguments: Vec<Expr> = Vec::new();
        if is_hook {
            let needs = super::Needs {
                window: true,
                app: true,
            };
            arguments = self.handed(needs, &name);
        }
        self.kept_depth += usize::from(is_keeper);
        for argument in &call.args {
            arguments.push(self.expr(argument));
        }
        self.kept_depth -= usize::from(is_keeper);
        let mut func = path.clone();
        for segment in &mut func.path.segments {
            if let syn::PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                self.visit_angle_bracketed_generic_arguments_mut(arguments);
            }
        }
        Some(syn::parse_quote!(#func(#(#arguments),*)))
    }

    /// `use_effect(use_reactive((&a,), |(a,)| ..))` and `use_effect(use_reactive!(|a| ..))`.
    fn reactive(&mut self, name: &str, call: &syn::ExprCall) -> Option<Expr> {
        let first = call.args.first()?;
        let kept = match first {
            Expr::Path(path) => self.reactive_locals.get(&text_of(path)).cloned(),
            _ => None,
        };
        let first = kept.as_ref().unwrap_or(first);
        let (values, body) = match first {
            Expr::Call(inner) => {
                let is_reactive = text_of(&inner.func).ends_with("use_reactive");
                if !is_reactive {
                    return None;
                }
                (inner.args.first()?.clone(), inner.args.get(1)?.clone())
            }
            Expr::Macro(found) => {
                let is_reactive = found.mac.path.segments.last()?.ident == "use_reactive";
                if !is_reactive {
                    return None;
                }
                let closure: syn::ExprClosure = found.mac.parse_body().ok()?;
                return Some(self.reactive_macro(name, closure));
            }
            _ => return None,
        };
        let hook = self.reactive_hook(name)?;
        let values = self.watched(&values);
        self.kept_depth += 1;
        let body = self.expr(&body);
        self.kept_depth -= 1;
        Some(syn::parse_quote!(#hook(window, cx, #values, #body)))
    }

    fn reactive_hook(&mut self, name: &str) -> Option<Ident> {
        if name == "use_memo" {
            self.stop("a memo with values beside the signals");
        }
        if name == "use_cleanup_effect" {
            return Some(format_ident!("use_reactive_cleanup_effect"));
        }
        Some(format_ident!("use_reactive_effect"))
    }

    /// The values an effect compares: they are given, not lent.
    fn watched(&mut self, values: &Expr) -> Expr {
        let items: Vec<Expr> = match values {
            Expr::Tuple(tuple) => tuple.elems.iter().cloned().collect(),
            other => {
                return self.watched_value(other);
            }
        };
        let mut given = Vec::new();
        for item in &items {
            given.push(self.watched_value(item));
        }
        syn::parse_quote!((#(#given,)*))
    }

    fn watched_value(&mut self, value: &Expr) -> Expr {
        let Expr::Reference(reference) = value else {
            return self.expr(value);
        };
        let inner = self.receiver(&reference.expr);
        let kind = self.type_of(&reference.expr);
        let is_copied = kind.is_some_and(|kind| self.is_copied(kind));
        if is_copied {
            return inner;
        }
        syn::parse_quote!(#inner.clone())
    }

    fn reactive_macro(&mut self, name: &str, closure: syn::ExprClosure) -> Expr {
        let mut names: Vec<Ident> = Vec::new();
        let mut values: Vec<Expr> = Vec::new();
        for input in &closure.inputs {
            let Pat::Ident(input) = input else {
                return self.stopped("use_reactive! with a pattern");
            };
            let name = input.ident.clone();
            let kind = self.facts.bindings.get(&key_of(&input.ident)).copied();
            let is_copied = kind.is_some_and(|kind| self.is_copied(kind));
            let value: Expr = match is_copied {
                true => syn::parse_quote!(#name),
                false => syn::parse_quote!(#name.clone()),
            };
            names.push(name);
            values.push(value);
        }
        self.kept_depth += 1;
        let body = self.expr(&closure.body);
        self.kept_depth -= 1;
        let Some(hook) = self.reactive_hook(name) else {
            return body;
        };
        syn::parse_quote!(#hook(window, cx, (#(#values,)*), move |(#(#names,)*)| #body))
    }

    /// Whether a value is copied by a plain read, here and in the source.
    pub(super) fn is_copied(&self, kind: Type) -> bool {
        match self.types.node(kind) {
            Node::Ref(_) => true,
            Node::Text(TextKind::Owned, _) => false,
            Node::Text(_, leaf) => !self.types.role(*leaf).is_look(),
            Node::Tuple(items) => items.iter().all(|item| self.is_copied(*item)),
            Node::Func(..) | Node::Open | Node::Link(_) | Node::Generic(_) => false,
            Node::Data(name, items) => match &**name {
                "Signal" | "CopyValue" | "Task" | "Icon" => true,
                "bool" | "char" | "int" | "usize" | "isize" | "f64" | "f32" | "i8" | "i16"
                | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" => true,
                "Option" => items.iter().all(|item| self.is_copied(*item)),
                name => {
                    let known = self.index.types.get(name);
                    known.is_some_and(|definition| {
                        definition.is_copy.get() && !definition.is_owned_here.get()
                    })
                }
            },
        }
    }

    fn called_value(&mut self, call: &syn::ExprCall) -> Option<Expr> {
        let func = self.receiver(&call.func);
        let arguments: Vec<Expr> = call
            .args
            .iter()
            .map(|argument| self.expr(argument))
            .collect();
        if matches!(func, Expr::Field(_)) {
            return Some(syn::parse_quote!((#func)(#(#arguments),*)));
        }
        Some(syn::parse_quote!(#func(#(#arguments),*)))
    }

    /// `cn(&[a, b])`.
    fn merged(&mut self, arguments: &syn::punctuated::Punctuated<Expr, syn::Token![,]>) -> Expr {
        let first = arguments.first();
        let list = match first {
            Some(Expr::Reference(reference)) => &*reference.expr,
            Some(other) => other,
            None => return self.stopped("cn without a list"),
        };
        let Expr::Array(array) = list else {
            return self.stopped(format!("cn of {}", excerpt(list)));
        };
        let mut looks = Vec::new();
        for item in &array.elems {
            let look = self.look_value(item);
            let is_nothing = text_of(&look) == "Look :: new ()";
            if !is_nothing {
                looks.push(look);
            }
        }
        self.joined_looks(looks)
    }

    pub(super) fn function_path(
        &mut self,
        path: &syn::ExprPath,
        function: &super::super::index::Function,
    ) -> syn::ExprPath {
        let mut path = path.clone();
        for segment in &mut path.path.segments {
            if let syn::PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                self.visit_angle_bracketed_generic_arguments_mut(arguments);
            }
        }
        let name = self.function_name(function);
        if let Some(last) = path.path.segments.last_mut() {
            last.ident = format_ident!("{}", name);
        }
        path
    }

    /// A function that gives a look says so in its name.
    pub(super) fn function_name(&self, function: &super::super::index::Function) -> String {
        if function.is_component && function.gives_shapes.get() {
            return snake(&function.name);
        }
        let gives_look = self.holds_look(function.result);
        let renamed = look_name(&function.name);
        if !gives_look || renamed == function.name {
            return function.name.clone();
        }
        let is_by_hand = self.rules.twins.needs_of(&function.id).is_some();
        if is_by_hand {
            return function.name.clone();
        }
        renamed
    }

    pub(super) fn closure(&mut self, closure: &syn::ExprClosure, _: Place) -> Expr {
        let mut closure = closure.clone();
        let names: Vec<Option<(String, String)>> = closure
            .inputs
            .iter()
            .map(|input| self.closure_name(input))
            .collect();
        for input in &mut closure.inputs {
            self.rewrite_pattern(input);
        }
        if let syn::ReturnType::Type(_, written) = &mut closure.output {
            **written = self.written_type(written, None);
        }
        self.rewrite(&mut closure.body, Place::default());
        for (input, name) in closure.inputs.iter_mut().zip(names) {
            let Some((before, after)) = name else {
                continue;
            };
            let is_ignored = before.starts_with('_');
            let is_used = super::print::mentions(&closure.body, &after);
            if !is_ignored && !is_used {
                match input {
                    Pat::Type(typed) => *typed.pat = syn::parse_quote!(_),
                    other => *other = syn::parse_quote!(_),
                }
            }
        }
        Expr::Closure(closure)
    }

    fn closure_name(&self, input: &Pat) -> Option<(String, String)> {
        let named = match input {
            Pat::Ident(named) => named,
            Pat::Type(typed) => match &*typed.pat {
                Pat::Ident(named) => named,
                _ => return None,
            },
            _ => return None,
        };
        let name = named.ident.to_string();
        let kind = self.facts.bindings.get(&key_of(&named.ident)).copied();
        let holds_look = kind.is_some_and(|kind| self.holds_look(kind));
        let after = match holds_look {
            true => self.local_look(&name),
            false => name.clone(),
        };
        Some((name, after))
    }

    pub(super) fn rewrite_pattern(&mut self, pattern: &mut Pat) {
        match pattern {
            Pat::Ident(named) => {
                let kind = self.facts.bindings.get(&key_of(&named.ident)).copied();
                let Some(kind) = kind else {
                    return;
                };
                let is_handle = HANDLES.iter().any(|name| self.types.is_named(kind, name));
                if is_handle {
                    named.mutability = None;
                }
                let name = named.ident.to_string();
                if self.holds_look(kind) {
                    named.ident = format_ident!("{}", self.local_look(&name));
                }
                if self.became_owned(kind) {
                    self.tracked.insert(named.ident.to_string());
                }
                if let Some((_, inner)) = &mut named.subpat {
                    self.rewrite_pattern(inner);
                }
            }
            Pat::Type(typed) => {
                let kind = self.facts.bindings.get(&key_of(&typed.pat)).copied();
                *typed.ty = self.written_type(&typed.ty, kind);
                self.rewrite_pattern(&mut typed.pat);
            }
            Pat::Struct(found) => {
                self.rename_type_path(&mut found.path);
                for field in &mut found.fields {
                    let before = text_of(&field.pat);
                    let kind = self.facts.bindings.get(&key_of(&field.pat)).copied();
                    let holds_look = kind.is_some_and(|kind| self.holds_look(kind));
                    self.rewrite_pattern(&mut field.pat);
                    if let (true, syn::Member::Named(name)) = (holds_look, &field.member) {
                        let name = look_name(&name.to_string());
                        field.member = syn::Member::Named(format_ident!("{}", name));
                    }
                    let is_short = field.colon_token.is_none();
                    let has_changed = before != text_of(&field.pat);
                    let is_same = text_of(&field.pat) == text_of(&field.member);
                    if is_short && has_changed && !is_same {
                        field.colon_token = Some(Default::default());
                    }
                }
            }
            Pat::TupleStruct(found) => {
                self.rename_key_path(&mut found.path);
                for inner in &mut found.elems {
                    self.rewrite_pattern(inner);
                }
            }
            Pat::Path(found) => self.rename_key_path(&mut found.path),
            _ => visit_mut::visit_pat_mut(self, pattern),
        }
    }

    fn rename_key_path(&mut self, path: &mut syn::Path) {
        let is_key = path.segments.len() == 2 && path.segments[0].ident == "Key";
        if is_key && self.resolved_type("Key").is_none() {
            path.segments[0].ident = format_ident!("WebKey");
        }
    }

    pub(super) fn rewrite_block(&mut self, block: &mut Block) {
        let mut replaced = super::scripts::Replaced::default();
        replaced.visit_block(block);
        self.replaced.extend(replaced.names);
        let count = block.stmts.len();
        let mut written: Vec<Stmt> = Vec::with_capacity(count);
        let mut previous_end = None;
        for statement in std::mem::take(&mut block.stmts) {
            let start = start_of(&statement);
            let has_gap = previous_end.is_some_and(|end| gap_before(end, start));
            previous_end = Some(end_of(&statement));
            let steps = match self.script_step(&statement) {
                Some(steps) => steps,
                None => self.statement(statement).into_iter().collect(),
            };
            if steps.is_empty() {
                continue;
            }
            if has_gap && !written.is_empty() {
                written.push(blank_line());
            }
            written.extend(steps);
        }
        block.stmts = written;
    }

    fn statement(&mut self, statement: Stmt) -> Option<Stmt> {
        let mut statement = match statement {
            Stmt::Macro(found) => {
                let expr = Expr::Macro(syn::ExprMacro {
                    attrs: found.attrs,
                    mac: found.mac,
                });
                Stmt::Expr(expr, found.semi_token)
            }
            other => other,
        };
        match &mut statement {
            Stmt::Local(local) => {
                if let (Pat::Ident(name), Some(init)) = (&local.pat, &local.init)
                    && let Expr::Struct(made) = &*init.expr
                    && made.path.is_ident("IconProps")
                {
                    self.icon_props.insert(name.ident.to_string(), made.clone());
                    return None;
                }
                if let (Pat::Ident(name), Some(init)) = (&local.pat, &local.init)
                    && let Expr::Call(call) = &*init.expr
                    && text_of(&call.func).ends_with("use_reactive")
                {
                    self.reactive_locals
                        .insert(name.ident.to_string(), (*init.expr).clone());
                    return None;
                }
                if let (Pat::Ident(name), Some(init)) = (&local.pat, &local.init)
                    && let Some(call) = mark_call(&init.expr)
                {
                    let call = Expr::MethodCall(call.clone());
                    self.mark_locals.insert(name.ident.to_string(), call);
                    let name = &name.ident;
                    return Some(syn::parse_quote!(let #name = page::mark();));
                }
                if let (Pat::Ident(name), Some(init)) = (&local.pat, &local.init)
                    && let Expr::Closure(closure) = &*init.expr
                    && super::scripts::is_mounting(closure)
                {
                    let mount = (*init.expr).clone();
                    self.mark_locals.insert(name.ident.to_string(), mount);
                    return None;
                }
                if let (Pat::Ident(name), Some(init)) = (&local.pat, &local.init)
                    && let Expr::Call(call) = &*init.expr
                    && text_of(&call.func).ends_with("hatch_of")
                {
                    self.hatch_locals
                        .insert(name.ident.to_string(), call.clone());
                    return None;
                }
                let is_drawn_later = matches!(&local.pat, Pat::Ident(name)
                    if self.drawn_locals.contains(&name.ident.to_string()));
                if let Some(init) = &mut local.init {
                    let is_made_here = !matches!(*init.expr, Expr::Path(_) | Expr::Field(_));
                    if is_drawn_later && is_made_here {
                        *init.expr = self.drawing(&init.expr);
                        return Some(Stmt::Local(local.clone()));
                    }
                    self.rewrite(&mut init.expr, Place::default());
                    if let Some((_, otherwise)) = &mut init.diverge {
                        self.rewrite(otherwise, Place::default());
                    }
                }
                self.rewrite_pattern(&mut local.pat);
                // `let _ = node.set_focus(true).await;` leaves a plain call.
                let is_ignored = matches!(local.pat, Pat::Wild(_));
                let is_focus = local.init.as_ref().is_some_and(|init| {
                    let code = text_of(&init.expr);
                    let is_given = code.starts_with("control :: focus (");
                    is_given || code.starts_with("page :: set_focus (")
                });
                if is_ignored && is_focus {
                    let init = local.init.take()?;
                    let expr = init.expr;
                    return Some(syn::parse_quote!(#expr;));
                }
            }
            Stmt::Expr(expr, _) => {
                self.rewrite(expr, Place::default());
                if is_unit(expr) {
                    return None;
                }
            }
            Stmt::Item(_) | Stmt::Macro(_) => {}
        }
        Some(statement)
    }

    pub(super) fn quoted(&self, name: &str) -> proc_macro2::TokenStream {
        let name = format_ident!("{}", name);
        quote!(#name)
    }
}

/// `StartedShape` is `started_shape`.
fn snake(name: &str) -> String {
    let mut snake = String::new();
    for letter in name.chars() {
        if letter.is_uppercase() && !snake.is_empty() {
            snake.push('_');
        }
        snake.extend(letter.to_lowercase());
    }
    snake
}
