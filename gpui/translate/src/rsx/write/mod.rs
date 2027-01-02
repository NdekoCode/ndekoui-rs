//! Writes the GPUI code of one file, item by item.

mod attributes;
mod events;
mod exits;
mod items;
mod looks;
mod markup;
mod methods;
mod names;
mod owned;
mod print;
mod props;
mod rust;
mod scripts;
mod shapes;
mod written_types;

use std::collections::{HashMap, HashSet};

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::Expr;

use super::facts::{Facts, key_of};
use super::index::{Entry, Index};
use super::pieces::ByHand;
use super::twins::{Needs, Twins};
use super::types::{Node, Role, Type, Types};

pub use exits::{are_many, draws_many, draws_shapes};
pub use items::{Piece, id_of, note_panics, pieces_of};
pub use looks::LEFT_OUT_NOTE;
pub use names::{SHOWN_AS, look_name};
pub use print::{File, Import, print, roots_of, words_of};

/// What the translator decided once for all the items.
pub struct Rules<'a> {
    pub index: &'a Index,
    pub twins: &'a Twins,
    /// The `data-*` and `aria-*` names some class reads.
    pub read_data: &'a HashSet<String>,
    /// The marks a script looks for: their element is one of `html`.
    pub searched: &'a HashSet<String>,
    /// What a method of an item hands its mark to: `Demo::on_mounted` to `kept` and `autoplay`.
    pub handed_marks: &'a HashMap<String, Vec<(String, String)>>,
    /// The plain texts held by constants.
    pub texts: &'a HashMap<String, String>,
    /// The scripts of the page, by constant.
    pub scripts: &'a HashMap<String, String>,
    /// The folders written here, by module.
    pub written: &'a HashSet<String>,
    pub by_hand: &'a ByHand,
}

pub struct Writer<'a> {
    pub rules: &'a Rules<'a>,
    pub index: &'a Index,
    pub types: &'a mut Types,
    pub facts: &'a mut Facts,
    pub module: String,
    pub stops: Vec<String>,
    pub misses: Vec<String>,
    /// What the running function received beside its own parameters.
    has: Needs,
    /// Inside a closure that outlives the draw.
    kept_depth: usize,
    /// The locals that were `Copy` and are only `Clone` here.
    tracked: HashSet<String>,
    children_name: Option<String>,
    /// The props drawn again later, by name in the source.
    /// The running component takes a class, which is its `look`.
    has_class: bool,
    /// `let follow = use_reactive(..);`, for the effect that runs it.
    reactive_locals: HashMap<String, Expr>,
    /// The locals something draws again later, which are kept as a way to draw them.
    drawn_locals: HashSet<String>,
    kept_names: HashMap<String, String>,
    /// Inside the way to draw something later, the names it borrows.
    lent: Option<HashMap<String, Type>>,
    /// The type being written is the one of a field.
    is_field: bool,
    /// `let props = IconProps { .. }`, for the icon it is given to.
    icon_props: HashMap<String, syn::ExprStruct>,
    /// `let mark = session.mark();`, for the element that carries it.
    mark_locals: HashMap<String, Expr>,
    /// `let hatch = hatch_of(color, strength);`, for the look that shows it.
    hatch_locals: HashMap<String, syn::ExprCall>,
    /// The props of the running component that carry the mark of its caller.
    handed_mark: Vec<String>,
    /// The running function is given to something that calls it later.
    is_handed_on: bool,
    /// The locals that go in the slots of a script.
    replaced: HashSet<String>,
    /// The `onmounted` attributes kept in a local, which add nothing to the marks.
    mounted_locals: HashSet<String>,
    /// The scripts of the page by local name, and the names put between quotes for them.
    scripts: HashMap<String, scripts::Script>,
    quoted_texts: HashMap<String, Expr>,
}

impl<'a> Writer<'a> {
    pub fn new(
        rules: &'a Rules<'a>,
        types: &'a mut Types,
        facts: &'a mut Facts,
        module: &str,
    ) -> Self {
        Self {
            rules,
            index: rules.index,
            types,
            facts,
            module: module.to_string(),
            stops: Vec::new(),
            misses: Vec::new(),
            has: Needs::default(),
            kept_depth: 0,
            tracked: HashSet::new(),
            children_name: None,
            has_class: false,
            reactive_locals: HashMap::new(),
            drawn_locals: HashSet::new(),
            kept_names: HashMap::new(),
            lent: None,
            is_field: false,
            icon_props: HashMap::new(),
            mark_locals: HashMap::new(),
            hatch_locals: HashMap::new(),
            handed_mark: Vec::new(),
            is_handed_on: false,
            replaced: HashSet::new(),
            mounted_locals: HashSet::new(),
            scripts: HashMap::new(),
            quoted_texts: HashMap::new(),
        }
    }

    fn stop(&mut self, reason: impl Into<String>) {
        let reason = reason.into();
        let is_known = self.stops.contains(&reason);
        if !is_known {
            self.stops.push(reason);
        }
    }

    fn stopped(&mut self, reason: impl Into<String>) -> Expr {
        self.stop(reason);
        syn::parse_quote!(not_translated)
    }

    fn parsed(&mut self, code: TokenStream) -> Expr {
        match syn::parse2(code.clone()) {
            Ok(expr) => expr,
            Err(error) => {
                let code: String = code.to_string().chars().take(120).collect();
                self.stopped(format!("translator: {error} in {code}"))
            }
        }
    }

    fn type_of(&self, expr: &Expr) -> Option<Type> {
        self.facts.type_of(expr)
    }

    fn role_of(&self, expr: &Expr) -> Role {
        match self.type_of(expr) {
            Some(kind) => self.types.role_of(kind),
            None => Role::default(),
        }
    }

    /// A look, or an option or a list of looks.
    fn holds_look(&self, kind: Type) -> bool {
        match self.types.bare_node(kind) {
            Node::Text(_, leaf) => self.types.role(*leaf).is_look(),
            Node::Data(name, items) if matches!(&**name, "Option" | "Vec" | "Signal") => {
                items.first().is_some_and(|inner| self.holds_look(*inner))
            }
            Node::Func(_, output) => {
                let output = *output;
                self.types.role_of(output).is_look()
            }
            _ => false,
        }
    }

    /// The name of a local that holds a look, apart from the look functions of the module.
    fn local_look(&self, name: &str) -> String {
        let made = look_name(name);
        let is_prop_name = name == "look" && self.has_class;
        let is_function = self.index.names_of(&self.module).any(|known| {
            let is_constant = !known.contains(char::is_lowercase);
            is_constant && names::look_function_name(known) == made
        });
        match is_prop_name || is_function {
            true => format!("own_{}", made.trim_start_matches("r#")),
            false => made,
        }
    }

    fn is_look(&self, expr: &Expr) -> bool {
        self.role_of(expr).is_look()
    }

    fn named(&self, expr: &Expr, name: &str) -> bool {
        self.type_of(expr)
            .is_some_and(|kind| self.types.is_named(kind, name))
    }

    fn is_called(&self, expr: &Expr) -> bool {
        self.facts.called.contains(&key_of(expr))
    }

    fn describe(&self, expr: &Expr) -> String {
        match self.type_of(expr) {
            Some(kind) => self.types.describe(kind),
            None => "?".to_string(),
        }
    }

    /// The short name of the type an expression has.
    fn type_name(&self, expr: &Expr) -> String {
        let Some(kind) = self.type_of(expr) else {
            return String::new();
        };
        match self.types.bare_node(kind) {
            Node::Data(name, _) => name.rsplit("::").next().unwrap_or(name).to_string(),
            _ => String::new(),
        }
    }

    /// `Copy` in Dioxus, only `Clone` here: a look, a callback, and what holds one.
    fn became_owned(&self, kind: Type) -> bool {
        self.became_owned_within(kind, 0)
    }

    fn became_owned_within(&self, kind: Type, depth: usize) -> bool {
        if depth > 6 {
            return false;
        }
        let next = depth + 1;
        match self.types.node(kind) {
            Node::Text(super::types::TextKind::Given, _) => false,
            Node::Text(_, leaf) => self.types.role(*leaf).is_look(),
            Node::Ref(_) | Node::Func(..) | Node::Open | Node::Link(_) | Node::Generic(_) => false,
            Node::Tuple(items) => items
                .iter()
                .any(|item| self.became_owned_within(*item, next)),
            Node::Data(name, items) => match &**name {
                "Callback" => true,
                "Option" => items
                    .iter()
                    .any(|item| self.became_owned_within(*item, next)),
                name => {
                    let known = self.index.types.get(name);
                    known.is_some_and(|definition| definition.is_owned_here.get())
                }
            },
        }
    }

    fn resolved(&self, path: &syn::Path) -> Option<Entry> {
        let steps = super::index::steps_of(path);
        self.index.resolve(&self.module, &steps)
    }

    pub fn name_here(&self, function: &super::index::Function) -> String {
        self.function_name(function)
    }

    pub fn constant_name(&mut self, kind: Type, id: &str, name: &str) -> String {
        let is_alone = matches!(self.types.node(kind), Node::Text(..));
        let is_look = self.types.role_of(kind).is_look();
        if is_alone && is_look {
            return self.constant_look_name(id);
        }
        match self.holds_look(kind) {
            true => look_name(name),
            false => name.to_string(),
        }
    }

    fn needs_of(&self, function: &super::index::Function) -> Needs {
        Needs {
            window: function.needs_window.get(),
            app: function.needs_app.get(),
        }
    }

    /// `window, cx` as the function wants them, or a stop where they are out of reach.
    fn handed(&mut self, needs: Needs, name: &str) -> Vec<Expr> {
        let mut given: Vec<Expr> = Vec::new();
        let asks = needs.window || needs.app;
        if asks && self.kept_depth > 0 {
            self.stop(format!("{name}: called from a handler, needs the window"));
        }
        if needs.window {
            given.push(syn::parse_quote!(window));
        }
        if needs.app {
            given.push(syn::parse_quote!(cx));
        }
        given
    }
}

pub fn text_of(tokens: &impl ToTokens) -> String {
    tokens.to_token_stream().to_string()
}

/// A short piece of source for a reason.
pub fn excerpt(tokens: &impl ToTokens) -> String {
    let text = text_of(tokens);
    let mut short: String = text.chars().take(60).collect();
    if short.len() < text.len() {
        short.push_str("..");
    }
    short
}
