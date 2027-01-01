//! Attributes of elements and props of components, as builder calls.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Expr;

use super::super::index::Function;
use super::super::infer::given_name;
use super::super::markup::{Attribute, Component, Part, Text, Value};
use super::super::twins::Slot;
use super::super::types::{Node, Role};
use super::markup::Chain;
use super::names::{event_builder, look_name};
use super::props::{Prop, Shape};
use super::{Writer, excerpt, text_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    /// `div()`: a look, a role and a name.
    Plain,
    /// An element of `ndekoui_gpui::html`: it also hears events and takes the focus.
    Tag,
    /// A component.
    Made,
}

const CLASS: Role = Role {
    is_class: true,
    is_style: false,
    is_text: false,
};
const STYLE: Role = Role {
    is_class: false,
    is_style: true,
    is_text: false,
};

/// Attributes only a browser reads.
const WEB_ONLY: &[&str] = &[
    "autocapitalize",
    "autocomplete",
    "autocorrect",
    "cite",
    "datetime",
    "decoding",
    "dir",
    "draggable",
    "enterkeyhint",
    "fetchpriority",
    "inputmode",
    "lang",
    "loading",
    "max",
    "min",
    "multiple",
    "name",
    "novalidate",
    "rel",
    "scope",
    "spellcheck",
    "step",
    "summary",
    "target",
    "translate",
    "wrap",
    "xmlns",
];

/// ARIA states GPUI has no word for.
const UNSPOKEN: &[&str] = &[
    "aria-atomic",
    "aria-autocomplete",
    "aria-controls",
    "aria-describedby",
    "aria-details",
    "aria-errormessage",
    "aria-hidden",
    "aria-labelledby",
    "aria-live",
    "aria-modal",
    "aria-owns",
    "aria-readonly",
    "aria-relevant",
    "aria-required",
    "aria-roledescription",
    "aria-sort",
    "aria-activedescendant",
    "aria-multiselectable",
];

/// ARIA states a class can read, which are builders of `ndekoui_gpui::html`.
const STATES: &[&str] = &[
    "aria-busy",
    "aria-checked",
    "aria-disabled",
    "aria-expanded",
    "aria-invalid",
    "aria-pressed",
    "aria-selected",
];

const NUMBERS: &[(&str, &str)] = &[
    ("aria-valuenow", "aria_numeric_value"),
    ("aria-valuemin", "aria_min_numeric_value"),
    ("aria-valuemax", "aria_max_numeric_value"),
];

const COUNTS: &[(&str, &str)] = &[
    ("aria-level", "aria_level"),
    ("aria-posinset", "aria_position_in_set"),
    ("aria-setsize", "aria_size_of_set"),
    ("aria-rowindex", "aria_row_index"),
    ("aria-colindex", "aria_column_index"),
    ("aria-rowcount", "aria_row_count"),
    ("aria-colcount", "aria_column_count"),
];

const TEXTS: &[(&str, &str)] = &[
    ("aria-label", "aria_label"),
    ("aria-description", "aria_description"),
    ("aria-valuetext", "aria_value"),
    ("aria-placeholder", "aria_placeholder"),
    ("aria-keyshortcuts", "aria_keyshortcuts"),
    ("alt", "aria_label"),
];

const TAG_TEXTS: &[&str] = &[
    "accept",
    "href",
    "name",
    "placeholder",
    "title",
    "type",
    "value",
    "initial_value",
];

const TAG_FLAGS: &[&str] = &[
    "checked",
    "disabled",
    "inert",
    "initial_checked",
    "multiple",
    "readonly",
    "required",
];

const TAG_NUMBERS: &[&str] = &[
    "cols",
    "colspan",
    "max",
    "maxlength",
    "min",
    "minlength",
    "rows",
    "rowspan",
    "step",
];

/// What moves or measures an element without a place in the layout.
const CARRIED: &[&str] = &[
    "Presence",
    "Travel",
    "SlideItem",
    "Drag",
    "Morph",
    "KeyframeLoopMark",
    "Draggable",
    "Sortable",
];

const PROBED: &[&str] = &[
    "Autoplay",
    "Session",
    "NarrowBox",
    "MeasuredElement",
    "DragArea",
    "ElementInView",
    "ScrollThrough",
    "DroppableHandle",
];

fn builder_in(list: &[(&str, &'static str)], name: &str) -> Option<&'static str> {
    let found = list.iter().find(|(known, _)| *known == name);
    found.map(|(_, builder)| *builder)
}

impl Writer<'_> {
    /// `onscroll: move |event| follow.update_pinned(event)` and `onresize: move |_| follow.follow()`:
    /// the probe of `follow` sees both by itself.
    pub(super) fn is_seen_by_probe(&self, attribute: &Attribute) -> bool {
        let is_watched = matches!(attribute.name.as_str(), "onscroll" | "onresize");
        let Value::Expr(Expr::Closure(closure)) = &attribute.value else {
            return false;
        };
        let mut body = &*closure.body;
        if let Expr::Block(block) = body
            && let [syn::Stmt::Expr(only, _)] = block.block.stmts.as_slice()
        {
            body = only;
        }
        let Expr::MethodCall(call) = body else {
            return false;
        };
        let is_follow = self.type_of(&call.receiver).is_some_and(|kind| {
            matches!(self.types.bare_node(kind), Node::Data(name, _) if name.ends_with("FollowBottom"))
        });
        is_watched && is_follow
    }

    /// Whether an element needs more than a box: a handler, the focus, a state.
    pub(super) fn asks_for_tag(&self, attributes: &[Attribute]) -> bool {
        attributes.iter().any(|attribute| {
            let name = attribute.name.as_str();
            let is_event = name.starts_with("on") && event_builder(name).is_some();
            let ties = self.ties_of(&attribute.value);
            let is_mark = !ties.found.is_empty() && ties.rest.is_none();
            let is_submit = name == "onsubmit";
            let is_handler = is_event && !is_mark && !is_submit;
            let is_state = STATES.contains(&name) || name == "aria-current";
            let is_focus = matches!(name, "tabindex" | "inert" | "title");
            is_handler || is_state || is_focus || self.is_searched(name)
        })
    }

    /// Whether a script of the page finds the element by this attribute.
    fn is_searched(&self, name: &str) -> bool {
        if let Some(mark) = name.strip_prefix("data-") {
            let by_value = format!("{mark}=*");
            let searched = self.rules.searched;
            return searched.contains(mark) || searched.contains(&by_value);
        }
        if name != "id" {
            return false;
        }
        let start = format!("{}::", self.module);
        self.rules
            .scripts
            .iter()
            .any(|(id, script)| id.starts_with(&start) && script.contains("getElementById("))
    }

    pub(super) fn attribute(
        &mut self,
        chain: &mut Chain,
        target: Target,
        tag: &str,
        attribute: &Attribute,
    ) {
        let name = attribute.name.as_str();
        let value = &attribute.value;
        if self.tie(chain, target, name, value) {
            return;
        }
        if name == "attributes" && self.only_mounted(value) {
            return;
        }
        match name {
            "key" => self.key(chain, target, value),
            "class" => {
                let look = self.look_of_value(value, CLASS);
                chain.looks.push(look);
            }
            "style" => {
                let look = self.look_of_value(value, STYLE);
                chain.looks.push(look);
            }
            "onsubmit" if tag == "form" => self.submit(chain, value),
            "role" => self.role(chain, value),
            "id" => {
                let is_shaken = self.has_script(&["getElementById(__ID__)?.animate("])
                    || self.has_script(&["hint.animate(keyframes"]);
                let lone = value.as_lone_value().filter(|_| is_shaken).cloned();
                if let Some(id) = lone {
                    let id = self.expr(&id);
                    chain.carried.push(quote!(.carried(page::shaken(&#id))));
                    return;
                }
                if target != Target::Plain {
                    self.text_step(chain, "id", value);
                    return;
                }
                let is_scrolled_to = ["offsetTop", "scrollIntoView"]
                    .iter()
                    .any(|asked| self.has_script(&[asked, "document."]));
                if is_scrolled_to {
                    let id = self.text_value(value);
                    chain.steps.push(quote!(.child(page::name_place(#id))));
                }
            }
            "for" => self.text_step(chain, "for", value),
            "hidden" => {
                if let Some(is_hidden) = self.flag(value) {
                    let hidden = self.class_look("hidden");
                    let look = syn::parse_quote!(if #is_hidden { #hidden } else { Look::new() });
                    chain.looks.push(look);
                }
            }
            "download" if target == Target::Made => self.text_step(chain, "download", value),
            "transform" | "z-index" | "z_index" => {
                let look = self.declared_look(name, value);
                chain.looks.push(look);
            }
            "tabindex" => {
                let is_text = matches!(value, Value::Expr(expr) if self
                    .type_of(expr)
                    .is_some_and(|kind| self.types.leaf_of(kind).is_some()));
                let index = match is_text {
                    true => {
                        let index = self.wide_number(value);
                        syn::parse_quote!((#index) as i32)
                    }
                    false => self.number_value(value),
                };
                chain.steps.push(quote!(.tabindex(#index)));
            }
            "aria-current" => self.current(chain, value),
            "aria-haspopup" => self.text_step(chain, "aria_haspopup", value),
            "disabled" if tag == "fieldset" => {
                if let Some(is_off) = self.flag(value) {
                    chain.steps.push(quote!(.inert(#is_off)));
                }
            }
            "aria-orientation" => self.orientation(chain, value),
            // A field is as wide as its box.
            "size" if tag == "input" => {}
            "muted" | "preload" | "playsinline" | "loop" | "form" | "action" | "method" => {}
            _ if name.starts_with("on") => self.event(chain, name, value),
            _ if WEB_ONLY.contains(&name) || UNSPOKEN.contains(&name) => {
                self.keep_state(chain, target, name, value);
            }
            _ if STATES.contains(&name) => {
                let builder = format_ident!("{}", name.replace('-', "_"));
                if let Some(state) = self.flag(value) {
                    chain.steps.push(quote!(.#builder(#state)));
                }
            }
            _ if name.starts_with("data-") => self.data(chain, name, value),
            _ if target == Target::Plain && !name.starts_with("aria-") && name != "alt" => {
                self.stop(format!("attribute: {name} on {tag}"));
            }
            _ => self.known(chain, tag, name, value),
        }
    }

    fn known(&mut self, chain: &mut Chain, tag: &str, name: &str, value: &Value) {
        if let Some(builder) = builder_in(TEXTS, name) {
            self.text_step(chain, builder, value);
            return;
        }
        if let Some(builder) = builder_in(NUMBERS, name) {
            let number = self.wide_number(value);
            let builder = format_ident!("{}", builder);
            chain.steps.push(quote!(.#builder(#number)));
            return;
        }
        if let Some(builder) = builder_in(COUNTS, name) {
            let number = self.number_value(value);
            let builder = format_ident!("{}", builder);
            chain.steps.push(quote!(.#builder(#number)));
            return;
        }
        if TAG_TEXTS.contains(&name) {
            let is_default_type = name == "type" && is_text(value, "button");
            if !is_default_type {
                self.text_step(chain, name, value);
            }
            return;
        }
        if TAG_FLAGS.contains(&name) {
            if let Some(flag) = self.flag(value) {
                let builder = format_ident!("{}", name);
                chain.steps.push(quote!(.#builder(#flag)));
            }
            return;
        }
        if TAG_NUMBERS.contains(&name) {
            let number = self.number_value(value);
            let builder = format_ident!("{}", name);
            chain.steps.push(quote!(.#builder(#number)));
            return;
        }
        self.stop(format!("attribute: {name} on {tag}"));
    }

    /// A text builder, called only when an optional text is there.
    fn text_step(&mut self, chain: &mut Chain, builder: &str, value: &Value) {
        let builder = match builder {
            "type" => format_ident!("r#type"),
            "for" => format_ident!("r#for"),
            other => format_ident!("{}", other),
        };
        if let Value::Expr(expr) = value {
            let kind = self.type_of(expr);
            let option = kind.and_then(|kind| self.types.argument(kind, "Option"));
            if option.is_some() {
                let given = self.expr(expr);
                chain
                    .steps
                    .push(quote!(.when_some(#given, |parent, text| parent.#builder(text))));
                return;
            }
        }
        if let Value::Choice {
            condition,
            then,
            otherwise: None,
        } = value
        {
            let condition = self.expr(condition);
            let text = self.text_value(then);
            chain
                .steps
                .push(quote!(.when(#condition, |parent| parent.#builder(#text))));
            return;
        }
        let text = self.text_value(value);
        chain.steps.push(quote!(.#builder(#text)));
    }

    /// `transform: value` as an attribute is a style.
    fn declared_look(&mut self, name: &str, value: &Value) -> Expr {
        let property = name.replace('_', "-");
        let Some(text) = value_text(value) else {
            return self.stopped(format!("{property}: only under a condition"));
        };
        let mut parts = vec![Part::Raw(format!("{property}:"))];
        parts.extend(text.parts);
        self.text_look(&Text { parts }, STYLE)
    }

    fn look_of_value(&mut self, value: &Value, role: Role) -> Expr {
        match value {
            Value::Text(text) => self.text_look(text, role),
            Value::Expr(expr) => self.look_value(expr),
            Value::Choice {
                condition,
                then,
                otherwise,
            } => {
                let condition = self.expr(condition);
                let then = self.look_of_value(then, role);
                let otherwise = match otherwise {
                    Some(otherwise) => self.look_of_value(otherwise, role),
                    None => syn::parse_quote!(Look::new()),
                };
                syn::parse_quote!(if #condition { #then } else { #otherwise })
            }
        }
    }

    fn key(&mut self, chain: &mut Chain, target: Target, value: &Value) {
        let lone = value.as_lone_value().cloned();
        let is_look = lone.as_ref().is_some_and(|expr| self.is_look(expr));
        if is_look {
            // A plain element keeps nothing from one draw to the next: it needs no name.
            let is_plain = target == Target::Plain;
            if !is_plain {
                self.stop("a key that is a class");
            }
            return;
        }
        let number = lone.as_ref().map(|expr| self.type_name(expr));
        let is_index = matches!(number.as_deref(), Some("usize" | "u64" | "i32" | "int"));
        let key = match (is_index, lone) {
            (true, Some(expr)) => self.expr(&expr),
            _ => self.text_value(value),
        };
        chain.key = Some(match target {
            Target::Plain => quote!(.id(#key)),
            _ => quote!(.key(#key)),
        });
    }

    /// What is tied to the element by a mark on the web: it carries, measures or watches it.
    fn tie(&mut self, chain: &mut Chain, target: Target, name: &str, value: &Value) -> bool {
        let is_mark = name.starts_with("data-ndekoui-");
        let is_place = is_mark || matches!(name, "onmounted" | "onresize");
        if !is_place {
            return false;
        }
        let given = self.mark_local(value);
        let value = given.as_ref().unwrap_or(value);
        let own = self.without_handed(value);
        let value = own.as_ref().unwrap_or(value);
        if self.carries_handed(chain, name, value) {
            return true;
        }
        let ties = self.ties_of(value);
        for tie in &ties.found {
            self.tie_one(chain, target, name, tie);
        }
        if is_mark {
            let is_silent = self.is_own_mark(value);
            if ties.found.is_empty() && !is_silent {
                self.name_for_scripts(chain, target, name, value);
            }
            return true;
        }
        let Some(rest) = ties.rest else {
            return true;
        };
        if ties.found.is_empty() {
            return false;
        }
        self.event(chain, name, &Value::Expr(rest));
        true
    }

    /// `"data-ndekoui-card": mark` is the name a script looks the element up with.
    fn name_for_scripts(
        &mut self,
        chain: &mut Chain,
        target: Target,
        attribute: &str,
        value: &Value,
    ) {
        let name = attribute.trim_start_matches("data-");
        let lone = value.as_lone_value().cloned();
        let Some(expr) = lone else {
            self.stop(format!("mark: {attribute}"));
            return;
        };
        let is_optional = self.named(&expr, "Option");
        let mark = self.expr(&expr);
        let literal = format!("{name}={{}}");
        let is_plain = target == Target::Plain;
        let is_shaken = name.ends_with("-nudge") || name.ends_with("-shake");
        let step = |mark: TokenStream| match is_plain {
            _ if is_shaken => quote!(.carried(page::shaken(format!(#literal, #mark)))),
            true => quote!(.child(page::name_place(format!(#literal, #mark)))),
            false => quote!(.data(format!(#literal, #mark), true)),
        };
        chain.steps.push(match is_optional {
            true => {
                let named = step(quote!(mark));
                quote!(.when_some(#mark, |parent, mark| parent #named))
            }
            false => step(quote!(#mark)),
        });
    }

    /// The mark behind `let mark = session.mark();`.
    fn mark_local(&self, value: &Value) -> Option<Value> {
        let name = value.as_lone_value().and_then(given_name);
        let call = self.mark_locals.get(&name?)?;
        Some(Value::Expr(call.clone()))
    }

    /// `move |event| { on_mounted.call(event.clone()); travel.on_mounted(event); }` without what
    /// it does for the caller.
    fn without_handed(&self, value: &Value) -> Option<Value> {
        let Value::Expr(Expr::Closure(closure)) = value else {
            return None;
        };
        let calls_caller = |expr: &Expr| {
            let Expr::MethodCall(call) = expr else {
                return false;
            };
            let name = given_name(&call.receiver);
            call.method == "call" && name.is_some_and(|name| self.handed_mark.contains(&name))
        };
        let mut closure = closure.clone();
        if calls_caller(&closure.body) {
            closure.body = syn::parse_quote!({});
            return Some(Value::Expr(Expr::Closure(closure)));
        }
        let Expr::Block(block) = &mut *closure.body else {
            return None;
        };
        let count = block.block.stmts.len();
        block.block.stmts.retain(|statement| {
            let is_call = matches!(statement, syn::Stmt::Expr(expr, _) if calls_caller(expr));
            !is_call
        });
        let has_changed = block.block.stmts.len() != count;
        has_changed.then(|| Value::Expr(Expr::Closure(closure)))
    }

    /// The element carries what the caller of the component ties to it.
    fn carries_handed(&mut self, chain: &mut Chain, name: &str, value: &Value) -> bool {
        if self.handed_mark.is_empty() {
            return false;
        }
        let Value::Expr(expr) = value else {
            return false;
        };
        let is_mounting = name == "onmounted";
        if is_mounting {
            // A closure that calls the one of the caller, or what is left of it.
            let is_local = matches!(expr, Expr::Path(_));
            let is_empty = matches!(expr, Expr::Closure(closure) if is_empty_block(&closure.body));
            return is_local || is_empty;
        }
        let is_handed = given_name(expr).is_some_and(|name| self.handed_mark.contains(&name));
        if is_handed {
            chain.carried.push(quote!(.children(probes)));
        }
        is_handed
    }

    /// `attributes: vec![mounted]`
    fn only_mounted(&self, value: &Value) -> bool {
        let Value::Expr(Expr::Macro(list)) = value else {
            return false;
        };
        let name = list.mac.tokens.to_string();
        list.mac.path.is_ident("vec") && self.mounted_locals.contains(&name)
    }

    /// The mark of a type of the item, which only its scripts look for.
    fn is_own_mark(&self, value: &Value) -> bool {
        let Value::Expr(Expr::MethodCall(call)) = value else {
            return false;
        };
        let Some(kind) = self.type_of(&call.receiver) else {
            return false;
        };
        let Node::Data(id, _) = self.types.bare_node(kind) else {
            return false;
        };
        let definition = self.index.types.get(id);
        definition.is_some_and(|definition| self.rules.written.contains(&definition.module))
    }

    fn tie_one(&mut self, chain: &mut Chain, target: Target, name: &str, tie: &super::events::Tie) {
        let owner = match self.types.bare_node(tie.kind) {
            Node::Data(name, _) => name.rsplit("::").next().unwrap_or(name).to_string(),
            _ => String::new(),
        };
        let is_row = tie.method == "item_mark";
        if is_row {
            self.stop(format!("mark: {owner}.item_mark"));
            return;
        }
        let what = self.tied(tie);
        let is_handle = tie.method == "handle_mark";
        if is_handle {
            // What starts the drag comes before what moves.
            chain.carried.insert(0, quote!(.carried(#what.handle())));
            return;
        }
        let tied = text_of(&what);
        if chain.ties.contains(&tied) {
            return;
        }
        chain.ties.push(tied);
        match owner.as_str() {
            "LayoutSlide" => {}
            "FollowBottom" => {
                let step = match target {
                    Target::Tag => quote!(.scroller(#what.container())),
                    _ => quote!(.track_scroll(&#what.handle())),
                };
                chain.steps.push(step);
                chain.carried.push(quote!(.child(#what.probe())));
            }
            "KeptBox" => {
                chain
                    .looks
                    .push(syn::parse_quote!(Look::new().min_h(#what.min_height())));
                chain.carried.push(quote!(.child(#what.probe())));
            }
            "" => self.stop(format!("mark: {name} of something unknown")),
            owner if CARRIED.contains(&owner) => {
                let mover = match tie.fields.is_empty() {
                    true => self.expr(&tie.receiver),
                    false => syn::parse_quote!(#what.clone()),
                };
                chain.carried.push(quote!(.carried(#mover)));
            }
            _ if self.offers(tie.kind, "focus_scope") => {
                chain.steps.push(quote!(.track_focus(&#what.focus_scope())));
            }
            _ if self.offers(tie.kind, "mover") => {
                chain.carried.push(quote!(.carried(#what.mover())));
            }
            _ if self.offers(tie.kind, "data_name") => {
                chain.steps.push(quote!(.data(#what.data_name(), true)));
                if self.offers(tie.kind, "grows_to") {
                    chain.steps.push(quote!(.grows_to(#what.grows_to())));
                }
            }
            owner => {
                let is_known = PROBED.contains(&owner) || self.has_probe(tie.kind);
                if !is_known {
                    self.misses.push(format!("{owner}::probe"));
                    self.stop(format!("mark: {owner} has no probe"));
                }
                chain.carried.push(quote!(.child(#what.probe())));
            }
        }
    }

    /// Whether a type written in `pieces/` has this method.
    fn offers(&self, kind: super::super::types::Type, method: &str) -> bool {
        let Node::Data(id, _) = self.types.bare_node(kind) else {
            return false;
        };
        let id = format!("{id}::{method}");
        self.rules.by_hand.needs.contains_key(&id)
    }

    fn has_probe(&self, kind: super::super::types::Type) -> bool {
        let Node::Data(id, _) = self.types.bare_node(kind) else {
            return false;
        };
        let probe = format!("{id}::probe");
        self.offers(kind, "probe") || self.rules.twins.needs_of(&probe).is_some()
    }

    fn submit(&mut self, chain: &mut Chain, value: &Value) {
        let Value::Expr(expr) = value else {
            self.stop("onsubmit under a condition");
            return;
        };
        match self.handler_value(expr) {
            super::events::Handler::Ready(handler) => chain.on_submit = Some(handler),
            super::events::Handler::Optional(_) => self.stop("an optional onsubmit"),
        }
    }

    fn event(&mut self, chain: &mut Chain, name: &str, value: &Value) {
        let Some(builder) = event_builder(name) else {
            self.stop(format!("event: {name}"));
            return;
        };
        let step = self.handler(builder, value);
        chain.steps.push(step);
    }

    pub(super) fn role_step(&mut self, name: &str) -> TokenStream {
        let Some(role) = super::names::role(name) else {
            self.stop(format!("role: {name}"));
            return TokenStream::new();
        };
        let role = format_ident!("{}", role);
        quote!(.role(Role::#role))
    }

    fn role(&mut self, chain: &mut Chain, value: &Value) {
        match value {
            Value::Text(text) => {
                let Some(name) = text.as_static() else {
                    match text.as_lone_value().cloned() {
                        Some(expr) => self.worked_out_role(chain, &expr),
                        None => self.stop("a role made of several texts"),
                    }
                    return;
                };
                let is_silent = matches!(name.as_str(), "presentation" | "none" | "application");
                if !is_silent {
                    let step = self.role_step(&name);
                    chain.steps.push(step);
                }
            }
            Value::Choice {
                condition,
                then,
                otherwise: None,
            } => {
                let Value::Text(text) = &**then else {
                    self.stop("a role worked out");
                    return;
                };
                let name = text.as_static().unwrap_or_default();
                let condition = self.expr(condition);
                let step = self.role_step(&name);
                chain
                    .steps
                    .push(quote!(.when(#condition, |parent| parent #step)));
            }
            Value::Expr(expr) => self.worked_out_role(chain, expr),
            Value::Choice { .. } => self.stop("a role with an alternative"),
        }
    }

    fn worked_out_role(&mut self, chain: &mut Chain, expr: &Expr) {
        let is_optional = self.named(expr, "Option");
        let name = self.expr(expr);
        let role = match is_optional {
            true => quote!(#name.and_then(html::role_named)),
            false => quote!(html::role_named(#name)),
        };
        chain
            .steps
            .push(quote!(.when_some(#role, |parent, role| parent.role(role))));
    }

    fn orientation(&mut self, chain: &mut Chain, value: &Value) {
        if is_text(value, "vertical") {
            chain
                .steps
                .push(quote!(.aria_orientation(gpui::Orientation::Vertical)));
        }
    }

    /// `aria-current: "page"`, or only when a condition holds.
    fn current(&mut self, chain: &mut Chain, value: &Value) {
        if let Value::Expr(expr) = value {
            if let Expr::MethodCall(call) = expr
                && call.method == "then_some"
            {
                let condition = self.expr(&call.receiver);
                let current = self.expr(&call.args[0]);
                chain
                    .steps
                    .push(quote!(.when(#condition, |parent| parent.aria_current(#current))));
                return;
            }
            if self.named(expr, "bool") {
                let condition = self.expr(expr);
                chain
                    .steps
                    .push(quote!(.when(#condition, |parent| parent.aria_current(true))));
                return;
            }
        }
        if let Value::Text(text) = value
            && let Some(flag) = text.as_lone_value()
            && self.named(flag, "bool")
        {
            let flag = flag.clone();
            let condition = self.expr(&flag);
            chain
                .steps
                .push(quote!(.when(#condition, |parent| parent.aria_current(true))));
            return;
        }
        self.text_step(chain, "aria_current", value);
    }

    /// A state no screen reader is told here, that a class may still read.
    fn keep_state(&mut self, chain: &mut Chain, target: Target, name: &str, value: &Value) {
        let is_read = self.rules.read_data.contains(name);
        let takes_data = target != Target::Plain || name.starts_with("aria-");
        if !(is_read && takes_data) {
            return;
        }
        if let Some(flag) = self.flag(value) {
            chain.steps.push(quote!(.data(#name, #flag)));
        }
    }

    /// `data-*`: kept when some class reads it.
    fn data(&mut self, chain: &mut Chain, name: &str, value: &Value) {
        let name = name.trim_start_matches("data-");
        let start = format!("{name}=");
        let mut valued: Vec<String> = Vec::new();
        for known in self.rules.read_data {
            if known.starts_with(&start) {
                valued.push(known.clone());
            }
        }
        valued.sort();
        let is_read = self.rules.read_data.contains(name);
        if !is_read && valued.is_empty() {
            return;
        }
        let is_flag = self.is_flag(value);
        if is_flag {
            let Some(flag) = self.flag(value) else {
                return;
            };
            if is_read {
                chain.steps.push(quote!(.data(#name, #flag)));
            }
            for known in valued {
                match known.rsplit('=').next() {
                    Some("true") => chain.steps.push(quote!(.data(#known, #flag))),
                    Some("false") => chain.steps.push(quote!(.data(#known, !#flag))),
                    _ => {}
                }
            }
            return;
        }
        if is_read {
            chain.steps.push(quote!(.data(#name, true)));
        }
        if valued.is_empty() {
            return;
        }
        let Some(text) = value_text(value) else {
            self.stop(format!("data worked out: {name}"));
            return;
        };
        if let Some(text) = text.as_static() {
            let whole = format!("{name}={text}");
            chain.steps.push(quote!(.data(#whole, true)));
            return;
        }
        let mut whole = text;
        let first = super::super::markup::Part::Raw(format!("{name}="));
        whole.parts.insert(0, first);
        let whole = self.format_text(&whole);
        chain.steps.push(quote!(.data(#whole, true)));
    }

    fn is_flag(&self, value: &Value) -> bool {
        match value {
            Value::Text(text) => match (text.as_static(), text.as_lone_value()) {
                (Some(text), _) => matches!(text.as_str(), "true" | "false" | ""),
                (None, Some(expr)) => self.named(expr, "bool"),
                (None, None) => false,
            },
            Value::Expr(expr) => {
                let is_option = self.named(expr, "Option");
                let is_flag = self.named(expr, "bool");
                let says_flag = match expr {
                    Expr::MethodCall(call) => {
                        call.method == "to_string" && self.named(&call.receiver, "bool")
                    }
                    _ => false,
                };
                is_option || is_flag || says_flag
            }
            Value::Choice { otherwise, .. } => otherwise.is_none(),
        }
    }

    /// `"true"`, `"{is_open}"`, `is_open`, `is_open.then_some("")`: a boolean.
    fn flag(&mut self, value: &Value) -> Option<Expr> {
        match value {
            Value::Text(text) => {
                if let Some(text) = text.as_static() {
                    let is_on = text != "false";
                    return Some(syn::parse_quote!(#is_on));
                }
                let lone = text.as_lone_value()?.clone();
                self.flag_of(&lone)
            }
            Value::Expr(expr) => self.flag_of(expr),
            Value::Choice {
                condition,
                otherwise: None,
                ..
            } => Some(self.expr(condition)),
            Value::Choice { .. } => {
                self.stop("a state worked out");
                None
            }
        }
    }

    fn flag_of(&mut self, expr: &Expr) -> Option<Expr> {
        if self.named(expr, "bool") {
            return Some(self.expr(expr));
        }
        if let Expr::MethodCall(call) = expr {
            let name = call.method.to_string();
            let is_wrapped = matches!(name.as_str(), "then_some" | "then" | "to_string");
            if is_wrapped && self.named(&call.receiver, "bool") {
                return Some(self.expr(&call.receiver));
            }
        }
        if self.named(expr, "Option") {
            let value = self.receiver(expr);
            return Some(syn::parse_quote!(#value.is_some()));
        }
        let is_text = self
            .type_of(expr)
            .is_some_and(|kind| self.types.leaf_of(kind).is_some());
        if is_text {
            let value = self.receiver(expr);
            return Some(syn::parse_quote!(#value == "true"));
        }
        if self.named(expr, "Signal") {
            let signal = self.receiver(expr);
            return Some(syn::parse_quote!(#signal()));
        }
        let kind = self.describe(expr);
        self.stop(format!("a state of type {kind}"));
        None
    }

    fn number_value(&mut self, value: &Value) -> Expr {
        match value {
            Value::Expr(expr) => self.expr(expr),
            Value::Text(text) => {
                if let Some(text) = text.as_static() {
                    return match syn::parse_str(&text) {
                        Ok(number) => number,
                        Err(_) => self.stopped(format!("not a number: {text}")),
                    };
                }
                match text.as_lone_value() {
                    Some(expr) => {
                        let expr = expr.clone();
                        self.expr(&expr)
                    }
                    None => self.stopped("a number made as a text"),
                }
            }
            Value::Choice {
                condition,
                then,
                otherwise: Some(otherwise),
            } => {
                let condition = self.expr(condition);
                let then = self.number_value(then);
                let otherwise = self.number_value(otherwise);
                syn::parse_quote!(if #condition { #then } else { #otherwise })
            }
            Value::Choice { .. } => self.stopped("a number without its other case"),
        }
    }

    /// GPUI takes the values of a slider or of a meter as `f64`.
    fn wide_number(&mut self, value: &Value) -> Expr {
        let shown = match value {
            Value::Text(text) => match text.parts.as_slice() {
                [super::super::markup::Part::Value { expr, .. }] => Some(expr.clone()),
                _ => None,
            },
            Value::Expr(expr) => Some(expr.clone()),
            Value::Choice { .. } => None,
        };
        let Some(expr) = shown else {
            if let Value::Text(text) = value
                && let Some(text) = text.as_static()
                && let Ok(number) = text.parse::<f64>()
            {
                return syn::parse_quote!(#number);
            }
            return self.stopped("a value made as a text");
        };
        let name = self.type_name(&expr);
        let is_text = self
            .type_of(&expr)
            .is_some_and(|kind| self.types.leaf_of(kind).is_some());
        if is_text {
            let text = self.lent_value(&expr);
            return self.parsed(quote!(html::number(#text)));
        }
        let written = self.expr(&expr);
        if name == "f64" {
            return written;
        }
        syn::parse_quote!((#written) as f64)
    }

    pub(super) fn made_component(&mut self, component: &Component, function: &Function) -> Expr {
        let is_own = !self.rules.twins.is_by_hand(&function.module);
        let mut path = component.path.clone();
        for segment in &mut path.segments {
            if let syn::PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                arguments.colon2_token = Some(Default::default());
            }
        }
        let mut required = Vec::new();
        let mut chain = Chain::new(TokenStream::new());
        if is_own {
            for parameter in &function.parameters {
                let prop = Prop::of(parameter, self.types);
                if !prop.is_required(parameter, self.types) {
                    continue;
                }
                let given = component
                    .attributes
                    .iter()
                    .find(|attribute| attribute.name == parameter.name);
                let Some(given) = given else {
                    self.stop(format!("{}: no {}", function.name, parameter.name));
                    continue;
                };
                let value = self.prop_value(&prop, &given.value);
                required.push(value);
            }
        }
        chain.base = quote!(#path::new(#(#required),*));
        for attribute in &component.attributes {
            self.component_attribute(&mut chain, function, is_own, attribute);
        }
        let is_given = component
            .attributes
            .iter()
            .any(|attribute| attribute.name == "children");
        let keeps_children = function
            .parameters
            .iter()
            .any(|given| given.name == "children" && given.is_kept.get());
        let has_content = !is_given && !component.children.is_empty();
        if keeps_children && has_content {
            let gives_list = self.rules.twins.draws_many_again(&function.id);
            let content = self.content(&component.children, gives_list);
            chain.steps.push(quote!(.content(#content)));
        } else if !is_given {
            chain.children = self.children(&component.children);
        }
        self.keep_for_later(&mut chain, component, &path, &mut required);
        self.finished(chain, Target::Made)
    }

    /// `Row::new(row.clone()).key(row.id)`: what `new` takes is still named after it.
    fn keep_for_later(
        &self,
        chain: &mut Chain,
        component: &Component,
        path: &syn::Path,
        required: &mut [Expr],
    ) {
        let mut later = TokenStream::new();
        later.extend(chain.key.clone());
        later.extend(chain.looks.iter().map(quote::ToTokens::to_token_stream));
        later.extend(chain.steps.iter().cloned());
        later.extend(chain.children.iter().cloned());
        let mut has_changed = false;
        for value in required.iter_mut() {
            let Expr::Path(given) = &*value else {
                continue;
            };
            let Some(name) = given.path.get_ident().map(ToString::to_string) else {
                continue;
            };
            let source = component.attributes.iter().find_map(|attribute| {
                let Value::Expr(expr) = &attribute.value else {
                    return None;
                };
                (text_of(expr) == name).then_some(expr)
            });
            let kind = source.and_then(|source| self.type_of(source));
            let is_copied = kind.is_some_and(|kind| self.is_copied(kind));
            if is_copied || !names(later.clone(), &name) {
                continue;
            }
            *value = syn::parse_quote!(#given.clone());
            has_changed = true;
        }
        if has_changed {
            chain.base = quote!(#path::new(#(#required),*));
        }
    }

    /// `mark: session.mark()` and `on_mounted: move |event| session.on_mounted(event)` are one
    /// `.probe(session.probe())`.
    fn hand_marks(&mut self, chain: &mut Chain, value: &Value) {
        let given = self.mark_local(value);
        let value = given.as_ref().unwrap_or(value);
        if let Value::Expr(expr) = value
            && let Some(name) = given_name(expr)
            && self.handed_mark.contains(&name)
        {
            let is_first = !chain.ties.contains(&name);
            if is_first {
                chain.steps.push(quote!(.probe(Roots::from(probes))));
                chain.ties.push(name);
            }
            return;
        }
        let ties = self.ties_of(value);
        let is_whole = !ties.found.is_empty() && ties.rest.is_none();
        if !is_whole {
            self.stop("a mark handed on with more");
            return;
        }
        for tie in &ties.found {
            let what = self.tied(tie);
            let name = text_of(&what);
            if !chain.ties.contains(&name) {
                chain.ties.push(name);
                chain.steps.push(quote!(.probe(#what.probe())));
            }
        }
    }

    fn tied(&mut self, tie: &super::events::Tie) -> Expr {
        let mut what = self.receiver(&tie.receiver);
        for field in &tie.fields {
            let field = raw_ident(field);
            what = syn::parse_quote!(#what.#field);
        }
        what
    }

    fn component_attribute(
        &mut self,
        chain: &mut Chain,
        function: &Function,
        is_own: bool,
        attribute: &Attribute,
    ) {
        let name = attribute.name.as_str();
        if name == "key" {
            self.key(chain, Target::Made, &attribute.value);
            return;
        }
        if name == "attributes" && self.only_mounted(&attribute.value) {
            return;
        }
        let property = function
            .parameters
            .iter()
            .find(|parameter| parameter.name == name.replace('-', "_"));
        let Some(property) = property else {
            if is_own {
                self.stop(format!("{} spreads {name}", function.name));
                return;
            }
            self.attribute(chain, Target::Made, &function.name, attribute);
            return;
        };
        let ties_to_caller = property.is_mark.get() || self.is_mounted_handler(property);
        if is_own && super::items::carries_mark(function) && ties_to_caller {
            self.hand_marks(chain, &attribute.value);
            return;
        }
        let prop = Prop::of(property, self.types);
        if is_own && prop.is_required(property, self.types) {
            return;
        }
        if prop.is_children() {
            let value = self.prop_value(&prop, &attribute.value);
            chain.children.push(quote!(.child(#value)));
            return;
        }
        if matches!(prop.shape, Shape::Look) {
            let role = match property.name.contains("style") {
                true => STYLE,
                false => CLASS,
            };
            let look = self.look_of_value(&attribute.value, role);
            let is_main = matches!(property.name.as_str(), "class" | "style");
            if is_main {
                chain.looks.push(look);
                return;
            }
            let builder = format_ident!("{}", self.builder_name(function, &prop.name));
            chain.steps.push(quote!(.#builder(#look)));
            return;
        }
        self.prop_step(chain, function, &prop, &attribute.value);
    }

    /// The builder of a component written by hand, with the name its author gave it.
    fn builder_name(&mut self, function: &Function, name: &str) -> String {
        let is_by_hand = self.rules.twins.is_by_hand(&function.module);
        let made = match event_builder(name) {
            Some(builder) => builder.to_string(),
            None if is_by_hand => look_name(name),
            None => name.to_string(),
        };
        let builders = self.rules.twins.builders_of(&function.id);
        let is_missing = builders.is_some_and(|builders| !builders.contains_key(&made));
        if is_missing {
            self.misses.push(format!("{}::{made}", function.name));
        }
        made
    }

    fn prop_step(&mut self, chain: &mut Chain, function: &Function, prop: &Prop, value: &Value) {
        let name = self.builder_name(function, &prop.name);
        let builder = raw_ident(&name);
        let slot = self
            .rules
            .twins
            .builders_of(&function.id)
            .and_then(|builders| builders.get(&name))
            .cloned();
        if matches!(prop.shape, Shape::Handler { .. }) {
            let keeps_callback = matches!(&slot, Some(Slot::Plain(kind))
                if self.rules.twins.is_callback(kind));
            if let (true, Value::Expr(expr)) = (keeps_callback, value)
                && let super::events::Handler::Ready(handler) = self.handler_value(expr)
            {
                chain.steps.push(quote!(.#builder(Callback::new(#handler))));
                return;
            }
            let step = self.handler(&name, value);
            chain.steps.push(step);
            return;
        }
        let takes_option = matches!(slot, Some(Slot::IntoOption(_)))
            || matches!(&slot, Some(Slot::Plain(written)) if written.starts_with("Option <"));
        if let (
            true,
            Value::Choice {
                condition,
                then,
                otherwise: None,
            },
        ) = (prop.is_optional, value)
        {
            let condition = self.expr(condition);
            let value = self.prop_value(prop, then);
            chain
                .steps
                .push(quote!(.when(#condition, |parent| parent.#builder(#value))));
            return;
        }
        let is_bare = prop.is_optional && !takes_option;
        if let (true, Some(inner)) = (is_bare, inside_some(value)) {
            let given = self.prop_value(prop, &inner);
            chain.steps.push(quote!(.#builder(#given)));
            return;
        }
        let gives_option = match value {
            Value::Expr(expr) => self.named(expr, "Option"),
            _ => false,
        };
        if gives_option && prop.is_optional && !takes_option {
            let given = self.prop_value(prop, value);
            let inner = raw_ident(&name);
            chain
                .steps
                .push(quote!(.when_some(#given, |parent, #inner| parent.#builder(#inner))));
            return;
        }
        let is_color = match &slot {
            Some(Slot::Plain(kind) | Slot::Into(kind) | Slot::IntoOption(kind)) => {
                kind.contains("Hsla")
            }
            _ => false,
        };
        let given = match is_color {
            true => self.color_value(prop, value),
            false => self.prop_value(prop, value),
        };
        chain.steps.push(quote!(.#builder(#given)));
    }

    /// `"var(--success)"` is `theme().success`; a colour known only as a text is read.
    fn color_value(&mut self, prop: &Prop, value: &Value) -> Expr {
        match value {
            Value::Text(text) => {
                let token = text.as_static().and_then(|text| {
                    let name = text.strip_prefix("var(--")?.strip_suffix(')')?;
                    Some(name.replace('-', "_"))
                });
                if let Some(token) = token {
                    let field = raw_ident(&token);
                    return syn::parse_quote!(theme().#field);
                }
                let lone = value.as_lone_value().cloned();
                if let Some(lone) = lone {
                    return self.color_value(prop, &Value::Expr(lone));
                }
                let text = self.text_value(value);
                syn::parse_quote!(css_color(&#text))
            }
            Value::Expr(expr) => {
                let is_text = self
                    .type_of(expr)
                    .is_some_and(|kind| self.types.leaf_of(kind).is_some());
                if !is_text {
                    return self.expr(expr);
                }
                let text = self.lent_value(expr);
                syn::parse_quote!(css_color(#text))
            }
            Value::Choice {
                condition,
                then,
                otherwise: Some(otherwise),
            } => {
                let condition = self.expr(condition);
                let then = self.color_value(prop, then);
                let otherwise = self.color_value(prop, otherwise);
                syn::parse_quote!(if #condition { #then } else { #otherwise })
            }
            Value::Choice { .. } => self.prop_value(prop, value),
        }
    }

    pub(super) fn prop_value(&mut self, prop: &Prop, value: &Value) -> Expr {
        match &prop.shape {
            Shape::Look => self.look_of_value(value, CLASS),
            Shape::Handler { .. } => {
                let Value::Expr(expr) = value else {
                    return self.stopped("a handler under a condition");
                };
                match self.handler_value(expr) {
                    super::events::Handler::Ready(handler) => handler,
                    super::events::Handler::Optional(_) => {
                        self.stopped("an optional handler where one is needed")
                    }
                }
            }
            Shape::Kept => match value {
                Value::Expr(expr) => match expr {
                    Expr::Path(path) if self.is_kept_name(&path.path) => {
                        let name = &path.path;
                        let kept = &self.kept_names[&text_of(name)];
                        let kept = format_ident!("{}", kept);
                        syn::parse_quote!(#kept)
                    }
                    Expr::Path(_) => {
                        self.stopped(format!("drawn once and kept: {}", excerpt(expr)))
                    }
                    _ => self.drawn_later(|writer| writer.expr(expr)),
                },
                _ => self.stopped("something drawn later, under a condition"),
            },
            Shape::Words => match value {
                Value::Expr(expr) if self.named(expr, "Option") => self.expr(expr),
                other => self.text_value(other),
            },
            Shape::Plain | Shape::Into | Shape::Drawn | Shape::Children => {
                self.plain_value(prop, value)
            }
        }
    }

    fn is_kept_name(&self, path: &syn::Path) -> bool {
        self.kept_names.contains_key(&text_of(path))
    }

    /// The children of a component that draws them again.
    fn content(&mut self, nodes: &[super::super::markup::Node], gives_list: bool) -> Expr {
        self.drawn_later(|writer| {
            if gives_list {
                let elements: Vec<Expr> = nodes
                    .iter()
                    .map(|node| {
                        let element = writer.single(node);
                        super::markup::into_any(&element)
                    })
                    .collect();
                return syn::parse_quote!(vec![#(#elements),*]);
            }
            writer.joined(nodes)
        })
    }

    fn plain_value(&mut self, prop: &Prop, value: &Value) -> Expr {
        match value {
            Value::Expr(expr) => {
                let written = self.expr(expr);
                let is_signal_wanted = self.types.is_named(prop.inner, "Signal");
                let is_signal = self.named(expr, "Signal");
                if prop.is_followed {
                    return match is_signal {
                        true => syn::parse_quote!(#written()),
                        false => written,
                    };
                }
                let is_turned = matches!(expr, Expr::MethodCall(call) if call.method == "into");
                if is_signal_wanted && is_turned {
                    return written;
                }
                if is_signal_wanted && !is_signal {
                    return self.stopped(format!("a plain value for a signal: {}", prop.name));
                }
                written
            }
            Value::Text(_) => self.text_value(value),
            Value::Choice {
                condition,
                then,
                otherwise: Some(otherwise),
            } => {
                let condition = self.expr(condition);
                let then = self.plain_value(prop, then);
                let otherwise = self.plain_value(prop, otherwise);
                syn::parse_quote!(if #condition { #then } else { #otherwise })
            }
            Value::Choice { .. } => self.stopped(format!("{}: only under a condition", prop.name)),
        }
    }
}

fn names(tokens: TokenStream, name: &str) -> bool {
    tokens.into_iter().any(|token| match token {
        proc_macro2::TokenTree::Ident(found) => found == name,
        proc_macro2::TokenTree::Group(group) => names(group.stream(), name),
        _ => false,
    })
}

/// `Some(date)` given to a prop that may be left out is `date`.
fn inside_some(value: &Value) -> Option<Value> {
    let Value::Expr(Expr::Call(call)) = value else {
        return None;
    };
    let is_some = text_of(&call.func) == "Some";
    let inner = call.args.first().filter(|_| is_some)?;
    Some(Value::Expr(inner.clone()))
}

fn is_empty_block(body: &Expr) -> bool {
    matches!(body, Expr::Block(block) if block.block.stmts.is_empty())
}

pub(super) fn raw_ident(name: &str) -> syn::Ident {
    let name = name.trim_start_matches("r#");
    match syn::parse_str::<syn::Ident>(name) {
        Ok(ident) => ident,
        Err(_) => format_ident!("r#{}", name),
    }
}

fn is_text(value: &Value, wanted: &str) -> bool {
    match value {
        Value::Text(text) => text.as_static().as_deref() == Some(wanted),
        _ => false,
    }
}

fn value_text(value: &Value) -> Option<Text> {
    match value {
        Value::Text(text) => Some(text.clone()),
        Value::Expr(expr) => Some(Text {
            parts: vec![super::super::markup::Part::Value {
                expr: expr.clone(),
                format: String::new(),
            }],
        }),
        Value::Choice { .. } => None,
    }
}
