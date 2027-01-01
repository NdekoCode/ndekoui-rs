//! Handlers: what a component or an element is given to call.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Expr, Ident, Stmt};

use super::super::markup::Value;
use super::super::types::{Node, Type};
use super::rust::Place;
use super::{Writer, excerpt};

/// A builder call for a handler, whole: `.on_click(..)`, `.when_some(..)` or `.when(..)`.
pub(super) type Step = TokenStream;

impl Writer<'_> {
    /// Runs for closures that are kept after the draw.
    pub(super) fn kept(&mut self, expr: &Expr) -> Expr {
        self.kept_depth += 1;
        let written = self.expr(expr);
        self.kept_depth -= 1;
        written
    }

    pub(super) fn handler(&mut self, builder: &str, value: &Value) -> Step {
        let expr = match value {
            Value::Expr(expr) => expr,
            Value::Text(_) => {
                self.stop(format!("a text as a handler: {builder}"));
                return Step::new();
            }
            Value::Choice {
                condition,
                then,
                otherwise,
            } => {
                if otherwise.is_some() {
                    self.stop(format!("two handlers for {builder}"));
                    return Step::new();
                }
                let condition = self.expr(condition);
                let step = self.handler(builder, then);
                return quote!(.when(#condition, |parent| parent #step));
            }
        };
        let method = format_ident!("{}", builder);
        let handler = self.handler_value(expr);
        match handler {
            Handler::Ready(handler) => quote!(.#method(#handler)),
            Handler::Optional(handler) => {
                quote!(.when_some(#handler, |parent, #method| {
                    parent.#method(move |event| #method.call(event))
                }))
            }
        }
    }

    pub(super) fn handler_value(&mut self, expr: &Expr) -> Handler {
        if let Expr::Closure(closure) = expr {
            self.kept_depth += 1;
            let written = self.closure(closure, Place::default());
            self.kept_depth -= 1;
            return Handler::Ready(self.awaited_body(expr, written));
        }
        let Some(kind) = self.type_of(expr) else {
            return Handler::Ready(self.stopped(format!("handler: {}", excerpt(expr))));
        };
        let node = self.types.bare_node(kind).clone();
        match node {
            Node::Func(..) => {
                let is_block = matches!(expr, Expr::Block(_));
                let written = match is_block {
                    true => self.kept(expr),
                    false => self.expr(expr),
                };
                Handler::Ready(written)
            }
            Node::Data(name, _) if &*name == "Callback" => {
                let given = self.expr(expr);
                Handler::Ready(self.calling(given))
            }
            Node::Data(name, items) if &*name == "Option" => {
                let is_callback = items
                    .first()
                    .is_some_and(|inner| self.types.is_named(*inner, "Callback"));
                if !is_callback {
                    let kind = self.describe(expr);
                    return Handler::Ready(self.stopped(format!("handler of type {kind}")));
                }
                Handler::Optional(self.expr(expr))
            }
            _ => {
                let kind = self.describe(expr);
                let what = excerpt(expr);
                Handler::Ready(self.stopped(format!("handler of type {kind}: {what}")))
            }
        }
    }

    /// A callback where a closure is wanted.
    fn calling(&mut self, callback: Expr) -> Expr {
        let name = match &callback {
            Expr::Path(path) => path.path.get_ident().cloned(),
            _ => None,
        };
        if let Some(name) = name {
            return syn::parse_quote!(move |event| #name.call(event));
        }
        let name = Ident::new("callback", proc_macro2::Span::call_site());
        syn::parse_quote!({
            let #name = #callback;
            move |event| #name.call(event)
        })
    }

    /// A handler that waits is a task.
    fn awaited_body(&self, source: &Expr, written: Expr) -> Expr {
        let gives_future =
            self.type_of(source)
                .is_some_and(|kind| match self.types.bare_node(kind) {
                    Node::Func(_, output) => self.types.is_named(*output, "Future"),
                    _ => false,
                });
        let Expr::Closure(mut closure) = written else {
            return written;
        };
        if !gives_future {
            return Expr::Closure(closure);
        }
        if let Expr::Block(block) = &mut *closure.body {
            let last = block.block.stmts.pop();
            if let Some(Stmt::Expr(last, None)) = last {
                block.block.stmts.push(syn::parse_quote!(spawn(#last);));
            }
            return Expr::Closure(closure);
        }
        let body = &closure.body;
        *closure.body = syn::parse_quote!({
            spawn(#body);
        });
        Expr::Closure(closure)
    }

    /// `move |event| { kept.on_mounted(event.clone()); node.set(event.data()); }`: the things the
    /// element is tied to, and what else it does once it is there.
    pub(super) fn ties_of(&self, value: &Value) -> Ties {
        let mut ties = Ties::default();
        let Value::Expr(expr) = value else {
            return ties;
        };
        match expr {
            Expr::MethodCall(call) => {
                self.add_tie(call, &mut ties);
            }
            Expr::Closure(closure) => match &*closure.body {
                Expr::MethodCall(call) => {
                    let is_tie = self.add_tie(call, &mut ties);
                    if !is_tie {
                        ties.rest = Some(expr.clone());
                    }
                }
                Expr::Block(block) => {
                    let mut rest = closure.clone();
                    let mut left = block.clone();
                    left.block.stmts.retain(|statement| {
                        let Stmt::Expr(Expr::MethodCall(call), _) = statement else {
                            return true;
                        };
                        !self.add_tie(call, &mut ties)
                    });
                    if !left.block.stmts.is_empty() {
                        *rest.body = Expr::Block(left);
                        ties.rest = Some(Expr::Closure(rest));
                    }
                }
                _ => ties.rest = Some(expr.clone()),
            },
            _ => ties.rest = Some(expr.clone()),
        }
        ties
    }

    fn add_tie(&self, call: &syn::ExprMethodCall, ties: &mut Ties) -> bool {
        let method = call.method.to_string();
        let Some(kind) = self.type_of(&call.receiver) else {
            return false;
        };
        let start = Tie {
            receiver: (*call.receiver).clone(),
            fields: Vec::new(),
            kind,
            method,
        };
        self.follow_tie(start, &mut ties.found)
    }

    fn is_whole_by_hand(&self, id: &str, module: &str) -> bool {
        let name = id.rsplit("::").next().unwrap_or(id);
        let pieces = self.rules.by_hand.of(module);
        pieces.is_some_and(|pieces| pieces.whole.contains(name))
    }

    /// A type of the item that only hands the mark on to its fields is seen through.
    fn follow_tie(&self, tie: Tie, found: &mut Vec<Tie>) -> bool {
        let Node::Data(id, _) = self.types.bare_node(tie.kind) else {
            return false;
        };
        let Some(definition) = self.index.types.get(id) else {
            return false;
        };
        let is_written = self.rules.written.contains(&definition.module);
        let is_by_hand = self.is_whole_by_hand(id, &definition.module);
        if !is_written || is_by_hand {
            let method = tie.method.as_str();
            let is_mark = super::methods::MARKS.contains(&method) || method == "measure";
            if is_mark {
                found.push(tie);
            }
            return is_mark;
        }
        let Some(handed) = self
            .rules
            .handed_marks
            .get(&format!("{id}::{}", tie.method))
        else {
            return false;
        };
        for (field, method) in handed {
            let Some(kind) = definition.field(field) else {
                continue;
            };
            let mut fields = tie.fields.clone();
            fields.push(field.clone());
            let next = Tie {
                receiver: tie.receiver.clone(),
                fields,
                kind,
                method: method.clone(),
            };
            self.follow_tie(next, found);
        }
        true
    }
}

#[derive(Default)]
pub(super) struct Ties {
    pub found: Vec<Tie>,
    pub rest: Option<Expr>,
}

/// `demo` and `["kept"]` for `demo.kept.mark()`.
pub(super) struct Tie {
    pub receiver: Expr,
    pub fields: Vec<String>,
    pub kind: Type,
    pub method: String,
}

pub(super) enum Handler {
    Ready(Expr),
    Optional(Expr),
}
