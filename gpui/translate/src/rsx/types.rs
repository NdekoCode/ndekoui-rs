//! The types the translator knows, just precise enough to tell a class string from a text, an
//! element from a value and a callback from a number.
//!
//! Every string type holds a leaf. Leaves that meet are joined, so once one of them reaches a
//! `class:` attribute, everything that feeds it is known to be a class.

use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Type(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Leaf(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKind {
    /// A `&'static str` held by a field or a constant: a look there is a function.
    Given,
    Static,
    Borrowed,
    Owned,
}

#[derive(Clone, Debug)]
pub enum Node {
    Open,
    Link(Type),
    Text(TextKind, Leaf),
    Ref(Type),
    Tuple(Vec<Type>),
    Func(Vec<Type>, Type),
    Generic(Rc<str>),
    Data(Rc<str>, Vec<Type>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Role {
    pub is_class: bool,
    pub is_style: bool,
    pub is_text: bool,
}

impl Role {
    pub fn is_look(self) -> bool {
        self.is_class || self.is_style
    }
}

struct LeafState {
    parent: Leaf,
    role: Role,
}

/// The words of a `format!` follow the role of its result: the ones that stand for whole classes,
/// and the ones that stand for whole declarations.
struct Mix {
    result: Leaf,
    words: Vec<Leaf>,
    declarations: Vec<Leaf>,
}

#[derive(Default)]
pub struct Types {
    nodes: Vec<Node>,
    leaves: Vec<LeafState>,
    mixes: Vec<Mix>,
}

const LISTS: &[&str] = &["Vec", "VecDeque", "Collected"];

pub fn is_list(name: &str) -> bool {
    LISTS.contains(&name)
}

impl Types {
    pub fn add(&mut self, node: Node) -> Type {
        let index = self.nodes.len() as u32;
        self.nodes.push(node);
        Type(index)
    }

    /// A value that has another type here than in the source.
    pub fn becomes(&mut self, kind: Type, name: &str) {
        let made = self.plain(name);
        self.nodes[kind.0 as usize] = Node::Link(made);
    }

    pub fn open(&mut self) -> Type {
        self.add(Node::Open)
    }

    pub fn data(&mut self, name: &str, arguments: Vec<Type>) -> Type {
        self.add(Node::Data(Rc::from(name), arguments))
    }

    pub fn plain(&mut self, name: &str) -> Type {
        self.data(name, Vec::new())
    }

    pub fn unit(&mut self) -> Type {
        self.add(Node::Tuple(Vec::new()))
    }

    pub fn leaf(&mut self) -> Leaf {
        let leaf = Leaf(self.leaves.len() as u32);
        self.leaves.push(LeafState {
            parent: leaf,
            role: Role::default(),
        });
        leaf
    }

    pub fn text(&mut self, kind: TextKind) -> Type {
        let leaf = self.leaf();
        self.add(Node::Text(kind, leaf))
    }

    pub fn text_of(&mut self, kind: TextKind, leaf: Leaf) -> Type {
        self.add(Node::Text(kind, leaf))
    }

    pub fn find(&self, start: Type) -> Type {
        let mut current = start;
        while let Node::Link(next) = &self.nodes[current.0 as usize] {
            current = *next;
        }
        current
    }

    pub fn node(&self, of: Type) -> &Node {
        let found = self.find(of);
        &self.nodes[found.0 as usize]
    }

    /// The type behind its references and its smart pointers.
    pub fn bare(&self, of: Type) -> Type {
        let mut current = self.find(of);
        loop {
            let next = match self.node(current) {
                Node::Ref(inner) => *inner,
                Node::Data(name, arguments) if is_pointer(name) => match arguments.first() {
                    Some(inner) => *inner,
                    None => return current,
                },
                _ => return current,
            };
            current = self.find(next);
        }
    }

    pub fn bare_node(&self, of: Type) -> &Node {
        self.node(self.bare(of))
    }

    pub fn is_open(&self, of: Type) -> bool {
        matches!(self.bare_node(of), Node::Open | Node::Generic(_))
    }

    pub fn is_named(&self, of: Type, name: &str) -> bool {
        match self.bare_node(of) {
            Node::Data(found, _) => &**found == name,
            _ => false,
        }
    }

    pub fn argument(&self, of: Type, name: &str) -> Option<Type> {
        match self.bare_node(of) {
            Node::Data(found, arguments) if &**found == name => arguments.first().copied(),
            _ => None,
        }
    }

    pub fn text_kind(&self, of: Type) -> Option<TextKind> {
        match self.bare_node(of) {
            Node::Text(kind, _) => Some(*kind),
            _ => None,
        }
    }

    /// A `&str`, whatever its lifetime.
    pub fn is_borrowed_text(&self, of: Type) -> bool {
        let is_plain = matches!(self.node(of), Node::Text(..));
        let is_owned = self.text_kind(of) == Some(TextKind::Owned);
        is_plain && !is_owned
    }

    pub fn is_reference(&self, of: Type) -> bool {
        matches!(self.node(of), Node::Ref(_))
    }

    pub fn leaf_of(&self, of: Type) -> Option<Leaf> {
        match self.bare_node(of) {
            Node::Text(_, leaf) => Some(*leaf),
            _ => None,
        }
    }

    fn root(&self, leaf: Leaf) -> Leaf {
        let mut current = leaf;
        loop {
            let parent = self.leaves[current.0 as usize].parent;
            if parent == current {
                return current;
            }
            current = parent;
        }
    }

    pub fn join(&mut self, first: Leaf, second: Leaf) {
        let first = self.root(first);
        let second = self.root(second);
        if first == second {
            return;
        }
        let added = self.leaves[second.0 as usize].role;
        self.leaves[second.0 as usize].parent = first;
        self.give(first, added);
    }

    pub fn give(&mut self, leaf: Leaf, role: Role) {
        let root = self.root(leaf);
        let held = &mut self.leaves[root.0 as usize].role;
        held.is_class |= role.is_class;
        held.is_style |= role.is_style;
        held.is_text |= role.is_text;
    }

    pub fn role(&self, leaf: Leaf) -> Role {
        let root = self.root(leaf);
        self.leaves[root.0 as usize].role
    }

    pub fn role_of(&self, of: Type) -> Role {
        match self.leaf_of(of) {
            Some(leaf) => self.role(leaf),
            None => Role::default(),
        }
    }

    pub fn mix(&mut self, result: Leaf, words: Vec<Leaf>, declarations: Vec<Leaf>) {
        self.mixes.push(Mix {
            result,
            words,
            declarations,
        });
    }

    /// Gives the words of each `format!` the role of its result, until nothing changes.
    pub fn settle(&mut self) {
        self.settle_from(0);
    }

    pub fn settle_from(&mut self, start: usize) {
        loop {
            let mut has_changed = false;
            for index in start..self.mixes.len() {
                let role = self.role(self.mixes[index].result);
                let mut parts = Vec::new();
                if role.is_class {
                    parts.extend(self.mixes[index].words.iter().copied());
                }
                if role.is_style {
                    parts.extend(self.mixes[index].declarations.iter().copied());
                }
                for part in parts {
                    let known = self.role(part);
                    let has_class = known.is_class || !role.is_class;
                    let has_style = known.is_style || !role.is_style;
                    if has_class && has_style {
                        continue;
                    }
                    has_changed = true;
                    let given = Role {
                        is_text: false,
                        ..role
                    };
                    self.give(part, given);
                }
            }
            if !has_changed {
                return;
            }
        }
    }

    pub fn unify(&mut self, first: Type, second: Type) {
        self.unify_within(first, second, 0);
    }

    fn unify_within(&mut self, first: Type, second: Type, depth: usize) {
        let first = self.find(first);
        let second = self.find(second);
        let is_too_deep = depth > 24;
        if first == second || is_too_deep {
            return;
        }
        let nodes = (self.node(first).clone(), self.node(second).clone());
        let next = depth + 1;
        match nodes {
            (Node::Open, _) => self.link(first, second),
            (_, Node::Open) => self.link(second, first),
            (Node::Text(_, one), Node::Text(_, other)) => self.join(one, other),
            (Node::Ref(one), Node::Ref(other)) => self.unify_within(one, other, next),
            (Node::Ref(one), _) => self.unify_within(one, second, next),
            (_, Node::Ref(other)) => self.unify_within(first, other, next),
            (Node::Tuple(one), Node::Tuple(other)) => self.unify_all(&one, &other, next),
            (Node::Func(inputs, output), Node::Func(others, other)) => {
                self.unify_all(&inputs, &others, next);
                self.unify_within(output, other, next);
            }
            (Node::Data(name, one), Node::Data(other_name, other)) => {
                let is_same = name == other_name;
                let are_lists = is_list(&name) && is_list(&other_name);
                if is_same || are_lists {
                    self.unify_all(&one, &other, next);
                }
            }
            _ => {}
        }
    }

    fn unify_all(&mut self, first: &[Type], second: &[Type], depth: usize) {
        for (one, other) in first.iter().zip(second) {
            self.unify_within(*one, *other, depth);
        }
    }

    fn link(&mut self, open: Type, to: Type) {
        self.nodes[open.0 as usize] = Node::Link(to);
    }

    /// A copy of a signature's type where each generic name stands for the given type.
    pub fn instantiate(&mut self, of: Type, names: &[(Rc<str>, Type)]) -> Type {
        if names.is_empty() {
            return of;
        }
        let node = self.node(of).clone();
        match node {
            Node::Generic(name) => {
                let known = names.iter().find(|(known, _)| *known == name);
                match known {
                    Some((_, given)) => *given,
                    None => of,
                }
            }
            Node::Ref(inner) => {
                let copied = self.instantiate(inner, names);
                self.add(Node::Ref(copied))
            }
            Node::Tuple(items) => {
                let copied = self.instantiate_all(&items, names);
                self.add(Node::Tuple(copied))
            }
            Node::Func(inputs, output) => {
                let inputs = self.instantiate_all(&inputs, names);
                let output = self.instantiate(output, names);
                self.add(Node::Func(inputs, output))
            }
            Node::Data(name, items) => {
                if items.is_empty() {
                    return of;
                }
                let copied = self.instantiate_all(&items, names);
                self.add(Node::Data(name, copied))
            }
            Node::Open | Node::Link(_) | Node::Text(..) => of,
        }
    }

    fn instantiate_all(&mut self, items: &[Type], names: &[(Rc<str>, Type)]) -> Vec<Type> {
        let mut copied = Vec::with_capacity(items.len());
        for item in items {
            copied.push(self.instantiate(*item, names));
        }
        copied
    }

    pub fn describe(&self, of: Type) -> String {
        self.describe_within(of, 0)
    }

    fn describe_within(&self, of: Type, depth: usize) -> String {
        if depth > 5 {
            return "..".to_string();
        }
        let next = depth + 1;
        let list = |items: &[Type]| {
            let names: Vec<String> = items
                .iter()
                .map(|item| self.describe_within(*item, next))
                .collect();
            names.join(", ")
        };
        match self.node(of) {
            Node::Open | Node::Link(_) => "?".to_string(),
            Node::Text(TextKind::Static | TextKind::Given, _) => "&'static str".to_string(),
            Node::Text(TextKind::Borrowed, _) => "&str".to_string(),
            Node::Text(TextKind::Owned, _) => "String".to_string(),
            Node::Ref(inner) => format!("&{}", self.describe_within(*inner, next)),
            Node::Tuple(items) => format!("({})", list(items)),
            Node::Func(inputs, output) => {
                let output = self.describe_within(*output, next);
                format!("fn({}) -> {output}", list(inputs))
            }
            Node::Generic(name) => name.to_string(),
            Node::Data(name, items) => {
                let short = name.rsplit("::").next().unwrap_or(name);
                if items.is_empty() {
                    return short.to_string();
                }
                format!("{short}<{}>", list(items))
            }
        }
    }
}

pub fn is_pointer(name: &str) -> bool {
    matches!(name, "Rc" | "Arc" | "Box" | "Guard" | "LazyLock")
}
