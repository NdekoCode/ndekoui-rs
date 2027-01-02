//! What a function gives back: the expressions its body ends on.

use syn::visit::Visit;
use syn::{Block, Expr, Stmt};

use super::super::facts::{Facts, key_of};
use super::super::index::Function;
use super::super::markup::Node;
use super::super::types::Types;

const SHAPES: &[&str] = &[
    "circle", "ellipse", "g", "line", "path", "polygon", "polyline", "rect",
];

pub enum Exit {
    Drawn(syn::Macro),
    Other(Box<Expr>),
}

struct Returns {
    found: Vec<Exit>,
}

impl<'a> Visit<'a> for Returns {
    fn visit_expr_return(&mut self, returned: &'a syn::ExprReturn) {
        if let Some(value) = &returned.expr {
            ends_of(value, &mut self.found);
        }
    }

    fn visit_expr_closure(&mut self, _: &'a syn::ExprClosure) {}

    fn visit_expr_async(&mut self, _: &'a syn::ExprAsync) {}

    fn visit_item(&mut self, _: &'a syn::Item) {}
}

fn is_drawing(found: &syn::Macro) -> bool {
    let last = found.path.segments.last();
    last.is_some_and(|last| last.ident == "rsx")
}

fn ends_of(expr: &Expr, found: &mut Vec<Exit>) {
    match expr {
        Expr::Macro(invoked) if is_drawing(&invoked.mac) => {
            found.push(Exit::Drawn(invoked.mac.clone()));
        }
        Expr::If(choice) => {
            last_of(&choice.then_branch, found);
            if let Some((_, otherwise)) = &choice.else_branch {
                ends_of(otherwise, found);
            }
        }
        Expr::Match(matched) => {
            for arm in &matched.arms {
                ends_of(&arm.body, found);
            }
        }
        Expr::Block(block) => last_of(&block.block, found),
        Expr::Paren(inner) => ends_of(&inner.expr, found),
        Expr::Return(_) => {}
        other => found.push(Exit::Other(Box::new(other.clone()))),
    }
}

fn last_of(block: &Block, found: &mut Vec<Exit>) {
    match block.stmts.last() {
        Some(Stmt::Expr(expr, None)) => ends_of(expr, found),
        Some(Stmt::Macro(invoked)) if is_drawing(&invoked.mac) => {
            found.push(Exit::Drawn(invoked.mac.clone()));
        }
        _ => {}
    }
}

pub fn exits_of(block: &Block) -> Vec<Exit> {
    let mut returns = Returns { found: Vec::new() };
    returns.visit_block(block);
    last_of(block, &mut returns.found);
    returns.found
}

/// Whether an element function draws several elements side by side.
pub fn draws_many(function: &Function, block: &Block, facts: &mut Facts, types: &Types) -> bool {
    let is_drawn = types.is_named(function.result, "Element");
    if !is_drawn || function.is_handed_on.get() {
        return false;
    }
    let kept = function.parameters.iter();
    let keeps_children = kept
        .clone()
        .any(|given| given.name == "children" && given.is_kept.get());
    let has_children = function.is_component && !keeps_children;
    exits_of(block).iter().any(|exit| match exit {
        Exit::Drawn(found) => {
            let nodes = facts.markup_of(found);
            are_many(&nodes, facts, has_children)
        }
        Exit::Other(expr) => calls_many(expr, facts),
    })
}

/// Whether an element function only draws what goes inside an `svg`.
pub fn draws_shapes(function: &Function, block: &Block, facts: &mut Facts, types: &Types) -> bool {
    let is_drawn = types.is_named(function.result, "Element");
    if !is_drawn {
        return false;
    }
    let mut has_shape = false;
    for exit in exits_of(block) {
        let nodes = match &exit {
            Exit::Drawn(found) => facts.markup_of(found),
            Exit::Other(expr) => {
                let is_shape = calls_shapes(expr, facts);
                if !is_shape {
                    return false;
                }
                has_shape = true;
                continue;
            }
        };
        has_shape |= !nodes.is_empty();
        if !nodes.iter().all(|node| is_shape(node, facts)) {
            return false;
        }
    }
    has_shape
}

fn is_shape(node: &Node, facts: &Facts) -> bool {
    match node {
        Node::Element(element) => SHAPES.contains(&element.tag.as_str()),
        Node::Component(component) => {
            let function = facts.components.get(&key_of(&component.path));
            function.is_some_and(|function| function.gives_shapes.get())
        }
        Node::Value(value) => calls_shapes(value, facts),
        Node::Choice(choice) => {
            let otherwise = choice.otherwise.as_deref().unwrap_or_default();
            let mut nodes = choice.then.iter().chain(otherwise);
            nodes.all(|node| is_shape(node, facts))
        }
        Node::Loop(looped) => looped.body.iter().all(|node| is_shape(node, facts)),
        Node::Text(_) => false,
    }
}

pub fn calls_shapes(expr: &Expr, facts: &Facts) -> bool {
    called(expr, facts).is_some_and(|function| function.gives_shapes.get())
}

/// Whether these roots are something else than one element.
pub fn are_many(nodes: &[Node], facts: &Facts, has_children: bool) -> bool {
    match nodes {
        [] => false,
        [Node::Loop(_)] => true,
        [Node::Choice(choice)] => {
            let otherwise = choice.otherwise.as_deref().unwrap_or_default();
            are_many(&choice.then, facts, has_children) || are_many(otherwise, facts, has_children)
        }
        [Node::Component(component)] => {
            let function = facts.components.get(&key_of(&component.path));
            function.is_some_and(|function| function.is_component && function.gives_many.get())
        }
        [Node::Value(value)] => {
            let is_children = matches!(value, Expr::Path(path) if path.path.is_ident("children"));
            (is_children && has_children) || calls_many(value, facts)
        }
        [_] => false,
        _ => true,
    }
}

/// Notes which `rsx!` of a body are given back, for the writer.
pub fn note_exits(function: &Function, block: &Block, facts: &mut Facts) {
    let exits = exits_of(block);
    facts.exits.clear();
    facts.single_exits.clear();
    let count = exits.len();
    for exit in &exits {
        match exit {
            Exit::Drawn(found) => {
                facts.exits.insert(key_of(found));
            }
            Exit::Other(expr) => {
                let gives_many = calls_many(expr, facts);
                if function.gives_many.get() && !gives_many {
                    facts.single_exits.insert(key_of(expr));
                }
            }
        }
    }
    facts.gives_many = function.gives_many.get();
    facts.gives_shapes = function.gives_shapes.get();
    let is_single = count == 1;
    facts.is_plain_exit = function.is_component && is_single;
}

fn called<'f>(expr: &Expr, facts: &'f Facts) -> Option<&'f Function> {
    let Expr::Call(call) = expr else {
        return None;
    };
    let Expr::Path(path) = &*call.func else {
        return None;
    };
    let function = facts.callees.get(&key_of(&path.path))?;
    Some(function)
}

fn calls_many(expr: &Expr, facts: &Facts) -> bool {
    called(expr, facts).is_some_and(|function| function.gives_many.get())
}
