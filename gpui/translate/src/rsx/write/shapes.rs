//! Drawings: `svg` elements and icons.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, ExprCall};

use super::super::facts::key_of;
use super::super::markup::{Attribute, Choice, Component, Element, Node, Part, Text, Value};
use super::super::types::{Node as Kind, Role};
use super::attributes::Target;
use super::markup::{Chain, attribute};
use super::props::Prop;
use super::{Writer, excerpt};

/// What a look says of a shape.
const PAINTED: &[&str] = &[
    "fill",
    "stroke",
    "stroke-width",
    "stroke-dasharray",
    "stroke-dashoffset",
    "opacity",
];

/// What the shape says itself.
const SPOKEN: &[&str] = &[
    "clip-rule",
    "fill-opacity",
    "fill-rule",
    "pathLength",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-opacity",
    "transform",
    "vector-effect",
];

/// What a group hands to the shapes it holds.
#[derive(Clone, Default)]
struct Around {
    looks: Vec<Expr>,
    steps: Vec<TokenStream>,
}

fn styled(property: &str, value: &Value) -> Option<Text> {
    let mut parts = vec![Part::Raw(format!("{property}:"))];
    match value {
        Value::Text(text) => parts.extend(text.parts.iter().cloned()),
        Value::Expr(expr) => parts.push(Part::Value {
            expr: expr.clone(),
            format: String::new(),
        }),
        Value::Choice { .. } => return None,
    }
    Some(Text { parts })
}

const STYLE: Role = Role {
    is_class: false,
    is_style: true,
    is_text: false,
};

impl Writer<'_> {
    /// `svg { viewBox, dangerous_inner_html }`: a drawing kept as a text.
    fn written_drawing(&mut self, element: &Element, inner: &Value) -> Expr {
        let view = attribute(&element.attributes, "viewBox");
        let view = match view {
            Some(view) => self.lent_text(&view.value),
            None => self.stopped("a drawing kept as a text without its view box"),
        };
        let inner = self.lent_text(inner);
        let mut chain = Chain::new(quote!(div()));
        for attribute in &element.attributes {
            let name = attribute.name.as_str();
            match name {
                "viewBox" | "xmlns" | "shape-rendering" | "images" | "dangerous_inner_html" => {}
                "width" | "height" => self.sized(&mut chain, name, &attribute.value),
                _ => self.attribute(&mut chain, Target::Plain, "svg", attribute),
            }
        }
        chain
            .children
            .push(quote!(.child(paint::markup(#view, #inner))));
        self.finished(chain, Target::Plain)
    }

    fn sized(&mut self, chain: &mut Chain, name: &str, value: &Value) {
        let mut size = styled(name, value).unwrap_or(Text { parts: vec![] });
        let has_unit = size
            .as_static()
            .is_some_and(|text| text.ends_with(char::is_alphabetic) || text.ends_with('%'));
        if !has_unit {
            size.parts.push(Part::Raw("px".to_string()));
        }
        let look = self.text_look(&size, STYLE);
        chain.looks.insert(0, look);
    }

    pub(super) fn vector(&mut self, element: &Element) -> Expr {
        if let Some(inner) = attribute(&element.attributes, "dangerous_inner_html") {
            return self.written_drawing(element, &inner.value);
        }
        let base = match attribute(&element.attributes, "viewBox") {
            Some(view) => self.viewed(&view.value),
            None => self.measured(element),
        };
        let mut chain = Chain::new(base);
        let mut around = Around::default();
        for attribute in &element.attributes {
            let name = attribute.name.as_str();
            match name {
                "viewBox" | "xmlns" | "role" | "shape-rendering" | "focusable" | "overflow" => {}
                "preserveAspectRatio" => {
                    let shown = match &attribute.value {
                        Value::Text(text) => text.as_static().unwrap_or_default(),
                        _ => String::new(),
                    };
                    let is_stretched = shown == "none";
                    let is_covering = shown.ends_with("slice");
                    if is_stretched {
                        chain.steps.push(quote!(.stretched()));
                    }
                    if is_covering {
                        chain.steps.push(quote!(.covering()));
                    }
                }
                "width" | "height" => self.sized(&mut chain, name, &attribute.value),
                _ if is_nothing(name, &attribute.value) => {
                    around.steps.push(quote!(.attribute(#name, "none")));
                }
                _ if PAINTED.contains(&name) => {
                    self.paint_with(name, &attribute.value, &mut around, false);
                    chain.looks.splice(0..0, around.looks.drain(..));
                }
                _ if SPOKEN.contains(&name) => {
                    let value = self.spoken(&attribute.value);
                    around.steps.push(quote!(.attribute(#name, #value)));
                }
                _ => self.attribute(&mut chain, Target::Made, "svg", attribute),
            }
        }
        for node in &element.children {
            let steps = self.shape(node, &around);
            chain.children.extend(steps);
        }
        self.finished(chain, Target::Made)
    }

    /// The shapes a function gives back.
    pub(super) fn shapes(&mut self, nodes: &[Node]) -> Expr {
        if let [Node::Value(value)] = nodes {
            return self.expr(value);
        }
        let steps = self.shapes_under(nodes, &Around::default());
        self.parsed(quote!(Shapes::new() #(#steps)*))
    }

    /// `ShapeOf { share: 0.5 }` is `shape_of(0.5)`.
    fn shape_call(&mut self, component: &Component) -> Expr {
        let function = self.facts.components.get(&key_of(&component.path)).cloned();
        let Some(function) = function else {
            return self.stopped("a component inside a drawing");
        };
        let needs = self.needs_of(&function);
        let mut arguments = self.handed(needs, &function.name);
        for property in &function.parameters {
            let prop = Prop::of(property, self.types);
            let given = component
                .attributes
                .iter()
                .find(|attribute| attribute.name == property.name);
            let Some(given) = given else {
                arguments.push(self.first_value(&prop, property));
                continue;
            };
            let value = self.prop_value(&prop, &given.value);
            arguments.push(match prop.is_optional {
                true => syn::parse_quote!(Some(#value)),
                false => value,
            });
        }
        let mut path = component.path.clone();
        if let Some(last) = path.segments.last_mut() {
            last.ident = quote::format_ident!("{}", self.function_name(&function));
        }
        syn::parse_quote!(#path(#(#arguments),*))
    }

    /// The drawing seen through its view box.
    fn viewed(&mut self, view: &Value) -> TokenStream {
        if let Some((width, height)) = self.view_box(view) {
            return quote!(paint::vector(#width, #height));
        }
        let text = self.lent_text(view);
        quote!(paint::vector_in(#text))
    }

    /// Without a view box, a unit is a pixel.
    fn measured(&mut self, element: &Element) -> TokenStream {
        let has_size = ["width", "height"]
            .iter()
            .all(|name| attribute(&element.attributes, name).is_some());
        if !has_size {
            return quote!(paint::vector_of_box());
        }
        let width = self.coordinate(element, "width");
        let height = self.coordinate(element, "height");
        quote!(paint::vector(#width, #height))
    }

    /// A colour goes in the look, a text worked out goes in as it is.
    fn paint_with(&mut self, name: &str, value: &Value, said: &mut Around, is_shape: bool) {
        let is_color = matches!(name, "fill" | "stroke");
        let expr = match value {
            Value::Expr(expr) => Some(expr.clone()),
            Value::Text(text) => text.as_lone_value().cloned(),
            Value::Choice { .. } => None,
        };
        let is_text = expr
            .and_then(|expr| self.type_of(&expr))
            .is_some_and(|kind| self.types.leaf_of(kind).is_some());
        let is_mixed = matches!(value, Value::Text(text) if text.as_static().is_none());
        if is_shape && !is_color && (is_text || is_mixed) {
            let value = self.spoken(value);
            said.steps.push(quote!(.attribute(#name, #value)));
            return;
        }
        let look = self.painted(name, value);
        said.looks.insert(0, look);
    }

    fn painted(&mut self, property: &str, value: &Value) -> Expr {
        let Some(text) = styled(property, value) else {
            return self.stopped(format!("{property} under a condition"));
        };
        self.text_look(&text, STYLE)
    }

    fn view_box(&mut self, value: &Value) -> Option<(Expr, Expr)> {
        let Value::Text(text) = value else {
            return None;
        };
        let mut steps: Vec<Part> = Vec::new();
        for part in &text.parts {
            match part {
                Part::Raw(raw) => {
                    let words = raw.split_whitespace();
                    steps.extend(words.map(|word| Part::Raw(word.to_string())));
                }
                Part::Value { .. } => steps.push(part.clone()),
            }
        }
        let [x, y, width, height] = steps.as_slice() else {
            return None;
        };
        let is_zero = |part: &Part| matches!(part, Part::Raw(raw) if raw == "0");
        if !(is_zero(x) && is_zero(y)) {
            return None;
        }
        let width = self.small_number(&Text {
            parts: vec![width.clone()],
        })?;
        let height = self.small_number(&Text {
            parts: vec![height.clone()],
        })?;
        Some((width, height))
    }

    /// A number of a drawing, which are `f32`.
    fn small_number(&mut self, text: &Text) -> Option<Expr> {
        if let Some(text) = text.as_static() {
            let number: f32 = text.trim().parse().ok()?;
            return Some(syn::parse_str(&format!("{number:?}")).expect("a number"));
        }
        let [Part::Value { expr, .. }] = text.parts.as_slice() else {
            return None;
        };
        let is_text = self
            .type_of(expr)
            .is_some_and(|kind| self.types.leaf_of(kind).is_some());
        if is_text {
            return None;
        }
        let name = self.type_name(expr);
        let written = self.expr(expr);
        if name == "f32" {
            return Some(written);
        }
        let is_tight = matches!(
            written,
            Expr::Path(_) | Expr::Field(_) | Expr::Call(_) | Expr::MethodCall(_)
        );
        if is_tight {
            return Some(syn::parse_quote!(#written as f32));
        }
        Some(syn::parse_quote!((#written) as f32))
    }

    fn coordinate(&mut self, element: &Element, name: &str) -> Expr {
        let Some(found) = attribute(&element.attributes, name) else {
            return syn::parse_quote!(0.0);
        };
        let text = match &found.value {
            Value::Text(text) => text.clone(),
            Value::Expr(expr) => Text {
                parts: vec![Part::Value {
                    expr: expr.clone(),
                    format: String::new(),
                }],
            },
            Value::Choice { .. } => {
                return self.stopped(format!("{name} under a condition"));
            }
        };
        match self.small_number(&text) {
            Some(number) => number,
            None => {
                let value = self.lent_text(&found.value);
                syn::parse_quote!(paint::number(#value))
            }
        }
    }

    fn shape(&mut self, node: &Node, around: &Around) -> Vec<TokenStream> {
        match node {
            Node::Element(element) if element.tag == "g" => self.group(element, around),
            Node::Element(element) => {
                let shape = self.one_shape(element, around);
                vec![quote!(.shape(#shape))]
            }
            Node::Choice(choice) => self.shape_choice(choice, around),
            Node::Loop(looped) => {
                let Some(items) = self.iterated(&looped.items) else {
                    return Vec::new();
                };
                let mut pattern = looped.pattern.clone();
                self.rewrite_pattern(&mut pattern);
                let lone = match looped.body.as_slice() {
                    [Node::Element(element)] if element.tag != "g" => Some(element),
                    _ => None,
                };
                let Some(element) = lone else {
                    let steps = self.shapes_under(&looped.body, around);
                    let shapes = quote!(Shapes::new() #(#steps)*);
                    let pattern = super::print::used_pattern(pattern, &shapes);
                    return vec![quote!(.shapes(#items.flat_map(|#pattern| #shapes)))];
                };
                let shape = self.one_shape(element, around);
                let pattern = super::print::used_pattern(pattern, &quote!(#shape));
                vec![quote!(.shapes(#items.map(|#pattern| #shape)))]
            }
            Node::Value(value) if super::exits::calls_shapes(value, self.facts) => {
                let shapes = self.expr(value);
                vec![quote!(.shapes(#shapes))]
            }
            Node::Component(component) => {
                let shapes = self.shape_call(component);
                vec![quote!(.shapes(#shapes))]
            }
            Node::Value(value) => {
                self.stop(format!("a shape made elsewhere: {}", excerpt(value)));
                Vec::new()
            }
            Node::Text(_) => {
                self.stop("a text inside a drawing");
                Vec::new()
            }
        }
    }

    fn shape_choice(&mut self, choice: &Choice, around: &Around) -> Vec<TokenStream> {
        let is_let = matches!(choice.condition, Expr::Let(_));
        let condition = self.expr(&choice.condition);
        let then = self.shapes_under(&choice.then, around);
        let steps = match &choice.otherwise {
            None => quote!(.map(|drawing| {
                if #condition {
                    return drawing #(#then)*;
                }
                drawing
            })),
            Some(otherwise) => {
                let otherwise = self.shapes_under(otherwise, around);
                quote!(.map(|drawing| {
                    if #condition {
                        return drawing #(#then)*;
                    }
                    drawing #(#otherwise)*
                }))
            }
        };
        if !is_let && choice.otherwise.is_none() {
            return vec![quote!(.when(#condition, |drawing| drawing #(#then)*))];
        }
        vec![steps]
    }

    fn shapes_under(&mut self, nodes: &[Node], around: &Around) -> Vec<TokenStream> {
        let mut steps = Vec::new();
        for node in nodes {
            steps.extend(self.shape(node, around));
        }
        steps
    }

    fn group(&mut self, element: &Element, around: &Around) -> Vec<TokenStream> {
        let mut inner = around.clone();
        self.shape_attributes(element, &mut inner, &[]);
        self.shapes_under(&element.children, &inner)
    }

    fn one_shape(&mut self, element: &Element, around: &Around) -> Expr {
        let tag = element.tag.as_str();
        let (base, own): (TokenStream, &[&str]) = match tag {
            "path" => {
                let Some(d) = attribute(&element.attributes, "d") else {
                    return syn::parse_quote!(paint::path(""));
                };
                let d = self.lent_text(&d.value);
                (quote!(paint::path(#d)), &["d"])
            }
            "circle" => {
                let x = self.coordinate(element, "cx");
                let y = self.coordinate(element, "cy");
                let radius = self.coordinate(element, "r");
                (quote!(paint::circle(#x, #y, #radius)), &["cx", "cy", "r"])
            }
            "ellipse" => {
                let x = self.coordinate(element, "cx");
                let y = self.coordinate(element, "cy");
                let across = self.coordinate(element, "rx");
                let down = self.coordinate(element, "ry");
                (
                    quote!(paint::ellipse(#x, #y, #across, #down)),
                    &["cx", "cy", "rx", "ry"],
                )
            }
            "line" => {
                let x1 = self.coordinate(element, "x1");
                let y1 = self.coordinate(element, "y1");
                let x2 = self.coordinate(element, "x2");
                let y2 = self.coordinate(element, "y2");
                (
                    quote!(paint::line((#x1, #y1), (#x2, #y2))),
                    &["x1", "y1", "x2", "y2"],
                )
            }
            "rect" => {
                let x = self.coordinate(element, "x");
                let y = self.coordinate(element, "y");
                let width = self.coordinate(element, "width");
                let height = self.coordinate(element, "height");
                let radius = self.coordinate(element, "rx");
                (
                    quote!(paint::rect(#x, #y, #width, #height, #radius)),
                    &["x", "y", "width", "height", "rx", "ry"],
                )
            }
            "polyline" | "polygon" => {
                let Some(points) = attribute(&element.attributes, "points") else {
                    return self.stopped("a line without points");
                };
                let points = self.lent_text(&points.value);
                (quote!(paint::points(#tag, #points)), &["points"])
            }
            other => return self.stopped(format!("shape: {other}")),
        };
        let mut said = around.clone();
        self.shape_attributes(element, &mut said, own);
        let Around { looks, steps } = said;
        let look = match looks.is_empty() {
            true => TokenStream::new(),
            false => {
                let look = self.joined_looks(looks);
                quote!(.look(#look))
            }
        };
        self.parsed(quote!(#base #look #(#steps)*))
    }

    /// A text the callee only reads: `&str`.
    fn lent_text(&mut self, value: &Value) -> Expr {
        let expr = match value {
            Value::Text(text) => match (text.as_static(), text.as_lone_value()) {
                (Some(whole), _) => return syn::parse_quote!(#whole),
                (None, Some(expr)) => expr.clone(),
                (None, None) => {
                    let written = self.format_text(text);
                    return syn::parse_quote!(&#written);
                }
            },
            Value::Expr(expr) => expr.clone(),
            Value::Choice { .. } => return self.stopped("a drawn line under a condition"),
        };
        let is_lent = self
            .type_of(&expr)
            .is_some_and(|kind| self.types.is_borrowed_text(kind) || self.types.is_reference(kind));
        let written = self.receiver(&expr);
        match is_lent {
            true => written,
            false => syn::parse_quote!(&#written),
        }
    }

    fn shape_attributes(&mut self, element: &Element, said: &mut Around, own: &[&str]) {
        for Attribute { name, value } in &element.attributes {
            let name = name.as_str();
            if own.contains(&name) {
                continue;
            }
            match name {
                "key" | "aria-hidden" => {}
                "class" | "style" => {
                    let look = match (name, value) {
                        ("style", Value::Text(text)) => self.text_look(text, STYLE),
                        ("class", Value::Text(text)) => {
                            let role = Role {
                                is_class: true,
                                ..Role::default()
                            };
                            self.text_look(text, role)
                        }
                        (_, Value::Expr(expr)) => self.look_value(expr),
                        _ => self.stopped("a look under a condition in a drawing"),
                    };
                    said.looks.push(look);
                }
                _ if is_nothing(name, value) => {
                    said.steps.push(quote!(.attribute(#name, "none")));
                }
                _ if PAINTED.contains(&name) => {
                    self.paint_with(name, value, said, true);
                }
                _ if SPOKEN.contains(&name) => {
                    let value = self.spoken(value);
                    said.steps.push(quote!(.attribute(#name, #value)));
                }
                _ if name.starts_with("data-ndekoui-") || name == "onmounted" => {
                    let ties = self.ties_of(value);
                    let is_presence = ties.found.iter().all(|tie| {
                        self.types
                            .is_named(tie.kind, "ndekoui_dioxus::motion::presence::Presence")
                    });
                    if !is_presence {
                        self.stop(format!("mark on a shape: {name}"));
                    }
                }
                _ if name.starts_with("data-") => {
                    let is_read = self.rules.read_data.contains(&name["data-".len()..]);
                    if is_read {
                        self.stop(format!("data on a shape: {name}"));
                    }
                }
                _ => self.stop(format!("attribute: {name} on {}", element.tag)),
            }
        }
    }

    /// Anything that can be written: `impl Display`.
    fn spoken(&mut self, value: &Value) -> Expr {
        match value {
            Value::Text(text) => match (text.as_static(), text.as_lone_value()) {
                (Some(whole), _) => syn::parse_quote!(#whole),
                (None, Some(expr)) => {
                    let expr = expr.clone();
                    self.expr(&expr)
                }
                (None, None) => self.format_text(text),
            },
            Value::Expr(expr) => self.expr(expr),
            Value::Choice { .. } => self.stopped("an attribute under a condition in a drawing"),
        }
    }

    /// `CheckIcon { class: "size-4", stroke_width: 2.5 }`.
    pub(super) fn icon(&mut self, component: &Component) -> Expr {
        let path = &component.path;
        let mut chain = Chain::new(quote!(#path::new()));
        for attribute in &component.attributes {
            self.icon_attribute(&mut chain, attribute);
        }
        self.finished(chain, Target::Made)
    }

    fn icon_attribute(&mut self, chain: &mut Chain, attribute: &Attribute) {
        let value = &attribute.value;
        match attribute.name.as_str() {
            "stroke_width" | "stroke-width" => {
                let width = self.icon_number(value);
                chain.steps.push(quote!(.stroke_width(#width)));
            }
            "size" => {
                let size = self.icon_number(value);
                chain.steps.push(quote!(.size(px(#size))));
            }
            "fill" => {
                let is_ink = match value {
                    Value::Text(text) => text.as_static().as_deref() == Some("currentColor"),
                    _ => false,
                };
                match is_ink {
                    true => chain.steps.push(quote!(.filled())),
                    false => self.stop("an icon with a fill of its own"),
                }
            }
            "aria-hidden" => {}
            _ => self.attribute(chain, Target::Made, "icon", attribute),
        }
    }

    fn icon_number(&mut self, value: &Value) -> Expr {
        let Value::Expr(expr) = value else {
            return self.stopped("an icon measured by a text");
        };
        let is_literal = matches!(expr, Expr::Lit(_));
        let written = self.expr(expr);
        if is_literal {
            return written;
        }
        syn::parse_quote!(#written as f32)
    }

    /// `(item.icon)(IconProps { class, .. })` and `icon(IconProps::default())`.
    pub(super) fn icon_call(&mut self, call: &ExprCall) -> Option<Expr> {
        let [given] = call.args.iter().collect::<Vec<_>>()[..] else {
            return None;
        };
        let kind = self.type_of(&call.func)?;
        let Kind::Func(inputs, _) = self.types.bare_node(kind) else {
            return None;
        };
        let first = inputs.first().copied()?;
        let takes_icon = self.types.is_named(first, "IconProps") || {
            let name = self.types.describe(first);
            name.ends_with("IconProps")
        };
        if !takes_icon {
            return None;
        }
        let icon = self.receiver(&call.func);
        let mut chain = Chain::new(quote!(#icon.draw()));
        let named = match given {
            Expr::Path(path) => self.icon_props.get(&super::text_of(path)).cloned(),
            Expr::Struct(made) => Some(made.clone()),
            _ => None,
        };
        match (given, &named) {
            (_, Some(made)) => {
                for field in &made.fields {
                    let name = super::text_of(&field.member);
                    let value = icon_field(&field.expr);
                    self.icon_attribute(&mut chain, &Attribute { name, value });
                }
            }
            (Expr::Call(_), None) => {}
            (Expr::MethodCall(built), None) if is_icon_builder(built) => {
                for (name, value) in builder_fields(built) {
                    self.icon_attribute(&mut chain, &Attribute { name, value });
                }
            }
            (other, None) => {
                return Some(self.stopped(format!("an icon given {}", excerpt(other))));
            }
        }
        let drawn = self.finished(chain, Target::Made);
        Some(super::markup::into_any(&drawn))
    }
}

/// `fill: "none"`
fn is_nothing(name: &str, value: &Value) -> bool {
    let is_color = matches!(name, "fill" | "stroke");
    let is_none = matches!(value, Value::Text(text) if text.as_static().as_deref() == Some("none"));
    is_color && is_none
}

/// `IconProps::builder()..build()`
fn is_icon_builder(built: &syn::ExprMethodCall) -> bool {
    let mut first = &*built.receiver;
    while let Expr::MethodCall(call) = first {
        first = &call.receiver;
    }
    let Expr::Call(call) = first else {
        return false;
    };
    let start = super::text_of(&call.func).replace(' ', "");
    let is_start = start == "IconProps::builder";
    is_start && built.method == "build"
}

fn builder_fields(built: &syn::ExprMethodCall) -> Vec<(String, Value)> {
    let mut fields = Vec::new();
    let mut step = &*built.receiver;
    while let Expr::MethodCall(call) = step {
        if let Some(value) = call.args.first() {
            fields.push((call.method.to_string(), icon_field(value)));
        }
        step = &call.receiver;
    }
    fields.reverse();
    fields
}

/// `Some("size-4".to_string())` as `"size-4"`.
fn icon_field(expr: &Expr) -> Value {
    if let Expr::Call(call) = expr
        && super::text_of(&call.func) == "Some"
        && let Some(inner) = call.args.first()
    {
        return icon_field(inner);
    }
    if let Expr::Lit(literal) = expr
        && let syn::Lit::Str(text) = &literal.lit
    {
        let parts = vec![Part::Raw(text.value())];
        return Value::Text(Text { parts });
    }
    Value::Expr(expr.clone())
}
