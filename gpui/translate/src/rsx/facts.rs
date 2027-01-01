//! What reading one file taught: the type of each expression, the parsed `rsx!` bodies and
//! `format!` texts, and the function behind each call.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Expr, Token};

use super::index::Function;
use super::markup::{self, Node, Part, Text};
use super::types::Type;

pub type Key = String;

pub fn key_of(node: &impl ToTokens) -> Key {
    format!("{:?}", node.span())
}

/// A `format!`, with its placeholders replaced by the values they show.
pub struct Format {
    pub text: Text,
}

#[derive(Default)]
pub struct Facts {
    pub types: HashMap<Key, Type>,
    pub bindings: HashMap<Key, Type>,
    pub markups: HashMap<Key, Rc<Vec<Node>>>,
    pub formats: HashMap<Key, Option<Rc<Format>>>,
    pub callees: HashMap<Key, Rc<Function>>,
    /// The constants behind the paths, by id.
    pub constants: HashMap<Key, Rc<str>>,
    pub locals: HashSet<Key>,
    /// Values that hold a look as a function, where the text itself was read.
    pub called: HashSet<Key>,
    /// The function each `rsx!` component names.
    pub components: HashMap<Key, Rc<Function>>,
    /// The `rsx!` bodies the running function gives back.
    pub exits: HashSet<Key>,
    /// What else it gives back, one element where a list is wanted.
    pub single_exits: HashSet<Key>,
    pub gives_many: bool,
    pub gives_shapes: bool,
    /// The body gives one element, whose type can stay what it is.
    pub is_plain_exit: bool,
    pub problems: Vec<String>,
}

impl Facts {
    pub fn type_of(&self, expr: &Expr) -> Option<Type> {
        self.types.get(&key_of(expr)).copied()
    }

    pub fn markup_of(&mut self, invoked: &syn::Macro) -> Rc<Vec<Node>> {
        let key = key_of(invoked);
        if let Some(known) = self.markups.get(&key) {
            return known.clone();
        }
        let read = match markup::read(invoked.tokens.clone()) {
            Ok(read) => read,
            Err(error) => {
                self.problems.push(format!("rsx body not read: {error}"));
                Vec::new()
            }
        };
        let read = Rc::new(read);
        self.markups.insert(key, read.clone());
        read
    }

    /// `None` when the placeholders use what the translator does not follow, a width by name say.
    pub fn format_of(&mut self, invoked: &syn::Macro) -> Option<Rc<Format>> {
        let key = key_of(invoked);
        if let Some(known) = self.formats.get(&key) {
            return known.clone();
        }
        let read = read_format(invoked).map(Rc::new);
        self.formats.insert(key, read.clone());
        read
    }
}

fn read_format(invoked: &syn::Macro) -> Option<Format> {
    let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
    let arguments = invoked.parse_body_with(parser).ok()?;
    let mut arguments = arguments.into_iter();
    let first = arguments.next()?;
    let Expr::Lit(first) = first else {
        return None;
    };
    let syn::Lit::Str(literal) = first.lit else {
        return None;
    };
    let mut positional = Vec::new();
    let mut named = Vec::new();
    for argument in arguments {
        match argument {
            Expr::Assign(named_argument) => {
                let name = named_argument.left.to_token_stream().to_string();
                named.push((name, *named_argument.right));
            }
            other => positional.push(other),
        }
    }
    let mut next = 0;
    let mut parts = Vec::new();
    for piece in pieces_of(&literal.value())? {
        let Piece::Hole { name, format } = piece else {
            let Piece::Raw(raw) = piece else {
                return None;
            };
            parts.push(Part::Raw(raw));
            continue;
        };
        let expr = if name.is_empty() {
            let value = positional.get(next)?.clone();
            next += 1;
            value
        } else if let Ok(position) = name.parse::<usize>() {
            positional.get(position)?.clone()
        } else if let Some((_, value)) = named.iter().find(|(known, _)| *known == name) {
            value.clone()
        } else {
            syn::parse_str(&name).ok()?
        };
        parts.push(Part::Value { expr, format });
    }
    Some(Format {
        text: Text { parts },
    })
}

enum Piece {
    Raw(String),
    Hole { name: String, format: String },
}

fn pieces_of(text: &str) -> Option<Vec<Piece>> {
    let mut pieces = Vec::new();
    let mut raw = String::new();
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        let is_doubled = letters.peek() == Some(&letter);
        match letter {
            '{' | '}' if is_doubled => {
                letters.next();
                raw.push(letter);
            }
            '{' => {
                if !raw.is_empty() {
                    pieces.push(Piece::Raw(std::mem::take(&mut raw)));
                }
                let mut hole = String::new();
                loop {
                    let next = letters.next()?;
                    if next == '}' {
                        break;
                    }
                    hole.push(next);
                }
                let (name, format) = match hole.split_once(':') {
                    Some((name, format)) => (name, format),
                    None => (hole.as_str(), ""),
                };
                pieces.push(Piece::Hole {
                    name: name.trim().to_string(),
                    format: format.to_string(),
                });
            }
            '}' => return None,
            other => raw.push(other),
        }
    }
    if !raw.is_empty() {
        pieces.push(Piece::Raw(raw));
    }
    Some(pieces)
}
