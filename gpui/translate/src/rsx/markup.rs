//! What an `rsx!` body says, in the shape the writer needs.

use dioxus_rsx as rsx;
use dioxus_rsx::{AttributeName, AttributeValue, BodyNode, HotLiteral};
use syn::{Expr, Ident, Pat, Path};

#[allow(
    clippy::large_enum_variant,
    reason = "a tree read once, whose size does not matter"
)]
pub enum Node {
    Element(Element),
    Component(Component),
    Text(Text),
    Value(Expr),
    Loop(Loop),
    Choice(Choice),
}

pub struct Element {
    pub tag: String,
    pub attributes: Vec<Attribute>,
    pub spreads: Vec<Expr>,
    pub children: Vec<Node>,
}

pub struct Component {
    pub path: Path,
    pub attributes: Vec<Attribute>,
    pub spreads: Vec<Expr>,
    pub children: Vec<Node>,
}

#[derive(Clone)]
pub struct Attribute {
    /// As CSS and HTML write it: `aria-label`, `class`, `onclick`.
    pub name: String,
    pub value: Value,
}

#[derive(Clone)]
pub enum Value {
    Text(Text),
    Expr(Expr),
    Choice {
        condition: Expr,
        then: Box<Value>,
        otherwise: Option<Box<Value>>,
    },
}

#[derive(Clone)]
pub struct Text {
    pub parts: Vec<Part>,
}

#[allow(
    clippy::large_enum_variant,
    reason = "a tree read once, whose size does not matter"
)]
#[derive(Clone)]
pub enum Part {
    Raw(String),
    Value { expr: Expr, format: String },
}

impl Text {
    pub fn as_static(&self) -> Option<String> {
        let mut whole = String::new();
        for part in &self.parts {
            let Part::Raw(raw) = part else {
                return None;
            };
            whole.push_str(raw);
        }
        Some(whole)
    }

    /// The value of a text that holds nothing else.
    pub fn as_lone_value(&self) -> Option<&Expr> {
        let [Part::Value { expr, format }] = self.parts.as_slice() else {
            return None;
        };
        if format.is_empty() {
            return Some(expr);
        }
        None
    }
}

impl Value {
    /// The expression that gives the whole value.
    pub fn as_lone_value(&self) -> Option<&Expr> {
        match self {
            Self::Expr(expr) => Some(expr),
            Self::Text(text) => text.as_lone_value(),
            Self::Choice { .. } => None,
        }
    }
}

pub struct Loop {
    pub pattern: Pat,
    pub items: Expr,
    pub body: Vec<Node>,
}

pub struct Choice {
    pub condition: Expr,
    pub then: Vec<Node>,
    pub otherwise: Option<Vec<Node>>,
}

pub fn read(tokens: proc_macro2::TokenStream) -> syn::Result<Vec<Node>> {
    let body: rsx::CallBody = syn::parse2(tokens)?;
    nodes_of(&body.body.roots)
}

fn nodes_of(nodes: &[BodyNode]) -> syn::Result<Vec<Node>> {
    let mut read = Vec::with_capacity(nodes.len());
    for node in nodes {
        match node {
            BodyNode::Component(component) if component.name.is_ident("Fragment") => {
                read.extend(inside_fragment(component)?);
            }
            BodyNode::Element(element) => {
                let element = element_of(element)?;
                let is_column_hint = element.tag == "colgroup";
                if is_column_hint {
                    continue;
                }
                match has_no_box(&element) {
                    true => read.extend(keyed(element.children, element.attributes)),
                    false => read.push(Node::Element(element)),
                }
            }
            node => read.push(node_of(node)?),
        }
    }
    Ok(read)
}

/// `class: "contents"`: the children stand in the parent, the element draws nothing.
fn has_no_box(element: &Element) -> bool {
    let is_contents = element.attributes.iter().any(|attribute| {
        let Value::Text(text) = &attribute.value else {
            return false;
        };
        attribute.name == "class" && text.as_static().as_deref() == Some("contents")
    });
    let is_silent = element.attributes.iter().all(|attribute| {
        let name = attribute.name.as_str();
        matches!(name, "class" | "key" | "role") || name.starts_with("aria-")
    });
    is_contents && is_silent && element.spreads.is_empty()
}

/// `Fragment { key, .. }` is what it holds, each part with its key.
fn inside_fragment(component: &rsx::Component) -> syn::Result<Vec<Node>> {
    let given = attributes_of(&component.fields)?;
    let nodes = nodes_of(&component.children.roots)?;
    Ok(keyed(nodes, given))
}

/// Gives each node the key found in `given`, unless it has its own.
fn keyed(mut nodes: Vec<Node>, given: Vec<Attribute>) -> Vec<Node> {
    let key = given.into_iter().find(|attribute| attribute.name == "key");
    let Some(key) = key else {
        return nodes;
    };
    for node in &mut nodes {
        let attributes = match node {
            Node::Element(element) => &mut element.attributes,
            Node::Component(component) => &mut component.attributes,
            _ => continue,
        };
        let has_key = attributes.iter().any(|attribute| attribute.name == "key");
        if !has_key {
            attributes.insert(0, key.clone());
        }
    }
    nodes
}

fn node_of(node: &BodyNode) -> syn::Result<Node> {
    let node = match node {
        BodyNode::Element(element) => Node::Element(element_of(element)?),
        BodyNode::Component(component) => Node::Component(component_of(component)?),
        BodyNode::Text(text) => Node::Text(text_of(&text.input.formatted_input)),
        BodyNode::RawExpr(value) => Node::Value(inside_braces(value.expr.as_expr()?)),
        BodyNode::ForLoop(looped) => Node::Loop(Loop {
            pattern: looped.pat.clone(),
            items: (*looped.expr).clone(),
            body: nodes_of(&looped.body.roots)?,
        }),
        BodyNode::IfChain(chain) => Node::Choice(choice_of(chain)?),
    };
    Ok(node)
}

/// `{children}` is `children`.
fn inside_braces(value: Expr) -> Expr {
    let Expr::Block(block) = &value else {
        return value;
    };
    match block.block.stmts.as_slice() {
        [syn::Stmt::Expr(inner, None)] => inner.clone(),
        _ => value,
    }
}

fn choice_of(chain: &rsx::IfChain) -> syn::Result<Choice> {
    let otherwise = match (&chain.else_if_branch, &chain.else_branch) {
        (Some(next), _) => {
            let next = choice_of(next)?;
            Some(vec![Node::Choice(next)])
        }
        (None, Some(body)) => Some(nodes_of(&body.roots)?),
        (None, None) => None,
    };
    Ok(Choice {
        condition: (*chain.cond).clone(),
        then: nodes_of(&chain.then_branch.roots)?,
        otherwise,
    })
}

fn element_of(element: &rsx::Element) -> syn::Result<Element> {
    Ok(Element {
        tag: element.name.to_string(),
        attributes: attributes_of(&element.raw_attributes)?,
        spreads: element
            .spreads
            .iter()
            .map(|spread| spread.expr.clone())
            .collect(),
        children: nodes_of(&element.children)?,
    })
}

fn component_of(component: &rsx::Component) -> syn::Result<Component> {
    let mut path = component.name.clone();
    if let Some(generics) = &component.generics
        && let Some(last) = path.segments.last_mut()
    {
        last.arguments = syn::PathArguments::AngleBracketed(generics.clone());
    }
    Ok(Component {
        path,
        attributes: attributes_of(&component.fields)?,
        spreads: component
            .spreads
            .iter()
            .map(|spread| spread.expr.clone())
            .collect(),
        children: nodes_of(&component.children.roots)?,
    })
}

fn attributes_of(attributes: &[rsx::Attribute]) -> syn::Result<Vec<Attribute>> {
    let mut read = Vec::with_capacity(attributes.len());
    for attribute in attributes {
        read.push(Attribute {
            name: name_of(&attribute.name),
            value: value_of(&attribute.value)?,
        });
    }
    Ok(read)
}

fn name_of(name: &AttributeName) -> String {
    match name {
        AttributeName::BuiltIn(ident) => plain_name(ident),
        AttributeName::Custom(text) => text.value(),
        AttributeName::Spread(_) => "..".to_string(),
    }
}

pub fn plain_name(ident: &Ident) -> String {
    let name = ident.to_string();
    let name = name.strip_prefix("r#").unwrap_or(&name);
    let is_aria = name.starts_with("aria_");
    if is_aria {
        return name.replace('_', "-");
    }
    match name {
        "view_box" => "viewBox".to_string(),
        "preserve_aspect_ratio" => "preserveAspectRatio".to_string(),
        name => name.to_string(),
    }
}

fn value_of(value: &AttributeValue) -> syn::Result<Value> {
    let value = match value {
        AttributeValue::Shorthand(ident) => {
            let expr: Expr = syn::parse_quote!(#ident);
            Value::Expr(expr)
        }
        AttributeValue::AttrLiteral(HotLiteral::Fmted(text)) => {
            Value::Text(text_of(&text.formatted_input))
        }
        AttributeValue::AttrLiteral(literal) => Value::Expr(syn::parse_quote!(#literal)),
        AttributeValue::EventTokens(closure) => Value::Expr(closure.as_expr()?),
        AttributeValue::AttrExpr(expr) => Value::Expr(expr.as_expr()?),
        AttributeValue::IfExpr(choice) => {
            let otherwise = match &choice.else_value {
                Some(value) => Some(Box::new(value_of(value)?)),
                None => None,
            };
            Value::Choice {
                condition: (*choice.if_expr.cond).clone(),
                then: Box::new(value_of(&choice.then_value)?),
                otherwise,
            }
        }
    };
    Ok(value)
}

fn text_of(input: &rsx::IfmtInput) -> Text {
    let mut parts = Vec::with_capacity(input.segments.len());
    for segment in &input.segments {
        let part = match segment {
            rsx::Segment::Literal(raw) => Part::Raw(raw.clone()),
            rsx::Segment::Formatted(formatted) => {
                let expr = match &formatted.segment {
                    rsx::FormattedSegmentType::Expr(expr) => (**expr).clone(),
                    rsx::FormattedSegmentType::Ident(ident) => syn::parse_quote!(#ident),
                };
                Part::Value {
                    expr,
                    format: formatted.format_args.clone(),
                }
            }
        };
        parts.push(part);
    }
    Text { parts }
}
