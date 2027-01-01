//! What was `Copy` on the web and is only `Clone` here: a value used again is cloned.
//!
//! The body is walked twice, in the order it runs. The first walk notes every use, the second one
//! writes `.clone()` where a value moves and is still needed.

use std::collections::{HashMap, HashSet};

use proc_macro2::Span;
use syn::visit_mut::{self, VisitMut};
use syn::{Block, Expr, Ident, Pat, Stmt};

use super::print::{mentions, words_of};
use super::text_of;

/// Marks a text that a builder keeps: it moves, or is cloned when it is used again.
const OWN: &str = "__own";

/// Methods that take their receiver.
const TAKERS: &[&str] = &[
    "and_then",
    "expect",
    "filter",
    "flatten",
    "into_iter",
    "map",
    "ok_or",
    "or",
    "or_else",
    "unwrap",
    "unwrap_or",
    "unwrap_or_default",
    "unwrap_or_else",
    "zip",
];

/// What runs its closure once.
const ONCE: &[&str] = &[
    "map_or",
    "map_or_else",
    "or_else",
    "spawn",
    "then",
    "unwrap_or_else",
    "use_drop",
    "use_hook",
    "use_signal",
    "when",
    "when_else",
    "when_none",
    "when_some",
];

#[derive(Clone, PartialEq)]
struct Turn {
    choice: usize,
    arm: usize,
    /// The arm leaves the function: nothing after it runs.
    leaves: bool,
}

struct Use {
    binding: usize,
    order: usize,
    moves: bool,
    is_repeated: bool,
    turns: Vec<Turn>,
}

struct Binding {
    is_tracked: bool,
    /// How many repeated bodies were open when it was made.
    depth: usize,
}

/// A closure that takes what it names.
struct Capture {
    order: usize,
    depth: usize,
    /// How many choices were open around it.
    turns: usize,
    names: HashMap<String, usize>,
}

enum Frame {
    Scope(HashMap<String, usize>),
    Capture(Capture),
}

struct Walk<'a> {
    tracked: &'a HashSet<String>,
    frames: Vec<Frame>,
    bindings: Vec<Binding>,
    uses: Vec<Use>,
    turns: Vec<Turn>,
    order: usize,
    choices: usize,
    depth: usize,
    /// The uses to clone. None while they are being noted.
    cloned: Option<HashSet<(usize, usize)>>,
}

pub fn settle(block: &mut Block, tracked: &HashSet<String>, names: &[String]) {
    let mut noted = Walk::new(tracked, None);
    noted.run(block, names);
    let cloned = noted.needed();
    let mut written = Walk::new(tracked, Some(cloned));
    written.run(block, names);
}

fn exclude(first: &Use, second: &Use) -> bool {
    for turn in &first.turns {
        let other = second
            .turns
            .iter()
            .find(|other| other.choice == turn.choice);
        match other {
            Some(other) if other.arm != turn.arm => return true,
            None if turn.leaves => return true,
            _ => {}
        }
    }
    false
}

fn leaves(expr: &Expr) -> bool {
    match expr {
        Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) => true,
        Expr::Block(block) => block_leaves(&block.block),
        _ => false,
    }
}

fn block_leaves(block: &Block) -> bool {
    match block.stmts.last() {
        Some(Stmt::Expr(expr, _)) => leaves(expr),
        _ => false,
    }
}

fn binds_something(pattern: &Pat) -> bool {
    let mut names = Vec::new();
    names_in(pattern, &mut names);
    !names.is_empty()
}

pub fn names_in(pattern: &Pat, names: &mut Vec<String>) {
    match pattern {
        Pat::Ident(found) => {
            let name = found.ident.to_string();
            let is_constant = name.starts_with(char::is_uppercase);
            if !is_constant {
                names.push(name);
            }
            if let Some((_, inner)) = &found.subpat {
                names_in(inner, names);
            }
        }
        Pat::Type(typed) => names_in(&typed.pat, names),
        Pat::Reference(inner) => names_in(&inner.pat, names),
        Pat::Paren(inner) => names_in(&inner.pat, names),
        Pat::Tuple(tuple) => {
            for inner in &tuple.elems {
                names_in(inner, names);
            }
        }
        Pat::TupleStruct(found) => {
            for inner in &found.elems {
                names_in(inner, names);
            }
        }
        Pat::Slice(found) => {
            for inner in &found.elems {
                names_in(inner, names);
            }
        }
        Pat::Struct(found) => {
            for field in &found.fields {
                names_in(&field.pat, names);
            }
        }
        Pat::Or(found) => {
            if let Some(first) = found.cases.first() {
                names_in(first, names);
            }
        }
        _ => {}
    }
}

impl<'a> Walk<'a> {
    fn new(tracked: &'a HashSet<String>, cloned: Option<HashSet<(usize, usize)>>) -> Self {
        Self {
            tracked,
            frames: vec![Frame::Scope(HashMap::new())],
            bindings: Vec::new(),
            uses: Vec::new(),
            turns: Vec::new(),
            order: 0,
            choices: 0,
            depth: 0,
            cloned,
        }
    }

    fn run(&mut self, block: &mut Block, names: &[String]) {
        for name in names {
            self.bind_name(name);
        }
        self.visit_block_mut(block);
    }

    fn needed(&self) -> HashSet<(usize, usize)> {
        let mut needed = HashSet::new();
        for (position, found) in self.uses.iter().enumerate() {
            if !found.moves {
                continue;
            }
            let later = &self.uses[position + 1..];
            let is_used_again = later.iter().any(|other| {
                let is_same = other.binding == found.binding;
                is_same && other.order > found.order && !exclude(found, other)
            });
            if found.is_repeated || is_used_again {
                needed.insert((found.order, found.binding));
            }
        }
        needed
    }

    fn bind_name(&mut self, name: &str) {
        let binding = self.bindings.len();
        self.bindings.push(Binding {
            is_tracked: self.tracked.contains(name),
            depth: self.depth,
        });
        for frame in self.frames.iter_mut().rev() {
            if let Frame::Scope(names) = frame {
                names.insert(name.to_string(), binding);
                return;
            }
        }
    }

    fn bind(&mut self, pattern: &Pat) {
        let mut names = Vec::new();
        names_in(pattern, &mut names);
        for name in names {
            self.bind_name(&name);
        }
    }

    /// The binding behind a name, which a closure on the way takes for itself.
    fn find(&mut self, name: &str) -> Option<usize> {
        let mut found = None;
        let mut level = self.frames.len();
        while level > 0 {
            level -= 1;
            let known = match &self.frames[level] {
                Frame::Scope(names) => names.get(name),
                Frame::Capture(capture) => capture.names.get(name),
            };
            if let Some(binding) = known {
                found = Some(*binding);
                break;
            }
        }
        let mut binding = found?;
        for level in level + 1..self.frames.len() {
            let Frame::Capture(capture) = &self.frames[level] else {
                continue;
            };
            let (order, depth, turns) = (capture.order, capture.depth, capture.turns);
            let is_tracked = self.bindings[binding].is_tracked;
            self.note_in(binding, order, true, depth, turns);
            let inner = self.bindings.len();
            self.bindings.push(Binding { is_tracked, depth });
            if let Frame::Capture(capture) = &mut self.frames[level] {
                capture.names.insert(name.to_string(), inner);
            }
            binding = inner;
        }
        Some(binding)
    }

    fn note(&mut self, binding: usize, order: usize, moves: bool, depth: usize) {
        self.note_in(binding, order, moves, depth, self.turns.len());
    }

    fn note_in(&mut self, binding: usize, order: usize, moves: bool, depth: usize, turns: usize) {
        let is_repeated = depth > self.bindings[binding].depth;
        self.uses.push(Use {
            binding,
            order,
            moves,
            is_repeated,
            turns: self.turns[..turns].to_vec(),
        });
    }

    fn next(&mut self) -> usize {
        self.order += 1;
        self.order
    }

    fn is_cloned(&self, order: usize, binding: usize) -> bool {
        let cloned = self.cloned.as_ref();
        cloned.is_some_and(|cloned| cloned.contains(&(order, binding)))
    }

    /// A value used where it stands.
    fn used(&mut self, name: &str, moves: bool) -> bool {
        let Some(binding) = self.find(name) else {
            return false;
        };
        let order = self.next();
        self.note(binding, order, moves, self.depth);
        self.is_cloned(order, binding)
    }

    fn is_tracked(&mut self, name: &str) -> bool {
        match self.find(name) {
            Some(binding) => self.bindings[binding].is_tracked,
            None => false,
        }
    }

    fn borrowed(&mut self, expr: &mut Expr) {
        let name = plain_name(expr);
        match name {
            Some(name) => {
                self.used(&name, false);
            }
            None => self.visit_expr_mut(expr),
        }
    }

    fn scoped(&mut self, work: impl FnOnce(&mut Self)) {
        self.frames.push(Frame::Scope(HashMap::new()));
        work(self);
        self.frames.pop();
    }

    fn in_arm(&mut self, choice: usize, arm: usize, leaves: bool, work: impl FnOnce(&mut Self)) {
        self.turns.push(Turn {
            choice,
            arm,
            leaves,
        });
        self.scoped(work);
        self.turns.pop();
    }

    /// A closure or a task that takes what it names, then the values to clone before it.
    fn capturing(&mut self, is_repeated: bool, work: impl FnOnce(&mut Self)) -> Vec<Ident> {
        let order = self.next();
        self.frames.push(Frame::Capture(Capture {
            order,
            depth: self.depth,
            turns: self.turns.len(),
            names: HashMap::new(),
        }));
        self.frames.push(Frame::Scope(HashMap::new()));
        let depth = self.depth;
        self.depth += usize::from(is_repeated);
        work(self);
        self.depth = depth;
        self.frames.pop();
        let Some(Frame::Capture(capture)) = self.frames.pop() else {
            return Vec::new();
        };
        let mut names: Vec<String> = capture.names.keys().cloned().collect();
        names.sort();
        let mut cloned = Vec::new();
        for name in names {
            let Some(outer) = self.find(&name) else {
                continue;
            };
            if self.is_cloned(order, outer) {
                cloned.push(Ident::new(&name, Span::call_site()));
            }
        }
        cloned
    }

    fn closure(&mut self, expr: &mut Expr, runs_once: bool) {
        let Expr::Closure(closure) = expr else {
            return;
        };
        let takes = closure.capture.is_some();
        let inputs = closure.inputs.clone();
        let body = &mut closure.body;
        let work = |walk: &mut Self| {
            for input in &inputs {
                walk.bind(input);
            }
            walk.moved(body);
        };
        if takes {
            let cloned = self.capturing(!runs_once, work);
            wrap(expr, &cloned);
            return;
        }
        let depth = self.depth;
        self.depth += usize::from(!runs_once);
        self.scoped(work);
        self.depth = depth;
    }

    /// An expression whose value goes somewhere.
    fn moved(&mut self, expr: &mut Expr) {
        self.visit_expr_mut(expr);
    }

    fn argument(&mut self, expr: &mut Expr, caller: &str) {
        if matches!(expr, Expr::Closure(_)) {
            let is_once = ONCE.contains(&caller) || is_builder_step(expr);
            self.closure(expr, is_once);
            return;
        }
        self.moved(expr);
    }

    fn holds_tracked(&mut self, expr: &Expr) -> bool {
        let closure = match expr {
            Expr::Closure(_) => expr,
            Expr::Block(block) => match block.block.stmts.last() {
                Some(Stmt::Expr(last @ Expr::Closure(_), None)) => last,
                _ => return false,
            },
            _ => return false,
        };
        let words = words_of(closure);
        words.iter().any(|word| self.is_known_tracked(word))
    }

    fn is_known_tracked(&self, name: &str) -> bool {
        for frame in self.frames.iter().rev() {
            let known = match frame {
                Frame::Scope(names) => names.get(name),
                Frame::Capture(capture) => capture.names.get(name),
            };
            if let Some(binding) = known {
                return self.bindings[*binding].is_tracked;
            }
        }
        false
    }
}

/// `|parent| parent.child(..)`: a step of a builder chain runs once.
fn is_builder_step(expr: &Expr) -> bool {
    let Expr::Closure(closure) = expr else {
        return false;
    };
    let first = closure.inputs.first();
    first.is_some_and(|first| matches!(text_of(first).as_str(), "parent" | "drawing"))
}

fn wrap(expr: &mut Expr, cloned: &[Ident]) {
    if cloned.is_empty() {
        return;
    }
    let inner = expr.clone();
    *expr = syn::parse_quote!({
        #(let #cloned = #cloned.clone();)*
        #inner
    });
}

fn plain_name(expr: &Expr) -> Option<String> {
    let Expr::Path(path) = expr else {
        return None;
    };
    path.path.get_ident().map(ToString::to_string)
}

impl VisitMut for Walk<'_> {
    fn visit_block_mut(&mut self, block: &mut Block) {
        self.scoped(|walk| {
            for statement in &mut block.stmts {
                walk.visit_stmt_mut(statement);
            }
        });
    }

    fn visit_local_mut(&mut self, local: &mut syn::Local) {
        let mut holds = false;
        if let Some(init) = &mut local.init {
            holds = self.holds_tracked(&init.expr);
            self.moved(&mut init.expr);
            if let Some((_, otherwise)) = &mut init.diverge {
                self.choices += 1;
                let choice = self.choices;
                self.in_arm(choice, 0, true, |walk| walk.visit_expr_mut(otherwise));
            }
        }
        self.bind(&local.pat);
        if holds && let Some(binding) = self.bindings.last_mut() {
            binding.is_tracked = true;
        }
    }

    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Path(_) => {
                let Some(name) = plain_name(expr) else {
                    return;
                };
                let is_tracked = self.is_tracked(&name);
                let is_cloned = self.used(&name, is_tracked);
                if is_cloned {
                    *expr = syn::parse_quote!(#expr.clone());
                }
            }
            Expr::MethodCall(call) => {
                let method = call.method.to_string();
                if method == OWN {
                    let name = plain_name(&call.receiver).unwrap_or_default();
                    let is_cloned = self.used(&name, true);
                    let receiver = &call.receiver;
                    *expr = match (self.cloned.is_some(), is_cloned) {
                        (false, _) => return,
                        (true, true) => syn::parse_quote!(#receiver.clone()),
                        (true, false) => syn::parse_quote!(#receiver),
                    };
                    return;
                }
                let takes = TAKERS.contains(&method.as_str());
                match takes {
                    true => self.moved(&mut call.receiver),
                    false => self.borrowed(&mut call.receiver),
                }
                for argument in &mut call.args {
                    self.argument(argument, &method);
                }
            }
            Expr::Call(call) => {
                let caller = text_of(&call.func);
                let caller = caller.rsplit("::").next().unwrap_or("").trim().to_string();
                self.borrowed(&mut call.func);
                for argument in &mut call.args {
                    self.argument(argument, &caller);
                }
            }
            Expr::Field(field) => self.borrowed(&mut field.base),
            Expr::Index(indexed) => {
                self.borrowed(&mut indexed.expr);
                self.moved(&mut indexed.index);
            }
            Expr::Reference(reference) => self.borrowed(&mut reference.expr),
            Expr::Unary(unary) => self.borrowed(&mut unary.expr),
            Expr::Binary(binary) => {
                self.borrowed(&mut binary.left);
                self.borrowed(&mut binary.right);
            }
            Expr::Let(tested) => {
                match binds_something(&tested.pat) {
                    true => self.moved(&mut tested.expr),
                    false => self.borrowed(&mut tested.expr),
                }
                self.bind(&tested.pat);
            }
            Expr::If(choice) => {
                self.choices += 1;
                let number = self.choices;
                self.scoped(|walk| {
                    walk.visit_expr_mut(&mut choice.cond);
                    let is_last = block_leaves(&choice.then_branch);
                    walk.in_arm(number, 0, is_last, |walk| {
                        walk.visit_block_mut(&mut choice.then_branch);
                    });
                });
                if let Some((_, otherwise)) = &mut choice.else_branch {
                    let is_last = leaves(otherwise);
                    self.in_arm(number, 1, is_last, |walk| walk.visit_expr_mut(otherwise));
                }
            }
            Expr::Match(matched) => {
                let binds = matched.arms.iter().any(|arm| binds_something(&arm.pat));
                match binds {
                    true => self.moved(&mut matched.expr),
                    false => self.borrowed(&mut matched.expr),
                }
                self.choices += 1;
                let number = self.choices;
                for (position, arm) in matched.arms.iter_mut().enumerate() {
                    let is_last = leaves(&arm.body);
                    self.in_arm(number, position, is_last, |walk| {
                        walk.bind(&arm.pat);
                        if let Some((_, guard)) = &mut arm.guard {
                            walk.visit_expr_mut(guard);
                        }
                        walk.visit_expr_mut(&mut arm.body);
                    });
                }
            }
            Expr::ForLoop(looped) => {
                self.moved(&mut looped.expr);
                self.depth += 1;
                self.scoped(|walk| {
                    walk.bind(&looped.pat);
                    walk.visit_block_mut(&mut looped.body);
                });
                self.depth -= 1;
            }
            Expr::While(looped) => {
                self.depth += 1;
                self.scoped(|walk| {
                    walk.visit_expr_mut(&mut looped.cond);
                    walk.visit_block_mut(&mut looped.body);
                });
                self.depth -= 1;
            }
            Expr::Loop(looped) => {
                self.depth += 1;
                self.visit_block_mut(&mut looped.body);
                self.depth -= 1;
            }
            Expr::Closure(_) => self.closure(expr, false),
            Expr::Async(waiting) => {
                let takes = waiting.capture.is_some();
                let block = &mut waiting.block;
                if !takes {
                    self.visit_block_mut(block);
                    return;
                }
                let cloned = self.capturing(false, |walk| walk.visit_block_mut(block));
                wrap(expr, &cloned);
            }
            Expr::Macro(found) => self.visit_macro_mut(&mut found.mac),
            _ => visit_mut::visit_expr_mut(self, expr),
        }
    }

    fn visit_field_value_mut(&mut self, field: &mut syn::FieldValue) {
        self.moved(&mut field.expr);
        let is_same = text_of(&field.expr) == text_of(&field.member);
        if !is_same && field.colon_token.is_none() {
            field.colon_token = Some(Default::default());
        }
    }

    /// `format!`, `vec!`, `matches!`: their arguments are read again as expressions.
    fn visit_macro_mut(&mut self, found: &mut syn::Macro) {
        let name = found.path.segments.last();
        let name = name.map(|last| last.ident.to_string()).unwrap_or_default();
        let is_list = name == "vec";
        if is_list {
            let parser = syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated;
            if let Ok(mut items) = found.parse_body_with(parser) {
                for item in &mut items {
                    self.moved(item);
                }
                found.tokens = quote::quote!(#items);
                return;
            }
        }
        for word in words_of(&found.tokens) {
            self.used(&word, false);
        }
    }

    fn visit_pat_mut(&mut self, _: &mut Pat) {}

    fn visit_item_mut(&mut self, _: &mut syn::Item) {}
}

/// Side effects a dropped line would lose.
const EFFECTS: &[&str] = &[
    ". set (",
    ". write (",
    ". with_mut (",
    ". call (",
    ". toggle (",
    "use_effect",
    "use_reactive_effect",
    "use_drop",
    "spawn (",
    "focus (",
    "?",
];

/// Drops the locals only the browser used: an id for a label, a node to focus.
pub fn drop_unused(block: &mut Block) {
    let mut position = block.stmts.len();
    while position > 0 {
        position -= 1;
        let rest = Block {
            brace_token: block.brace_token,
            stmts: block.stmts[position + 1..].to_vec(),
        };
        let is_dropped = {
            let Stmt::Local(local) = &mut block.stmts[position] else {
                continue;
            };
            let mut names = Vec::new();
            names_in(&local.pat, &mut names);
            let is_alone = matches!(&local.pat, Pat::Ident(_) | Pat::Type(_));
            let is_ignored = names.iter().any(|name| name.starts_with('_'));
            let is_used = names.iter().any(|name| mentions(&rest, name));
            let init = local.init.as_ref().map(|init| text_of(&init.expr));
            let init = init.unwrap_or_default();
            let has_effect = EFFECTS.iter().any(|effect| init.contains(effect));
            let is_unused = !names.is_empty() && !is_used && !is_ignored;
            if !is_unused && !is_alone {
                hide_in_tuple(&mut local.pat, &rest);
            }
            is_unused && !has_effect
        };
        if is_dropped {
            block.stmts.remove(position);
            let is_blank = |statement: Option<&Stmt>| {
                statement.is_some_and(|found| text_of(found).starts_with(super::rust::BLANK))
            };
            let has_two = match position {
                0 => is_blank(block.stmts.first()),
                _ => is_blank(block.stmts.get(position)) && is_blank(block.stmts.get(position - 1)),
            };
            if has_two {
                block.stmts.remove(position);
            }
        }
    }
}

fn hide_in_tuple(pattern: &mut Pat, rest: &Block) {
    let Pat::Tuple(tuple) = pattern else {
        return;
    };
    for inner in &mut tuple.elems {
        let Pat::Ident(named) = &*inner else {
            continue;
        };
        let name = named.ident.to_string();
        let is_hidden = name.starts_with('_') || mentions(rest, &name);
        if !is_hidden {
            *inner = syn::parse_quote!(_);
        }
    }
}
