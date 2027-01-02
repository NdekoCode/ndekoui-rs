//! Method calls whose name, arguments or meaning change.

use quote::{format_ident, quote};
use syn::visit_mut::VisitMut;
use syn::{Expr, ExprMethodCall};

use super::super::facts::key_of;
use super::super::index::Function;
use super::super::types::{Node, TextKind, Type};
use super::names::{EVENTS, look_name};
use super::rust::Place;
use super::{Writer, excerpt, text_of};

/// The methods of a signal here. The others go through what it holds.
const HANDLE_METHODS: &[&str] = &[
    "get",
    "cloned",
    "read",
    "peek",
    "write",
    "set",
    "with",
    "with_mut",
    "toggle",
    "try_read",
    "try_peek",
    "try_write",
    "clone",
];

const CHANGES: &[&str] = &[
    "push",
    "push_str",
    "push_back",
    "push_front",
    "pop",
    "pop_front",
    "pop_back",
    "insert",
    "remove",
    "clear",
    "extend",
    "truncate",
    "retain",
    "append",
    "swap",
    "sort",
    "sort_by",
    "sort_by_key",
    "get_mut",
    "iter_mut",
    "entry",
];

/// What leaves a look as it is.
const PLAIN_COPIES: &[&str] = &[
    "to_string",
    "to_owned",
    "into",
    "into_owned",
    "into_string",
    "as_str",
    "as_ref",
    "trim",
];

pub(super) const MARKS: &[&str] = &["mark", "pop_id", "on_mounted", "item_mark", "handle_mark"];

impl Writer<'_> {
    fn arguments(&mut self, call: &ExprMethodCall) -> Vec<Expr> {
        let arguments = call.args.iter();
        arguments.map(|argument| self.expr(argument)).collect()
    }

    pub(super) fn method_call(
        &mut self,
        expr: &Expr,
        call: &ExprMethodCall,
        place: Place,
    ) -> Option<Expr> {
        let written = self.written_call(expr, call);
        let is_look = self.is_look(expr);
        if is_look && self.is_called(expr) && !place.is_held {
            return Some(syn::parse_quote!((#written)()));
        }
        Some(written)
    }

    fn written_call(&mut self, expr: &Expr, call: &ExprMethodCall) -> Expr {
        let name = call.method.to_string();
        let joins_looks = name == "join" && self.is_look(expr);
        if joins_looks {
            let looks = self.receiver(&call.receiver);
            return syn::parse_quote!(cn(#looks));
        }
        let stays_signal =
            name == "into" && self.named(&call.receiver, "Signal") && self.named(expr, "Signal");
        if stays_signal {
            let signal = self.expr(&call.receiver);
            return syn::parse_quote!(#signal.into());
        }
        let kind = self.type_of(&call.receiver);
        let Some(kind) = kind else {
            return self.plain_call(call, &name);
        };
        if self.types.role_of(kind).is_look() {
            return self.look_method(call, &name, kind);
        }
        if let Some(inner) = self.types.argument(kind, "Option")
            && self.types.role_of(inner).is_look()
        {
            return self.optional_look_method(call, &name, inner);
        }
        let type_name = self.type_name(&call.receiver);
        if EVENTS.contains(&type_name.as_str()) {
            return self.event_method(call, &name, &type_name);
        }
        if let Some(function) = self.facts.callees.get(&key_of(call)).cloned() {
            return self.own_method(expr, call, &function);
        }
        match (type_name.as_str(), name.as_str()) {
            ("Signal" | "CopyValue", _) => self.handle_method(call, &name),
            ("Modifiers", "shift" | "alt") => {
                let receiver = self.receiver(&call.receiver);
                let field = format_ident!("{}", name);
                syn::parse_quote!(#receiver.#field)
            }
            ("Modifiers", "ctrl") => {
                let receiver = self.receiver(&call.receiver);
                syn::parse_quote!(#receiver.control)
            }
            ("Modifiers", "meta") => {
                let receiver = self.receiver(&call.receiver);
                syn::parse_quote!(#receiver.platform)
            }
            ("Modifiers", "is_empty") => {
                let receiver = self.receiver(&call.receiver);
                syn::parse_quote!(!#receiver.modified())
            }
            ("MountedData", _) if name != "clone" => self.node_call(call, &name),
            ("Element", "clone") => match &*call.receiver {
                Expr::Path(path) if self.kept_names.contains_key(&text_of(path)) => {
                    self.expr(&call.receiver)
                }
                Expr::Field(_) => self.plain_call(call, &name),
                _ => self.stopped("something drawn twice"),
            },
            ("bool", "then_some") => {
                let is_costly = call.args.first().is_some_and(|given| self.is_look(given));
                if !is_costly {
                    return self.plain_call(call, &name);
                }
                let receiver = self.receiver(&call.receiver);
                let value = self.expr(&call.args[0]);
                syn::parse_quote!(#receiver.then(|| #value))
            }
            (_, "copied") => {
                let item = self
                    .type_of(expr)
                    .and_then(|kind| match self.types.bare_node(kind) {
                        Node::Data(_, items) => items.first().copied(),
                        _ => None,
                    });
                let is_owned = item.is_some_and(|item| self.became_owned(item));
                match is_owned {
                    true => self.plain_call(call, "cloned"),
                    false => self.plain_call(call, &name),
                }
            }
            _ => self.plain_call(call, &name),
        }
    }

    fn plain_call(&mut self, call: &ExprMethodCall, name: &str) -> Expr {
        let mut call = call.clone();
        let receiver = self.receiver(&call.receiver);
        *call.receiver = receiver;
        call.method = format_ident!("{}", name, span = call.method.span());
        for argument in &mut call.args {
            *argument = self.expr(argument);
        }
        if let Some(turbofish) = &mut call.turbofish {
            self.visit_angle_bracketed_generic_arguments_mut(turbofish);
        }
        Expr::MethodCall(call)
    }

    /// `rows.push(x)` on a signal is `rows.write().push(x)`.
    fn handle_method(&mut self, call: &ExprMethodCall, name: &str) -> Expr {
        if HANDLE_METHODS.contains(&name) {
            return self.plain_call(call, name);
        }
        let receiver = self.receiver(&call.receiver);
        let mut arguments = self.arguments(call);
        match name {
            "take" => return syn::parse_quote!(std::mem::take(&mut *#receiver.write())),
            "replace" => {
                let value = arguments.pop();
                return syn::parse_quote!(std::mem::replace(&mut *#receiver.write(), #value));
            }
            "with_peek" => {
                let read = arguments.pop();
                return syn::parse_quote!((#read)(&#receiver.peek()));
            }
            _ => {}
        }
        let method = format_ident!("{}", name);
        if CHANGES.contains(&name) {
            return syn::parse_quote!(#receiver.write().#method(#(#arguments),*));
        }
        let is_own = matches!(
            name,
            "origin_scope" | "id" | "manually_drop" | "map" | "point_to"
        );
        if is_own {
            return self.stopped(format!("signal.{name}()"));
        }
        syn::parse_quote!(#receiver.read().#method(#(#arguments),*))
    }

    fn look_method(&mut self, call: &ExprMethodCall, name: &str, kind: Type) -> Expr {
        let is_plain = PLAIN_COPIES.contains(&name);
        let is_lent = self.types.is_reference(kind);
        if name == "clone" {
            let receiver = self.receiver(&call.receiver);
            return syn::parse_quote!(#receiver.clone());
        }
        if is_plain {
            let receiver = self.expr(&call.receiver);
            let is_place = matches!(receiver, Expr::Path(_));
            if is_lent && is_place {
                return syn::parse_quote!(#receiver.clone());
            }
            return receiver;
        }
        if name == "is_empty" {
            let receiver = self.receiver(&call.receiver);
            return syn::parse_quote!(#receiver.is_empty());
        }
        self.stopped(format!("a look read as a text: .{name}()"))
    }

    fn optional_look_method(&mut self, call: &ExprMethodCall, name: &str, inner: Type) -> Expr {
        let is_held = self.types.text_kind(inner) == Some(TextKind::Given);
        let receiver = self.receiver(&call.receiver);
        match name {
            "as_deref" | "as_ref" => syn::parse_quote!(#receiver.clone()),
            "unwrap_or" if is_held => {
                let other = self.held(&call.args[0]);
                syn::parse_quote!(#receiver.unwrap_or(#other))
            }
            "unwrap_or" => {
                let other = self.expr(&call.args[0]);
                syn::parse_quote!(#receiver.unwrap_or_else(|| #other))
            }
            "unwrap_or_default" if is_held => {
                syn::parse_quote!(#receiver.unwrap_or(Look::new))
            }
            _ => self.plain_call(call, name),
        }
    }

    fn event_method(&mut self, call: &ExprMethodCall, name: &str, event: &str) -> Expr {
        match name {
            "prevent_default" | "stop_propagation" => {
                let name = self.quoted(name);
                return self.parsed(quote!(#name()));
            }
            "clone" => return self.plain_call(call, name),
            _ => {}
        }
        let is_node = event == "MountedEvent" && name != "data";
        if is_node {
            return self.node_call(call, name);
        }
        let receiver = self.receiver(&call.receiver);
        match (event, name) {
            ("MountedEvent", "data") => receiver,
            (_, "data") => receiver,
            ("MouseEvent", "client_coordinates") => self.parsed(quote!(html::place_of(&#receiver))),
            ("KeyboardEvent", "key") => self.parsed(quote!(html::key_of(&#receiver))),
            ("KeyboardEvent", "is_composing") => {
                self.parsed(quote!(html::is_composing(&#receiver)))
            }
            ("KeyboardEvent", "is_auto_repeating") => syn::parse_quote!(#receiver.is_held),
            ("KeyboardEvent", "modifiers") => syn::parse_quote!(#receiver.keystroke.modifiers),
            ("MouseEvent" | "PointerEvent", "modifiers")
            | (
                "PointerEvent",
                "client_coordinates"
                | "element_coordinates"
                | "pointer_type"
                | "pointer_id"
                | "trigger_button"
                | "held_buttons",
            )
            | ("FormEvent", "value" | "checked" | "files")
            | ("ScrollEvent" | "ResizeEvent", _) => self.plain_call(call, name),
            _ => self.stopped(format!("{event}.{name}()")),
        }
    }

    /// What is asked of an element, which is its focus handle here.
    fn node_call(&mut self, call: &ExprMethodCall, name: &str) -> Expr {
        let node = self.receiver(&call.receiver);
        match name {
            "set_focus" => {
                let given = call.args.first();
                let is_plain = given.is_some_and(|given| text_of(given) == "true");
                match (is_plain, given) {
                    (false, Some(given)) => {
                        let takes = self.expr(given);
                        self.parsed(quote!(page::set_focus(&#node, #takes)))
                    }
                    _ => self.parsed(quote!(control::focus(&#node))),
                }
            }
            "get_client_rect" => self.parsed(quote!(page::rect_of(&#node))),
            "get_scroll_offset" => self.parsed(quote!(page::scroll_offset_of(&#node))),
            "scroll" => {
                let given: Vec<Expr> = call.args.iter().map(|given| self.expr(given)).collect();
                self.parsed(quote!(page::scroll_node(&#node, #(#given),*)))
            }
            "scroll_to" | "scroll_to_with_options" => {
                let given: Vec<Expr> = call.args.iter().map(|given| self.expr(given)).collect();
                self.parsed(quote!(page::reveal_node(&#node, #(#given),*)))
            }
            "get_scroll_size" => self.parsed(quote!(page::scroll_size_of(&#node))),
            _ => self.stopped(format!("node.{name}()")),
        }
    }

    fn own_method(&mut self, _: &Expr, call: &ExprMethodCall, function: &Function) -> Expr {
        let name = call.method.to_string();
        let is_action = name == "mark" && !call.args.is_empty();
        let is_mark = MARKS.contains(&name.as_str()) && !is_action;
        if is_mark && name == "mark" {
            return self.parsed(quote!(page::mark()));
        }
        if is_mark {
            let what = excerpt(&call.receiver);
            return self.stopped(format!("a mark used as a value: {what}.{name}()"));
        }
        let needs = self.needs_of(function);
        let mut arguments = self.handed(needs, &function.name);
        arguments.extend(self.arguments(call));
        let receiver = self.receiver(&call.receiver);
        let method = format_ident!("{}", self.method_name(function, &name));
        syn::parse_quote!(#receiver.#method(#(#arguments),*))
    }

    /// `presence.style()` is `presence.look()`.
    fn method_name(&mut self, function: &Function, name: &str) -> String {
        let role = self.types.role_of(function.result);
        if !role.is_look() {
            return name.to_string();
        }
        let is_there = self.rules.twins.needs_of(&function.id).is_some();
        if is_there {
            return name.to_string();
        }
        let is_by_hand = self.rules.twins.is_by_hand(&function.module);
        if !is_by_hand {
            return look_name(name);
        }
        let steps = name.split('_').map(|step| match step {
            "style" | "class" => "look",
            other => other,
        });
        let steps: Vec<&str> = steps.collect();
        steps.join("_")
    }
}
