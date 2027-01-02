//! `rsx!` as chains of builder calls.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, Pat};

use super::super::facts::key_of;
use super::super::markup::{Attribute, Choice, Component, Element, Loop, Node, Part, Text, Value};
use super::super::types::{Node as Kind, TextKind, Type};
use super::attributes::Target;
use super::{Writer, are_many, excerpt};

/// A chain being built: `div().id(..).look(..).role(..).child(..).carried(..)`.
pub(super) struct Chain {
    pub base: TokenStream,
    pub key: Option<TokenStream>,
    pub looks: Vec<Expr>,
    pub steps: Vec<TokenStream>,
    pub children: Vec<TokenStream>,
    pub carried: Vec<TokenStream>,
    pub ties: Vec<String>,
    /// `form { onsubmit }` goes around the element.
    pub on_submit: Option<Expr>,
    /// The files dropped on the element go to `actions.drop_area(..)`.
    pub drop_area: Option<Expr>,
}

impl Chain {
    pub fn new(base: TokenStream) -> Self {
        Self {
            base,
            key: None,
            looks: Vec::new(),
            steps: Vec::new(),
            children: Vec::new(),
            carried: Vec::new(),
            ties: Vec::new(),
            on_submit: None,
            drop_area: None,
        }
    }
}

/// The tags that stand in a line of text.
const INLINE_TAGS: &[&str] = &[
    "span", "a", "strong", "em", "b", "i", "small", "code", "kbd", "button", "input", "label",
    "time", "sup", "sub", "mark", "abbr", "q", "ins", "del",
];

const LAID_OUT: &[&str] = &[
    "flex",
    "inline-flex",
    "grid",
    "inline-grid",
    "hidden",
    "contents",
    "sr-only",
];

const BLOCKS: &[&str] = &[
    "flex", "grid", "block", "hidden", "absolute", "fixed", "sr-only", "contents",
];

/// The tags of a page that are plain boxes here.
const BOXES: &[&str] = &[
    "div",
    "span",
    "p",
    "section",
    "article",
    "header",
    "footer",
    "nav",
    "main",
    "aside",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "ul",
    "ol",
    "li",
    "dl",
    "dt",
    "dd",
    "figure",
    "figcaption",
    "blockquote",
    "strong",
    "em",
    "b",
    "i",
    "small",
    "code",
    "pre",
    "kbd",
    "time",
    "mark",
    "ins",
    "del",
    "q",
    "sup",
    "sub",
    "abbr",
    "output",
    "fieldset",
    "legend",
    "hr",
    "form",
    "search",
    "address",
];

/// What the browser gives to a tag before any class.
fn own_classes(tag: &str) -> &'static str {
    match tag {
        "strong" | "b" => "font-bold",
        "em" | "i" => "italic",
        "code" | "pre" | "kbd" => "font-mono",
        "ins" => "underline",
        "del" => "line-through",
        "hr" => "border-t",
        _ => "",
    }
}

fn own_role(tag: &str, is_named: bool) -> Option<&'static str> {
    match tag {
        "ul" | "ol" => Some("list"),
        "nav" => Some("navigation"),
        "main" => Some("main"),
        "aside" => Some("complementary"),
        "section" if is_named => Some("region"),
        "article" if is_named => Some("article"),
        "figure" if is_named => Some("figure"),
        "fieldset" => Some("group"),
        _ => None,
    }
}

pub(super) fn attribute<'n>(attributes: &'n [Attribute], name: &str) -> Option<&'n Attribute> {
    attributes.iter().find(|attribute| attribute.name == name)
}

/// The words of a class written in place. None when some of it is worked out.
fn written_words(attributes: &[Attribute]) -> Option<Vec<String>> {
    let Some(class) = attribute(attributes, "class") else {
        return Some(Vec::new());
    };
    let Value::Text(text) = &class.value else {
        return None;
    };
    let mut words = Vec::new();
    for part in &text.parts {
        match part {
            Part::Raw(raw) => words.extend(raw.split_whitespace().map(str::to_string)),
            Part::Value { .. } => return None,
        }
    }
    Some(words)
}

fn has_word(words: &[String], known: &[&str]) -> bool {
    words.iter().any(|word| {
        let last = word.rsplit(':').next().unwrap_or(word);
        known.contains(&last)
    })
}

fn is_upload_input(node: &Node) -> bool {
    let Node::Element(element) = node else {
        return false;
    };
    attribute(&element.attributes, "data-ndekoui-upload-input").is_some()
}

fn is_in_line(node: &Node) -> bool {
    let Node::Element(element) = node else {
        return false;
    };
    let is_inline_tag = INLINE_TAGS.contains(&element.tag.as_str());
    let words = written_words(&element.attributes);
    is_inline_tag && words.is_some_and(|words| !has_word(&words, BLOCKS))
}

impl Writer<'_> {
    /// The value of an `rsx!`.
    pub(super) fn drawn(&mut self, found: &syn::Macro) -> Expr {
        let key = key_of(found);
        let nodes = self.facts.markup_of(found);
        let is_exit = self.facts.exits.contains(&key);
        if is_exit && self.facts.gives_many {
            return self.many(&nodes);
        }
        if is_exit && self.facts.gives_shapes {
            return self.shapes(&nodes);
        }
        let is_list = are_many(&nodes, self.facts, self.children_name.is_some());
        if is_exit && is_list {
            // Nobody but the page draws it, as one block.
            let steps = self.children(&nodes);
            return self.parsed(quote!(div() #(#steps)* .into_any_element()));
        }
        let is_plain = is_exit && self.facts.is_plain_exit;
        match nodes.as_slice() {
            [] => syn::parse_quote!(Empty.into_any_element()),
            [node] if is_plain => self.single(node),
            nodes => self.any_of(nodes),
        }
    }

    /// A handler, or a function handed on, has no window to draw with.
    fn can_draw_here(&self) -> bool {
        self.kept_depth == 0 && !self.is_handed_on
    }

    fn given_window(&mut self, component: &Component) -> Vec<Expr> {
        let needs = super::super::twins::Needs {
            window: true,
            app: true,
        };
        let name = excerpt(&component.path);
        self.handed(needs, &name)
    }

    /// Several roots where one element is wanted: they are laid out as the parent lays its own.
    pub(super) fn joined(&mut self, nodes: &[Node]) -> Expr {
        match nodes {
            [Node::Loop(_)] => {
                let steps = self.children(nodes);
                self.parsed(quote!(Roots::new() #(#steps)*))
            }
            [node] => self.single(node),
            nodes => {
                let steps = self.children(nodes);
                self.parsed(quote!(Roots::new() #(#steps)*))
            }
        }
    }

    /// The roots of a function that gives a list.
    fn many(&mut self, nodes: &[Node]) -> Expr {
        if let [Node::Component(component)] = nodes
            && self.is_list(component)
        {
            let made = self.component(component);
            return self.parsed(quote!(#made.roots(window, cx)));
        }
        if let [Node::Value(value)] = nodes
            && self.gives_many(value)
        {
            return self.expr(value);
        }
        let steps = self.children(nodes);
        self.parsed(quote!(Roots::new() #(#steps)*))
    }

    fn is_list(&self, component: &Component) -> bool {
        let function = self.facts.components.get(&key_of(&component.path));
        function.is_some_and(|function| function.is_component && function.gives_many.get())
    }

    pub(super) fn single(&mut self, node: &Node) -> Expr {
        match node {
            Node::Element(element) => self.element(element),
            Node::Component(component) => self.component(component),
            Node::Text(text) => self.shown_text(text),
            Node::Value(value) => self.shown_value(value),
            Node::Choice(choice) => self.chosen(choice),
            Node::Loop(_) => self.stopped("a loop as a single element"),
        }
    }

    fn any_of(&mut self, nodes: &[Node]) -> Expr {
        match nodes {
            [] => syn::parse_quote!(Empty.into_any_element()),
            nodes => {
                let element = self.joined(nodes);
                into_any(&element)
            }
        }
    }

    fn chosen(&mut self, choice: &Choice) -> Expr {
        let condition = self.condition(&choice.condition);
        let then = self.any_of(&choice.then);
        let otherwise = self.any_of(choice.otherwise.as_deref().unwrap_or_default());
        syn::parse_quote!(if #condition { #then } else { #otherwise })
    }

    fn condition(&mut self, condition: &Expr) -> Expr {
        self.expr(condition)
    }

    fn shown_text(&mut self, text: &Text) -> Expr {
        if let Some(whole) = text.as_static() {
            return syn::parse_quote!(#whole);
        }
        if let Some(value) = text.as_lone_value() {
            return self.shown_value(value);
        }
        self.format_text(text)
    }

    /// A value drawn as a child: text, number or element.
    fn shown_value(&mut self, value: &Expr) -> Expr {
        let is_worked_out = matches!(value, Expr::Binary(_) | Expr::Cast(_) | Expr::Unary(_));
        if is_worked_out {
            let whole = self.expr(value);
            return syn::parse_quote!((#whole).to_string());
        }
        let Some(kind) = self.type_of(value) else {
            return self.stopped(format!("shown value not read: {}", excerpt(value)));
        };
        if let Some(text) = self.types.text_kind(kind) {
            return self.given_text(value, kind, text);
        }
        match self.types.bare_node(kind).clone() {
            Kind::Data(name, _) if &*name == "Element" => self.expr(value),
            Kind::Open | Kind::Generic(_) => {
                let shown = self.receiver(value);
                syn::parse_quote!(#shown.to_string())
            }
            Kind::Data(name, items) if &*name == "Option" => {
                let shown = self.expr(value);
                let is_drawn = items
                    .first()
                    .is_some_and(|inner| self.types.is_named(*inner, "Element"));
                match is_drawn {
                    true => syn::parse_quote!(#shown.unwrap_or_else(|| Empty.into_any_element())),
                    false => syn::parse_quote!(#shown.unwrap_or_default()),
                }
            }
            _ => {
                let shown = self.receiver(value);
                syn::parse_quote!(#shown.to_string())
            }
        }
    }

    /// A text on its way to an element or a builder, which keep it.
    fn given_text(&mut self, value: &Expr, kind: Type, text: TextKind) -> Expr {
        let is_lent = self.types.is_reference(kind);
        let written = self.receiver(value);
        match (text, is_lent) {
            (TextKind::Static | TextKind::Given, true) if matches!(written, Expr::Path(_)) => {
                syn::parse_quote!(*#written)
            }
            (TextKind::Static | TextKind::Given, _) => written,
            (TextKind::Borrowed, _) => syn::parse_quote!(#written.to_string()),
            (TextKind::Owned, true) => match written {
                Expr::Reference(reference) => {
                    let inner = reference.expr;
                    syn::parse_quote!(#inner.clone())
                }
                other => syn::parse_quote!(#other.clone()),
            },
            (TextKind::Owned, false) => match written {
                Expr::Path(path) if path.path.get_ident().is_some() => {
                    syn::parse_quote!(#path.__own())
                }
                Expr::Field(field) => syn::parse_quote!(#field.clone()),
                Expr::Index(field) => syn::parse_quote!(#field.clone()),
                other => other,
            },
        }
    }

    /// The text of an attribute: `impl Into<SharedString>`.
    pub(super) fn text_value(&mut self, value: &Value) -> Expr {
        match value {
            Value::Text(text) => self.shown_text(text),
            Value::Expr(expr) => {
                let kind = self.type_of(expr);
                let option = kind.and_then(|kind| self.types.argument(kind, "Option"));
                if option.is_some() {
                    return self.stopped(format!("an optional text: {}", excerpt(expr)));
                }
                self.shown_value(expr)
            }
            Value::Choice {
                condition,
                then,
                otherwise: Some(otherwise),
            } => {
                let condition = self.condition(condition);
                let then = self.text_value(then);
                let otherwise = self.text_value(otherwise);
                syn::parse_quote!(if #condition { #then } else { #otherwise })
            }
            Value::Choice { .. } => self.stopped("a text without its other case"),
        }
    }

    pub(super) fn children(&mut self, nodes: &[Node]) -> Vec<TokenStream> {
        let mut steps = Vec::new();
        for node in merged_texts(nodes) {
            if matches!(&node, Shown::Node(node) if is_upload_input(node)) {
                // `open_file_dialog` asks the system itself.
                continue;
            }
            let step = match &node {
                Shown::Words(text) => {
                    let text = self.shown_text(text);
                    quote!(.child(#text))
                }
                Shown::Node(node) => self.child(node),
            };
            steps.push(step);
        }
        steps
    }

    fn child(&mut self, node: &Node) -> TokenStream {
        match node {
            Node::Value(value) => self.child_value(value),
            Node::Choice(choice) => self.child_choice(choice),
            Node::Loop(looped) => self.child_loop(looped),
            Node::Component(component) if self.is_list(component) && self.can_draw_here() => {
                let given = self.given_window(component);
                let made = self.component(component);
                quote!(.children(#made.roots(#(#given),*)))
            }
            other => {
                let element = self.single(other);
                quote!(.child(#element))
            }
        }
    }

    fn child_value(&mut self, value: &Expr) -> TokenStream {
        if let Expr::Path(path) = value
            && let Some(name) = path.path.get_ident()
            && self.children_name.as_deref() == Some(name.to_string().as_str())
        {
            return quote!(.children(children));
        }
        if let Expr::Field(field) = value
            && matches!(&field.member, syn::Member::Named(name) if name == "children")
        {
            let children = self.expr(value);
            return quote!(.children(#children));
        }
        let Some(kind) = self.type_of(value) else {
            let reason = format!("child not read: {}", excerpt(value));
            self.stop(reason);
            return TokenStream::new();
        };
        let gives_many = self.gives_many(value);
        let is_list = match self.types.bare_node(kind) {
            Kind::Data(name, _) => matches!(&**name, "Option" | "Vec" | "Iterator" | "VecDeque"),
            _ => false,
        };
        if gives_many {
            let value = self.expr(value);
            return quote!(.children(#value));
        }
        if is_list {
            let inner = match self.types.bare_node(kind) {
                Kind::Data(_, items) => items.first().copied(),
                _ => None,
            };
            let is_drawn = inner.is_some_and(|inner| self.types.is_named(inner, "Element"));
            let is_text = inner.and_then(|inner| self.types.text_kind(inner));
            let is_kept = matches!(
                is_text,
                Some(TextKind::Static | TextKind::Owned | TextKind::Given)
            );
            if is_drawn || is_kept {
                let value = self.expr(value);
                return quote!(.children(#value));
            }
            let kind = self.describe(value);
            self.stop(format!("child of type {kind}"));
            return TokenStream::new();
        }
        let shown = self.shown_value(value);
        quote!(.child(#shown))
    }

    fn gives_many(&self, value: &Expr) -> bool {
        let Expr::Call(call) = value else {
            return false;
        };
        let Expr::Path(path) = &*call.func else {
            return false;
        };
        let function = self.facts.callees.get(&key_of(&path.path));
        function.is_some_and(|function| function.gives_many.get())
    }

    fn child_choice(&mut self, choice: &Choice) -> TokenStream {
        let otherwise = choice.otherwise.as_deref();
        if otherwise.is_none()
            && let Some(step) = self.when_some(choice)
        {
            return step;
        }
        let has_let = has_let(&choice.condition);
        let is_simple = otherwise.is_none() && !has_let;
        if is_simple {
            let condition = self.condition(&choice.condition);
            let steps = self.children(&choice.then);
            return quote!(.when(#condition, |parent| parent #(#steps)*));
        }
        let mut cases = TokenStream::new();
        let mut current = choice;
        loop {
            let condition = self.condition(&current.condition);
            let steps = self.children(&current.then);
            cases.extend(quote!(if #condition { return parent #(#steps)*; }));
            match current.otherwise.as_deref() {
                Some([Node::Choice(next)]) => current = next,
                Some(nodes) => {
                    let steps = self.children(nodes);
                    cases.extend(quote!(parent #(#steps)*));
                    break;
                }
                None => {
                    cases.extend(quote!(parent));
                    break;
                }
            }
        }
        quote!(.map(|parent| { #cases }))
    }

    /// `if let Some(tag) = plan.tag { .. }` is `.when_some(plan.tag, |parent, tag| ..)`.
    fn when_some(&mut self, choice: &Choice) -> Option<TokenStream> {
        let Expr::Let(tested) = &choice.condition else {
            return None;
        };
        let Pat::TupleStruct(pattern) = &*tested.pat else {
            return None;
        };
        let is_some = pattern.path.is_ident("Some") && pattern.elems.len() == 1;
        if !is_some {
            return None;
        }
        let mut inner = pattern.elems.first()?.clone();
        let is_plain = matches!(inner, Pat::Ident(_) | Pat::Tuple(_));
        let kind = self.type_of(&tested.expr)?;
        let is_option = self.types.argument(kind, "Option").is_some();
        if !(is_plain && is_option) {
            return None;
        }
        let is_lent = self.types.is_reference(kind);
        let value: Expr = match (&*tested.expr, is_lent) {
            (Expr::Reference(reference), true) => {
                let value = self.receiver(&reference.expr);
                syn::parse_quote!(#value.as_ref())
            }
            (other, true) => {
                let value = self.receiver(other);
                syn::parse_quote!(#value.as_ref())
            }
            (other, false) => self.expr(other),
        };
        self.rewrite_pattern(&mut inner);
        let steps = self.children(&choice.then);
        let mut names = Vec::new();
        super::owned::names_in(&inner, &mut names);
        let is_taken = names.iter().any(|name| name == "parent");
        if is_taken {
            return Some(quote!(.when_some(#value, |element, #inner| element #(#steps)*)));
        }
        Some(quote!(.when_some(#value, |parent, #inner| parent #(#steps)*)))
    }

    fn child_loop(&mut self, looped: &Loop) -> TokenStream {
        let Some(items) = self.iterated(&looped.items) else {
            return TokenStream::new();
        };
        let mut pattern = looped.pattern.clone();
        self.rewrite_pattern(&mut pattern);
        let body = match looped.body.as_slice() {
            [] => return TokenStream::new(),
            nodes if are_many(nodes, self.facts, self.children_name.is_some()) => {
                let elements = self.many(nodes);
                (quote!(flat_map), quote!(#elements))
            }
            [Node::Choice(choice)] => self.loop_choice(choice),
            [node] => {
                let element = self.single(node);
                (quote!(map), quote!(#element))
            }
            nodes => {
                let elements = self.many(nodes);
                (quote!(flat_map), quote!(#elements))
            }
        };
        let (method, body) = body;
        let pattern = super::print::used_pattern(pattern, &body);
        quote!(.children(#items.#method(|#pattern| #body)))
    }

    fn loop_choice(&mut self, choice: &Choice) -> (TokenStream, TokenStream) {
        let condition = self.condition(&choice.condition);
        let Some(otherwise) = &choice.otherwise else {
            let element = self.joined(&choice.then);
            let has_let = has_let(&choice.condition);
            if has_let {
                return (
                    quote!(filter_map),
                    quote!({
                        if #condition {
                            return Some(#element);
                        }
                        None
                    }),
                );
            }
            return (quote!(filter_map), quote!((#condition).then(|| #element)));
        };
        let then = self.any_of(&choice.then);
        let otherwise = self.any_of(otherwise);
        (
            quote!(map),
            quote!({
                if #condition {
                    return #then;
                }
                #otherwise
            }),
        )
    }

    /// What a `for` goes through, as an iterator.
    pub(super) fn iterated(&mut self, items: &Expr) -> Option<Expr> {
        let kind = self.type_of(items)?;
        let is_lent = self.types.is_reference(kind);
        let name = match self.types.bare_node(kind) {
            Kind::Data(name, _) => name.to_string(),
            _ => String::new(),
        };
        let written = match name.as_str() {
            "Iterator" => self.expr(items),
            "Range" => {
                let range = match items {
                    Expr::Paren(inner) => self.expr(&inner.expr),
                    other => self.expr(other),
                };
                match range {
                    Expr::Range(_) => syn::parse_quote!((#range)),
                    other => other,
                }
            }
            "" => {
                let kind = self.describe(items);
                self.stop(format!("loop over {kind}: {}", excerpt(items)));
                return None;
            }
            _ if is_lent => {
                let list = match items {
                    Expr::Reference(reference) => self.receiver(&reference.expr),
                    other => self.receiver(other),
                };
                syn::parse_quote!(#list.iter())
            }
            _ => {
                let list = self.expr(items);
                syn::parse_quote!(#list.into_iter())
            }
        };
        Some(written)
    }

    fn element(&mut self, element: &Element) -> Expr {
        let tag = element.tag.as_str();
        if tag == "svg" {
            return self.vector(element);
        }
        if matches!(tag, "option" | "optgroup") {
            return self.select_option(element);
        }
        if !element.spreads.is_empty() {
            return self.stopped("attributes spread on an element");
        }
        let drop_area = self.drop_area_of(&element.attributes);
        let is_heard_above = |attribute: &Attribute| {
            let is_dragged = attribute.name.starts_with("ondrag") || attribute.name == "ondrop";
            drop_area.is_some() && is_dragged
        };
        let attributes = element.attributes.iter();
        let attributes = attributes
            .filter(|attribute| !is_heard_above(attribute) && !self.is_seen_by_probe(attribute));
        let attributes: Vec<Attribute> = attributes.cloned().collect();
        let is_named = attribute(&element.attributes, "aria-label").is_some();
        let is_box = BOXES.contains(&tag);
        let is_tag = is_box && self.asks_for_tag(&attributes);
        let base = match tag {
            "button" => quote!(html::button()),
            "a" => quote!(html::anchor()),
            "input" => quote!(html::input()),
            "textarea" => quote!(html::textarea()),
            "label" => quote!(html::label()),
            "table" => quote!(html::table()),
            "thead" | "tbody" | "tfoot" => quote!(html::table_part()),
            "tr" => quote!(html::table_row()),
            "th" | "td" => quote!(html::table_cell()),
            "caption" => quote!(html::caption()),
            "img" => self.image(element),
            _ if is_tag => quote!(html::tag()),
            _ if is_box && self.runs_in_lines(element) => quote!(html::inline()),
            _ if is_box => quote!(div()),
            _ => return self.stopped(format!("tag: {tag}")),
        };
        let target = match (is_tag || !is_box, tag) {
            (_, "img") => Target::Plain,
            (true, _) => Target::Tag,
            (false, _) => Target::Plain,
        };
        let mut chain = Chain::new(base);
        let own = own_classes(tag);
        if !own.is_empty() {
            let look = self.class_look(own);
            chain.looks.push(look);
        }
        let has_role = attribute(&element.attributes, "role").is_some();
        if let (false, Some(role)) = (has_role, own_role(tag, is_named)) {
            chain.steps.push(self.role_step(role));
        }
        for attribute in &attributes {
            let is_source = tag == "img" && attribute.name == "src";
            if !is_source {
                self.attribute(&mut chain, target, tag, attribute);
            }
        }
        self.frame_of_field(&mut chain, element);
        chain.children = self.children(&element.children);
        chain.drop_area = drop_area;
        self.finished(chain, target)
    }

    /// The box around a field, when a script goes from the field to it.
    fn frame_of_field(&mut self, chain: &mut Chain, element: &Element) {
        let mut ids = element.children.iter().filter_map(|child| match child {
            Node::Component(field) => attribute(&field.attributes, "id"),
            Node::Element(field) if field.tag == "input" => attribute(&field.attributes, "id"),
            _ => None,
        });
        let Some(id) = ids.next_back() else {
            return;
        };
        let is_shaken = self.has_script(&["__ID__)?.parentElement", ".animate("]);
        let is_left = self.has_script(&["(fieldId)?.parentElement", "closeFromOutside"]);
        if !is_shaken && !is_left {
            return;
        }
        let Some(id) = id.value.as_lone_value().cloned() else {
            return;
        };
        let id = self.expr(&id);
        if is_shaken {
            let frame = quote!(.carried(page::shaken(format!("{}-box", #id))));
            chain.carried.push(frame);
        }
        if is_left {
            let frame = quote!(.child(page::name_place(format!("{}-box", #id))));
            chain.steps.push(frame);
        }
    }

    /// Whether a script of this file holds all of these words.
    pub(super) fn has_script(&self, words: &[&str]) -> bool {
        let scripts = self.rules.scripts.iter();
        let mut here = scripts.filter(|(id, _)| {
            let module = id.rsplit_once("::").map(|(module, _)| module);
            module == Some(self.module.as_str())
        });
        here.any(|(_, script)| words.iter().all(|word| script.contains(word)))
    }

    fn image(&mut self, element: &Element) -> TokenStream {
        let Some(source) = attribute(&element.attributes, "src") else {
            self.stop("an image without a source");
            return quote!(div());
        };
        let source = self.text_value(&source.value);
        quote!(img(#source))
    }

    /// A box whose children follow one another in lines, as words do.
    fn runs_in_lines(&self, element: &Element) -> bool {
        let Some(words) = written_words(&element.attributes) else {
            return false;
        };
        if has_word(&words, LAID_OUT) {
            return false;
        }
        let nodes = &element.children;
        let has_inline = nodes.iter().any(is_in_line);
        let count = merged_texts(nodes).len();
        let has_text = nodes.iter().any(|node| matches!(node, Node::Text(_)));
        has_inline || (has_text && count > 1)
    }

    pub(super) fn finished(&mut self, chain: Chain, target: Target) -> Expr {
        let Chain {
            base,
            key,
            looks,
            steps,
            children,
            carried,
            on_submit,
            drop_area,
            ..
        } = chain;
        let needs_look = matches!(target, Target::Plain) && !steps.is_empty();
        let look = match (looks.is_empty(), needs_look) {
            (true, false) => TokenStream::new(),
            _ => {
                let look = self.joined_looks(looks);
                quote!(.look(#look))
            }
        };
        let element = quote!(#base #key #look #(#steps)* #(#children)* #(#carried)*);
        let element = match on_submit {
            Some(on_submit) => quote!(control::form(#on_submit, #element)),
            None => element,
        };
        let element = match drop_area {
            Some(actions) => quote!(#actions.drop_area(#element)),
            None => element,
        };
        self.parsed(element)
    }

    /// The upload whose four handlers hear the files dragged over an element.
    fn drop_area_of(&mut self, attributes: &[Attribute]) -> Option<Expr> {
        let dropped = attribute(attributes, "ondrop")?;
        let Value::Expr(Expr::Closure(closure)) = &dropped.value else {
            return None;
        };
        let Expr::MethodCall(call) = &*closure.body else {
            return None;
        };
        let is_upload = call.method == "handle_drop";
        is_upload.then(|| self.receiver(&call.receiver))
    }

    /// `option { value, "Text" }` is an entry of `SelectNative`.
    fn select_option(&mut self, element: &Element) -> Expr {
        let is_group = element.tag == "optgroup";
        let mut steps = Vec::new();
        for attribute in &element.attributes {
            let value = &attribute.value;
            let step = match attribute.name.as_str() {
                "key" => {
                    let key = self.text_value(value);
                    quote!(.key(#key))
                }
                "value" => {
                    let text = self.text_value(value);
                    quote!(.value(#text))
                }
                "label" if is_group => {
                    let text = self.text_value(value);
                    quote!(.label(#text))
                }
                "disabled" | "selected" => {
                    let name = self.quoted(&attribute.name);
                    let Value::Expr(holds) = value else {
                        self.stop(format!("option: {name} worked out"));
                        continue;
                    };
                    let holds = self.expr(holds);
                    quote!(.#name(#holds))
                }
                name => {
                    self.stop(format!("option with {name}"));
                    continue;
                }
            };
            steps.push(step);
        }
        let children = self.children(&element.children);
        let base = match is_group {
            true => quote!(SelectOptionGroup::new()),
            false => quote!(SelectOption::new()),
        };
        self.parsed(quote!(#base #(#steps)* #(#children)*))
    }

    fn component(&mut self, component: &Component) -> Expr {
        let key = key_of(&component.path);
        let function = self.facts.components.get(&key).cloned();
        let Some(function) = function else {
            return self.stopped(format!("component not found: {}", excerpt(&component.path)));
        };
        let is_icon = !function.is_component;
        if is_icon {
            return self.icon(component);
        }
        if !component.spreads.is_empty() {
            return self.stopped("props spread on a component");
        }
        self.made_component(component, &function)
    }
}

pub(super) fn into_any(element: &Expr) -> Expr {
    let is_block = matches!(element, Expr::If(_) | Expr::Match(_) | Expr::Block(_));
    if is_block {
        // Each branch is already one.
        return element.clone();
    }
    let is_any = matches!(element, Expr::Path(_));
    if is_any {
        return element.clone();
    }
    syn::parse_quote!(#element.into_any_element())
}

fn has_let(condition: &Expr) -> bool {
    match condition {
        Expr::Let(_) => true,
        Expr::Binary(binary) => has_let(&binary.left) || has_let(&binary.right),
        _ => false,
    }
}

enum Shown<'n> {
    Words(Text),
    Node(&'n Node),
}

/// Texts that follow one another are one text.
fn merged_texts(nodes: &[Node]) -> Vec<Shown<'_>> {
    let mut shown: Vec<Shown> = Vec::new();
    for node in nodes {
        let Node::Text(text) = node else {
            shown.push(Shown::Node(node));
            continue;
        };
        if let Some(Shown::Words(before)) = shown.last_mut() {
            before.parts.extend(text.parts.iter().cloned());
            continue;
        }
        shown.push(Shown::Words(text.clone()));
    }
    shown
}
