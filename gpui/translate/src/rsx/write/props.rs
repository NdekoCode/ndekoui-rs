//! What a component takes: the same reading serves its struct and every use of it.

use super::super::index::{Function, Property};
use super::super::types::{Node, TextKind, Type, Types};

#[derive(Clone, Debug)]
pub enum Shape {
    Children,
    /// Drawn again later: the component takes a way to draw it.
    Kept,
    /// A class or a style.
    Look,
    Handler {
        input: Type,
        output: Type,
    },
    Drawn,
    /// `String`: the builder takes `impl Into<String>`.
    Words,
    /// `#[props(into)]`
    Into,
    Plain,
}

#[derive(Clone, Debug)]
pub struct Prop {
    pub name: String,
    pub shape: Shape,
    /// `Option<..>` in the source, given bare.
    pub is_optional: bool,
    pub is_option_given: bool,
    /// `ReadSignal<T>`: the caller gives a plain value, which a signal inside follows.
    pub is_followed: bool,
    pub kind: Type,
    pub inner: Type,
}

impl Prop {
    pub fn of(property: &Property, types: &Types) -> Self {
        let kind = property.kind;
        let option = types.argument(kind, "Option");
        let shown = super::text_of(&property.written);
        // `lane: LaneId`, a name for an option: the caller gives the option.
        let is_behind_name = !shown.contains("Option <");
        let is_option_given = option.is_some() && (property.is_explicit_option || is_behind_name);
        let is_optional = option.is_some() && !is_option_given;
        let inner = match (is_option_given, option) {
            (false, Some(inner)) => inner,
            _ => kind,
        };
        let shape = shape_of(property, inner, types);
        let name = match shape {
            Shape::Look => super::names::look_name(&property.name),
            Shape::Kept if property.name == "children" => "content".to_string(),
            _ => property.name.clone(),
        };
        let written = super::text_of(&property.written);
        let is_followed = ["ReadSignal <", "ReadOnlySignal <"]
            .iter()
            .any(|start| written.starts_with(start));
        Self {
            is_followed,
            name,
            shape,
            is_optional,
            is_option_given,
            kind,
            inner,
        }
    }

    pub fn is_children(&self) -> bool {
        matches!(self.shape, Shape::Children)
    }

    /// Whether the component cannot be made without it: it has no value that means nothing.
    pub fn is_required(&self, property: &Property, types: &Types) -> bool {
        let has_fallback = property.has_default || self.is_optional || self.is_option_given;
        if has_fallback {
            return false;
        }
        match &self.shape {
            Shape::Children | Shape::Kept | Shape::Look | Shape::Drawn | Shape::Words => false,
            Shape::Handler { output, .. } => !is_unit(types, *output),
            Shape::Into | Shape::Plain => !has_plain_zero(types, self.kind),
        }
    }
}

pub fn is_unit(types: &Types, kind: Type) -> bool {
    match types.node(kind) {
        Node::Tuple(items) => items.is_empty(),
        Node::Open => true,
        _ => false,
    }
}

/// `false`, `0`, an empty text or an empty list.
fn has_plain_zero(types: &Types, kind: Type) -> bool {
    match types.node(kind) {
        Node::Text(..) => true,
        Node::Data(name, _) => {
            let is_empty_list = matches!(&**name, "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet");
            &**name == "bool" || is_plain_name(name) || is_empty_list
        }
        _ => false,
    }
}

fn shape_of(property: &Property, inner: Type, types: &Types) -> Shape {
    let is_kept = property.is_kept.get() && types.is_named(inner, "Element");
    if is_kept {
        return Shape::Kept;
    }
    let is_children = property.name == "children" && types.is_named(inner, "Element");
    if is_children {
        return Shape::Children;
    }
    if let Node::Text(kind, leaf) = types.node(inner) {
        if types.role(*leaf).is_look() {
            return Shape::Look;
        }
        if *kind == TextKind::Owned {
            return Shape::Words;
        }
        return Shape::Plain;
    }
    match types.node(inner) {
        Node::Data(name, items) if &**name == "Callback" && items.len() == 2 => {
            return Shape::Handler {
                input: items[0],
                output: items[1],
            };
        }
        Node::Data(name, _) if &**name == "Element" => return Shape::Drawn,
        _ => {}
    }
    if property.is_into {
        return Shape::Into;
    }
    Shape::Plain
}

/// The numbers.
pub fn is_plain_name(name: &str) -> bool {
    matches!(
        name,
        "usize"
            | "isize"
            | "f64"
            | "f32"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
    )
}

pub fn raw_name(name: &str) -> syn::Ident {
    let is_word = syn::parse_str::<syn::Ident>(name).is_err();
    match is_word {
        true => quote::format_ident!("r#{}", name.trim_start_matches("r#")),
        false => quote::format_ident!("{}", name),
    }
}
