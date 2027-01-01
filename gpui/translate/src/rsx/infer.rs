//! Follows the values of a file from where they are made to where they are used.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{BinOp, Block, Expr, ImplItem, Item, Lit, Pat, Stmt, Token, UnOp};

use super::facts::{Facts, key_of};
use super::index::{Definition, Entry, Function, Index, Scope, Shape, has_attribute, steps_of};
use super::markup::{Attribute, Component, Node as Markup, Part, Text, Value};
use super::types::{Leaf, Node, Role, TextKind, Type, Types};

#[derive(Default)]
pub struct Calls {
    pub edges: Vec<(Rc<Function>, Rc<Function>)>,
    pub kept: Vec<Kept>,
    pub marks: Vec<Marked>,
}

/// A drawn parameter of a function, used where it must be drawn again.
pub struct Kept {
    pub function: Rc<Function>,
    pub name: String,
    /// Only when this prop of another component is itself kept.
    pub when: Option<(Rc<Function>, String)>,
}

/// What a parameter received: a mark, or a parameter of the caller.
pub struct Marked {
    pub function: Rc<Function>,
    pub position: usize,
    pub is_mark: bool,
    pub from: Option<(Rc<Function>, String)>,
}

pub struct Reader<'a> {
    pub index: &'a Index,
    pub types: &'a mut Types,
    pub facts: &'a mut Facts,
    pub calls: &'a mut Calls,
    pub module: String,
    pub(super) scopes: Vec<HashMap<String, Type>>,
    results: Vec<Type>,
    generics: Scope,
    function: Option<Rc<Function>>,
    /// The props of components being given something drawn, from the outside in.
    given_to: Vec<(Rc<Function>, String)>,
    /// The function of the call being read.
    called: Option<String>,
    /// `let mark = session.mark();`
    mark_locals: HashSet<String>,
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
const TEXT: Role = Role {
    is_class: false,
    is_style: false,
    is_text: true,
};

/// The hooks of Dioxus itself.
const BUILT_IN_HOOKS: &[&str] = &[
    "use_signal",
    "use_hook",
    "use_memo",
    "use_effect",
    "use_callback",
    "use_drop",
    "use_context",
    "try_use_context",
    "use_context_provider",
];

/// What each generic name stands for.
type NamedTypes = Vec<(Rc<str>, Type)>;

impl<'a> Reader<'a> {
    pub fn new(
        index: &'a Index,
        types: &'a mut Types,
        facts: &'a mut Facts,
        calls: &'a mut Calls,
        module: &str,
    ) -> Self {
        Self {
            index,
            types,
            facts,
            calls,
            module: module.to_string(),
            scopes: vec![HashMap::new()],
            results: Vec::new(),
            generics: Scope::default(),
            function: None,
            given_to: Vec::new(),
            called: None,
            mark_locals: HashSet::new(),
        }
    }

    pub fn read_file(&mut self, file: &syn::File) {
        self.read_items(&file.items);
    }

    fn read_items(&mut self, items: &[Item]) {
        for item in items {
            match item {
                Item::Fn(item) => self.read_function(item),
                Item::Const(item) => {
                    let entry = self.index.resolve(&self.module, &[item.ident.to_string()]);
                    let made = self.expr(&item.expr, None);
                    if let Some(Entry::Value(kind, _)) = entry {
                        self.types.unify(kind, made);
                    }
                }
                Item::Static(item) => {
                    let entry = self.index.resolve(&self.module, &[item.ident.to_string()]);
                    let expected = match &entry {
                        Some(Entry::Value(kind, _)) => Some(*kind),
                        _ => None,
                    };
                    let made = self.expr(&item.expr, expected);
                    if let Some(kind) = expected {
                        self.types.unify(kind, made);
                    }
                }
                Item::Impl(item) => self.read_impl(item),
                Item::Mod(item) => {
                    let is_test = has_attribute(&item.attrs, "cfg");
                    if let (Some((_, items)), false) = (&item.content, is_test) {
                        let outer = self.module.clone();
                        self.module = format!("{outer}::{}", item.ident);
                        self.read_items(items);
                        self.module = outer;
                    }
                }
                _ => {}
            }
        }
    }

    fn read_function(&mut self, item: &syn::ItemFn) {
        let entry = self
            .index
            .resolve(&self.module, &[item.sig.ident.to_string()]);
        let Some(Entry::Function(function)) = entry else {
            return;
        };
        self.generics = Scope::default();
        self.generics.add(&item.sig.generics);
        self.read_body(&function, None, &item.sig, &item.block);
    }

    fn read_impl(&mut self, item: &syn::ItemImpl) {
        let mut scope = Scope::default();
        scope.add(&item.generics);
        let this = self
            .index
            .lower(&self.module, &item.self_ty, &scope, self.types);
        scope.this = Some(this);
        let Node::Data(id, _) = self.types.node(this).clone() else {
            return;
        };
        let Some(definition) = self.index.types.get(&id).cloned() else {
            return;
        };
        for inner in &item.items {
            match inner {
                ImplItem::Fn(method) => {
                    let name = method.sig.ident.to_string();
                    let function = definition.methods.borrow().get(&name).cloned();
                    let Some(function) = function else {
                        continue;
                    };
                    self.generics = scope.clone();
                    self.generics.add(&method.sig.generics);
                    self.read_body(&function, Some(this), &method.sig, &method.block);
                }
                ImplItem::Const(constant) => {
                    self.generics = scope.clone();
                    let made = self.expr(&constant.expr, None);
                    let name = constant.ident.to_string();
                    let known = definition.constants.borrow().get(&name).copied();
                    if let Some(kind) = known {
                        self.types.unify(kind, made);
                    }
                }
                _ => {}
            }
        }
    }

    fn read_body(
        &mut self,
        function: &Rc<Function>,
        this: Option<Type>,
        signature: &syn::Signature,
        block: &Block,
    ) {
        let outer = self.function.replace(function.clone());
        self.mark_locals.clear();
        self.scopes.push(HashMap::new());
        if let Some(this) = this {
            self.bind_name("self", this);
        }
        let mut position = 0;
        for input in &signature.inputs {
            let syn::FnArg::Typed(input) = input else {
                continue;
            };
            let property = &function.parameters[position];
            position += 1;
            self.bind(&input.pat, property.kind);
            if property.name == "class" && is_component_like(function) {
                self.mark(property.kind, CLASS);
            }
        }
        self.results.push(function.result);
        let made = self.block(block, Some(function.result));
        self.types.unify(function.result, made);
        self.results.pop();
        self.scopes.pop();
        self.function = outer;
    }

    fn mark(&mut self, of: Type, role: Role) {
        let bare = self.types.bare(of);
        let node = self.types.node(bare).clone();
        match node {
            Node::Text(_, leaf) => self.types.give(leaf, role),
            Node::Data(name, items) if &*name == "Option" => {
                if let Some(inner) = items.first() {
                    self.mark(*inner, role);
                }
            }
            Node::Open => {
                let kind = self.types.text(TextKind::Owned);
                self.types.unify(bare, kind);
                self.mark(kind, role);
            }
            _ => {}
        }
    }

    pub(super) fn mark_text(&mut self, of: Type) {
        let is_text = self.types.leaf_of(of).is_some();
        if is_text {
            self.mark(of, TEXT);
        }
    }

    pub(super) fn bind_name(&mut self, name: &str, kind: Type) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), kind);
        }
    }

    fn look_up(&self, name: &str) -> Option<Type> {
        for scope in self.scopes.iter().rev() {
            if let Some(kind) = scope.get(name) {
                return Some(*kind);
            }
        }
        None
    }

    fn definition_of(&self, kind: Type) -> Option<(Rc<Definition>, Vec<Type>)> {
        let Node::Data(id, arguments) = self.types.bare_node(kind) else {
            return None;
        };
        let definition = self.index.types.get(id)?;
        Some((definition.clone(), arguments.clone()))
    }

    fn named_generics(definition: &Definition, arguments: &[Type]) -> Vec<(Rc<str>, Type)> {
        let names = definition.generics.iter().cloned();
        names.zip(arguments.iter().copied()).collect()
    }

    pub fn field(&mut self, of: Type, name: &str) -> Option<Type> {
        let bare = self.types.bare(of);
        if let Node::Tuple(items) = self.types.node(bare).clone() {
            let position: usize = name.parse().ok()?;
            return items.get(position).copied();
        }
        let is_point = self.types.is_named(bare, "Point");
        if is_point {
            return Some(self.types.plain("f64"));
        }
        let (definition, arguments) = self.definition_of(bare)?;
        let found = {
            let shape = definition.shape.borrow();
            let Shape::Struct(fields) = &*shape else {
                return None;
            };
            let field = fields.iter().find(|(known, _)| known == name)?;
            field.1
        };
        let names = Self::named_generics(&definition, &arguments);
        Some(self.types.instantiate(found, &names))
    }

    fn variant_fields(&mut self, path: &syn::Path) -> Option<(Type, Vec<(String, Type)>)> {
        let steps = self.steps(path);
        if steps.len() >= 2 {
            let (variant, owner) = steps.split_last()?;
            let resolved = self.index.resolve(&self.module, owner);
            if let Some(Entry::Type(definition)) = resolved {
                let mut arguments = Vec::new();
                for _ in &definition.generics {
                    arguments.push(self.types.open());
                }
                let names = Self::named_generics(&definition, &arguments);
                let fields = {
                    let shape = definition.shape.borrow();
                    let Shape::Enum(variants) = &*shape else {
                        return None;
                    };
                    let found = variants.iter().find(|(known, _)| known == variant)?;
                    found.1.clone()
                };
                let mut own = Vec::new();
                for (name, kind) in fields {
                    own.push((name, self.types.instantiate(kind, &names)));
                }
                let whole = self.types.add(Node::Data(definition.id.clone(), arguments));
                return Some((whole, own));
            }
        }
        let resolved = self.index.resolve(&self.module, &steps);
        let definition = match resolved {
            Some(Entry::Type(definition)) => definition,
            _ => return None,
        };
        let mut arguments = Vec::new();
        for _ in &definition.generics {
            arguments.push(self.types.open());
        }
        let names = Self::named_generics(&definition, &arguments);
        let fields = {
            let shape = definition.shape.borrow();
            let Shape::Struct(fields) = &*shape else {
                return None;
            };
            fields.clone()
        };
        let mut own = Vec::new();
        for (name, kind) in fields {
            own.push((name, self.types.instantiate(kind, &names)));
        }
        let whole = self.types.add(Node::Data(definition.id.clone(), arguments));
        Some((whole, own))
    }

    /// The steps of a path, with `Self` spelled out.
    fn steps(&self, path: &syn::Path) -> Vec<String> {
        let mut steps = steps_of(path);
        if steps[0] != "Self" {
            return steps;
        }
        let Some(this) = self.generics.this else {
            return steps;
        };
        let Node::Data(id, _) = self.types.node(this) else {
            return steps;
        };
        steps[0] = id.rsplit("::").next().unwrap_or(id).to_string();
        steps
    }

    pub(super) fn bind(&mut self, pattern: &Pat, kind: Type) {
        self.facts.bindings.insert(key_of(pattern), kind);
        match pattern {
            Pat::Ident(pattern) => {
                if let Some((_, inner)) = &pattern.subpat {
                    self.bind(inner, kind);
                }
                let name = pattern.ident.to_string();
                self.facts.bindings.insert(key_of(&pattern.ident), kind);
                self.bind_name(name.trim_start_matches("r#"), kind);
            }
            Pat::Reference(pattern) => {
                let inner = match self.types.node(kind) {
                    Node::Ref(inner) => *inner,
                    _ => kind,
                };
                self.bind(&pattern.pat, inner);
            }
            Pat::Type(pattern) => {
                let written = self.lower(&pattern.ty);
                self.types.unify(written, kind);
                self.bind(&pattern.pat, written);
            }
            Pat::Paren(pattern) => self.bind(&pattern.pat, kind),
            Pat::Tuple(pattern) => {
                let items = match self.types.bare_node(kind).clone() {
                    Node::Tuple(items) => items,
                    _ => {
                        let items: Vec<Type> =
                            pattern.elems.iter().map(|_| self.types.open()).collect();
                        let whole = self.types.add(Node::Tuple(items.clone()));
                        self.types.unify(kind, whole);
                        items
                    }
                };
                for (inner, item) in pattern.elems.iter().zip(items) {
                    let item = self.behind(kind, item);
                    self.bind(inner, item);
                }
            }
            Pat::TupleStruct(pattern) => self.bind_tuple_struct(pattern, kind),
            Pat::Struct(pattern) => {
                let known = self.variant_fields(&pattern.path);
                let fields = match known {
                    Some((whole, fields)) => {
                        self.types.unify(whole, kind);
                        fields
                    }
                    None => Vec::new(),
                };
                for field in &pattern.fields {
                    let name = field.member.to_token_stream().to_string();
                    let name = name.trim_start_matches("r#");
                    let found = fields.iter().find(|(known, _)| known == name);
                    let found = match found {
                        Some((_, kind)) => *kind,
                        None => self.types.open(),
                    };
                    let found = self.behind(kind, found);
                    self.bind(&field.pat, found);
                }
            }
            Pat::Slice(pattern) => {
                let item = self.types.argument(kind, "Vec");
                let item = item.unwrap_or_else(|| self.types.open());
                for inner in &pattern.elems {
                    self.bind(inner, item);
                }
            }
            Pat::Or(pattern) => {
                for case in &pattern.cases {
                    self.bind(case, kind);
                }
            }
            _ => {}
        }
    }

    fn bind_tuple_struct(&mut self, pattern: &syn::PatTupleStruct, kind: Type) {
        let steps = self.steps(&pattern.path);
        let last = steps.last().cloned().unwrap_or_default();
        let wrapper = match last.as_str() {
            "Some" => Some(("Option", 0)),
            "Ok" => Some(("Result", 0)),
            "Err" => Some(("Result", 1)),
            _ => None,
        };
        if let Some((name, position)) = wrapper {
            let known = match self.types.bare_node(kind).clone() {
                Node::Data(found, items) if &*found == name => items.get(position).copied(),
                _ => None,
            };
            let inner = match known {
                Some(inner) => inner,
                None => {
                    let inner = self.types.open();
                    if name == "Option" {
                        let whole = self.types.data(name, vec![inner]);
                        self.types.unify(kind, whole);
                    }
                    inner
                }
            };
            let inner = self.behind(kind, inner);
            for pattern in &pattern.elems {
                self.bind(pattern, inner);
            }
            return;
        }
        let fields = match self.variant_fields(&pattern.path) {
            Some((whole, fields)) => {
                self.types.unify(whole, kind);
                fields
            }
            None => Vec::new(),
        };
        for (position, inner) in pattern.elems.iter().enumerate() {
            let field = match fields.get(position) {
                Some((_, kind)) => *kind,
                None => self.types.open(),
            };
            let field = self.behind(kind, field);
            self.bind(inner, field);
        }
    }

    fn lower(&mut self, written: &syn::Type) -> Type {
        self.index
            .lower(&self.module, written, &self.generics, self.types)
    }

    pub(super) fn block(&mut self, block: &Block, expected: Option<Type>) -> Type {
        self.scopes.push(HashMap::new());
        let mut last = None;
        let mut diverges = false;
        let count = block.stmts.len();
        for (position, statement) in block.stmts.iter().enumerate() {
            let is_last = position + 1 == count;
            match statement {
                Stmt::Local(local) => self.local(local),
                Stmt::Expr(expr, semicolon) => {
                    let is_value = is_last && semicolon.is_none();
                    let hint = match is_value {
                        true => expected,
                        false => None,
                    };
                    let kind = self.expr(expr, hint);
                    if is_value {
                        last = Some(kind);
                    }
                    diverges = is_leaving(expr);
                }
                Stmt::Macro(found) => {
                    let kind = self.invoked(&found.mac, expected);
                    let is_value = is_last && found.semi_token.is_none();
                    if is_value {
                        last = Some(kind);
                    }
                }
                Stmt::Item(_) => {}
            }
        }
        self.scopes.pop();
        match last {
            Some(kind) => kind,
            None if diverges => self.types.open(),
            None => self.types.unit(),
        }
    }

    fn local(&mut self, local: &syn::Local) {
        let written = match &local.pat {
            Pat::Type(pattern) => Some(self.lower(&pattern.ty)),
            _ => None,
        };
        let kind = match &local.init {
            Some(init) => {
                let made = self.expr(&init.expr, written);
                if let Some((_, otherwise)) = &init.diverge {
                    self.expr(otherwise, None);
                }
                made
            }
            None => self.types.open(),
        };
        self.bind(&local.pat, kind);
        if let (Pat::Ident(name), Some(init)) = (&local.pat, &local.init)
            && mark_call(&init.expr).is_some()
        {
            self.mark_locals.insert(name.ident.to_string());
        }
    }

    pub(super) fn expr(&mut self, expr: &Expr, expected: Option<Type>) -> Type {
        let kind = self.expr_kind(expr, expected);
        let key = key_of(expr);
        let read = self.read_text(kind, &key);
        self.facts.types.insert(key, read);
        read
    }

    fn read_text(&mut self, kind: Type, key: &str) -> Type {
        let bare = self.types.bare(kind);
        let Node::Text(TextKind::Given, leaf) = self.types.node(bare) else {
            return kind;
        };
        let leaf = *leaf;
        self.facts.called.insert(key.to_string());
        let read = self.types.text_of(TextKind::Static, leaf);
        match self.types.is_reference(kind) {
            true => self.types.add(Node::Ref(read)),
            false => read,
        }
    }

    /// What a pattern finds behind a reference is a reference.
    fn behind(&mut self, whole: Type, inner: Type) -> Type {
        let is_reference = self.types.is_reference(whole);
        let is_known = !matches!(self.types.node(inner), Node::Open | Node::Ref(_));
        if is_reference && is_known {
            return self.types.add(Node::Ref(inner));
        }
        inner
    }

    fn all(&mut self, exprs: &Punctuated<Expr, Token![,]>) -> Vec<Type> {
        let mut kinds = Vec::with_capacity(exprs.len());
        for expr in exprs {
            kinds.push(self.expr(expr, None));
        }
        kinds
    }

    fn expr_kind(&mut self, expr: &Expr, expected: Option<Type>) -> Type {
        match expr {
            Expr::Lit(literal) => self.literal(&literal.lit),
            Expr::Path(path) => {
                let kind = self.path(&path.path);
                let key = key_of(&path.path);
                let is_called = self.called.as_ref() == Some(&key);
                if let (false, Some(function)) = (is_called, self.facts.callees.get(&key)) {
                    function.is_handed_on.set(true);
                }
                kind
            }
            Expr::Paren(inner) => self.expr(&inner.expr, expected),
            Expr::Group(inner) => self.expr(&inner.expr, expected),
            Expr::Reference(inner) => {
                let kind = self.expr(&inner.expr, expected);
                let is_text = matches!(self.types.node(kind), Node::Text(..));
                if let (true, Some(leaf)) = (is_text, self.types.leaf_of(kind)) {
                    return self.types.text_of(TextKind::Borrowed, leaf);
                }
                self.types.add(Node::Ref(kind))
            }
            Expr::Unary(unary) => {
                let kind = self.expr(&unary.expr, None);
                match unary.op {
                    UnOp::Deref(_) => self.dereferenced(kind),
                    _ => self.types.bare(kind),
                }
            }
            Expr::Binary(binary) => self.binary(binary),
            Expr::Assign(assign) => {
                let left = self.expr(&assign.left, None);
                let right = self.expr(&assign.right, Some(left));
                self.types.unify(left, right);
                self.types.unit()
            }
            Expr::Block(block) => self.block(&block.block, expected),
            Expr::Unsafe(block) => self.block(&block.block, expected),
            Expr::Async(block) => {
                let result = self.types.open();
                self.results.push(result);
                let made = self.block(&block.block, None);
                self.results.pop();
                self.types.unify(result, made);
                self.types.data("Future", vec![result])
            }
            Expr::Await(waited) => {
                let kind = self.expr(&waited.base, None);
                match self.types.argument(kind, "Future") {
                    Some(inner) => inner,
                    None => self.types.open(),
                }
            }
            Expr::Try(tried) => {
                let kind = self.expr(&tried.expr, None);
                let inner = match self.types.bare_node(kind) {
                    Node::Data(_, items) => items.first().copied(),
                    _ => None,
                };
                inner.unwrap_or_else(|| self.types.open())
            }
            Expr::If(choice) => self.choice(choice, expected),
            Expr::Let(tested) => {
                let kind = self.expr(&tested.expr, None);
                self.bind(&tested.pat, kind);
                self.types.plain("bool")
            }
            Expr::Match(matched) => self.matched(matched, expected),
            Expr::Closure(closure) => self.closure(closure, expected),
            Expr::Tuple(tuple) => {
                let hints = match expected.map(|kind| self.types.bare_node(kind).clone()) {
                    Some(Node::Tuple(items)) => items,
                    _ => Vec::new(),
                };
                let mut items = Vec::new();
                for (position, item) in tuple.elems.iter().enumerate() {
                    let hint = hints.get(position).copied();
                    let kind = self.expr(item, hint);
                    items.push(kind);
                }
                self.types.add(Node::Tuple(items))
            }
            Expr::Array(array) => {
                let hint = expected.and_then(|kind| self.types.argument(kind, "Vec"));
                let item = self.types.open();
                for inner in &array.elems {
                    let kind = self.expr(inner, hint);
                    self.types.unify(item, kind);
                }
                self.types.data("Vec", vec![item])
            }
            Expr::Repeat(repeated) => {
                let item = self.expr(&repeated.expr, None);
                self.expr(&repeated.len, None);
                self.types.data("Vec", vec![item])
            }
            Expr::Index(indexed) => {
                let kind = self.expr(&indexed.expr, None);
                let position = self.expr(&indexed.index, None);
                self.indexed(kind, position)
            }
            Expr::Field(field) => {
                let kind = self.expr(&field.base, None);
                let name = field.member.to_token_stream().to_string();
                let found = self.field(kind, name.trim_start_matches("r#"));
                found.unwrap_or_else(|| self.types.open())
            }
            Expr::Struct(made) => self.made(made),
            Expr::Call(call) => self.call(call),
            Expr::MethodCall(call) => self.method_call(call),
            Expr::Macro(found) => self.invoked(&found.mac, expected),
            Expr::Range(range) => {
                let start = range.start.as_ref().map(|expr| self.expr(expr, None));
                let end = range.end.as_ref().map(|expr| self.expr(expr, None));
                let item = start.or(end);
                let item = item.unwrap_or_else(|| self.types.open());
                self.types.data("Range", vec![item])
            }
            Expr::Cast(cast) => {
                self.expr(&cast.expr, None);
                self.lower(&cast.ty)
            }
            Expr::Return(returned) => {
                let hint = self.results.last().copied();
                if let Some(inner) = &returned.expr {
                    let kind = self.expr(inner, hint);
                    if let Some(result) = hint {
                        self.types.unify(result, kind);
                    }
                }
                self.types.open()
            }
            Expr::ForLoop(looped) => {
                let items = self.expr(&looped.expr, None);
                let item = self.item_of(items);
                self.scopes.push(HashMap::new());
                self.bind(&looped.pat, item);
                self.block(&looped.body, None);
                self.scopes.pop();
                self.types.unit()
            }
            Expr::While(looped) => {
                self.scopes.push(HashMap::new());
                self.expr(&looped.cond, None);
                self.block(&looped.body, None);
                self.scopes.pop();
                self.types.unit()
            }
            Expr::Loop(looped) => {
                self.block(&looped.body, None);
                self.types.open()
            }
            Expr::Break(found) => {
                if let Some(inner) = &found.expr {
                    self.expr(inner, None);
                }
                self.types.open()
            }
            _ => self.types.open(),
        }
    }

    fn literal(&mut self, literal: &Lit) -> Type {
        match literal {
            Lit::Str(_) => self.types.text(TextKind::Static),
            Lit::Bool(_) => self.types.plain("bool"),
            Lit::Char(_) => self.types.plain("char"),
            Lit::Float(_) => self.types.plain("f64"),
            Lit::Int(literal) => match literal.suffix() {
                "" => self.types.plain("int"),
                suffix => self.types.plain(suffix),
            },
            _ => self.types.open(),
        }
    }

    fn dereferenced(&mut self, kind: Type) -> Type {
        let node = self.types.node(kind).clone();
        match node {
            Node::Ref(inner) => inner,
            Node::Data(name, items) if super::types::is_pointer(&name) && !items.is_empty() => {
                items[0]
            }
            _ => kind,
        }
    }

    fn indexed(&mut self, kind: Type, position: Type) -> Type {
        let is_range = self.types.is_named(position, "Range");
        if is_range {
            return self.types.bare(kind);
        }
        match self.types.bare_node(kind).clone() {
            Node::Data(name, items) => match (&*name, items.len()) {
                ("HashMap" | "BTreeMap", 2) => items[1],
                (_, 1) => items[0],
                _ => self.types.open(),
            },
            _ => self.types.open(),
        }
    }

    /// What a `for` over this value hands out.
    pub(super) fn item_of(&mut self, kind: Type) -> Type {
        let is_reference = matches!(self.types.node(kind), Node::Ref(_));
        let item = match self.types.bare_node(kind).clone() {
            Node::Data(name, items) => match (&*name, items.len()) {
                ("HashMap" | "BTreeMap", 2) => {
                    return self.types.add(Node::Tuple(items));
                }
                ("Iterator" | "Range" | "Option", 1) => return items[0],
                (_, 1) => items[0],
                _ => return self.types.open(),
            },
            _ => return self.types.open(),
        };
        if is_reference {
            return self.types.add(Node::Ref(item));
        }
        item
    }

    fn binary(&mut self, binary: &syn::ExprBinary) -> Type {
        let left = self.expr(&binary.left, None);
        let right = self.expr(&binary.right, Some(left));
        let is_comparison = matches!(
            binary.op,
            BinOp::Eq(_) | BinOp::Ne(_) | BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_)
        );
        if is_comparison {
            self.mark_text(left);
            self.mark_text(right);
            return self.types.plain("bool");
        }
        match binary.op {
            BinOp::And(_) | BinOp::Or(_) => self.types.plain("bool"),
            BinOp::AddAssign(_)
            | BinOp::SubAssign(_)
            | BinOp::MulAssign(_)
            | BinOp::DivAssign(_)
            | BinOp::RemAssign(_) => self.types.unit(),
            _ => {
                let left_is_vague = self.types.is_named(left, "int") || self.types.is_open(left);
                let chosen = match left_is_vague {
                    true => right,
                    false => left,
                };
                self.types.bare(chosen)
            }
        }
    }

    fn choice(&mut self, choice: &syn::ExprIf, expected: Option<Type>) -> Type {
        self.scopes.push(HashMap::new());
        self.expr(&choice.cond, None);
        let then = self.block(&choice.then_branch, expected);
        self.scopes.pop();
        let Some((_, otherwise)) = &choice.else_branch else {
            return self.types.unit();
        };
        let other = self.expr(otherwise, expected);
        self.types.unify(then, other);
        match self.types.is_open(then) {
            true => other,
            false => then,
        }
    }

    fn matched(&mut self, matched: &syn::ExprMatch, expected: Option<Type>) -> Type {
        let subject = self.expr(&matched.expr, None);
        let whole = self.types.open();
        for arm in &matched.arms {
            self.scopes.push(HashMap::new());
            self.bind(&arm.pat, subject);
            let has_text_pattern = has_text(&arm.pat);
            if has_text_pattern {
                self.mark_text(subject);
            }
            if let Some((_, guard)) = &arm.guard {
                self.expr(guard, None);
            }
            let kind = self.expr(&arm.body, expected);
            self.types.unify(whole, kind);
            self.scopes.pop();
        }
        whole
    }

    fn closure(&mut self, closure: &syn::ExprClosure, expected: Option<Type>) -> Type {
        let hints = match expected.map(|kind| self.types.bare_node(kind).clone()) {
            Some(Node::Func(inputs, output)) => Some((inputs, output)),
            Some(Node::Data(name, items)) if &*name == "Callback" && items.len() == 2 => {
                Some((vec![items[0]], items[1]))
            }
            _ => None,
        };
        self.scopes.push(HashMap::new());
        let mut inputs = Vec::new();
        for (position, input) in closure.inputs.iter().enumerate() {
            let hint = hints
                .as_ref()
                .and_then(|(inputs, _)| inputs.get(position).copied());
            let kind = hint.unwrap_or_else(|| self.types.open());
            self.bind(input, kind);
            inputs.push(kind);
        }
        let result = self.types.open();
        if let syn::ReturnType::Type(_, written) = &closure.output {
            let written = self.lower(written);
            self.types.unify(result, written);
        }
        self.results.push(result);
        let output_hint = hints.map(|(_, output)| output);
        let made = self.expr(&closure.body, output_hint);
        self.results.pop();
        self.types.unify(result, made);
        self.scopes.pop();
        let whole = self.types.add(Node::Func(inputs, result));
        if let Some(expected) = expected {
            self.types.unify(expected, whole);
        }
        whole
    }

    /// The parameter of the running function this path names, when it holds something drawn.
    fn drawn_parameter(&self, path: &syn::Path) -> Option<(Rc<Function>, String)> {
        let function = self.function.as_ref()?;
        let name = path.get_ident()?.to_string();
        let mut parameters = function.parameters.iter();
        let found = parameters.find(|found| found.name == name)?;
        let inner = self.types.argument(found.kind, "Option");
        let is_drawn = self.types.is_named(inner.unwrap_or(found.kind), "Element");
        is_drawn.then(|| (function.clone(), name))
    }

    fn note_kept(&mut self, path: &syn::Path) {
        let Some((function, name)) = self.drawn_parameter(path) else {
            return;
        };
        for when in &self.given_to {
            self.calls.kept.push(Kept {
                function: function.clone(),
                name: name.clone(),
                when: Some(when.clone()),
            });
        }
    }

    fn note_marks(&mut self, function: &Rc<Function>, arguments: &[Expr]) {
        for (position, argument) in arguments.iter().enumerate() {
            self.note_mark(function, position, argument);
        }
    }

    fn note_mark(&mut self, function: &Rc<Function>, position: usize, given: &Expr) {
        let from = given_name(given);
        let is_local = from
            .as_ref()
            .is_some_and(|name| self.mark_locals.contains(name));
        let caller = self.function.clone();
        self.calls.marks.push(Marked {
            function: function.clone(),
            position,
            is_mark: is_local || mark_call(given).is_some(),
            from: caller.zip(from),
        });
    }

    fn made(&mut self, made: &syn::ExprStruct) -> Type {
        let known = self.variant_fields(&made.path);
        let (whole, fields) = match known {
            Some(known) => known,
            None => (self.types.open(), Vec::new()),
        };
        for field in &made.fields {
            let name = field.member.to_token_stream().to_string();
            let name = name.trim_start_matches("r#");
            let found = fields.iter().find(|(known, _)| known == name);
            let hint = found.map(|(_, kind)| *kind);
            if let Expr::Path(path) = &field.expr
                && let Some((function, name)) = self.drawn_parameter(&path.path)
            {
                self.calls.kept.push(Kept {
                    function,
                    name,
                    when: None,
                });
            }
            let kind = self.expr(&field.expr, hint);
            if let Some(hint) = hint {
                self.types.unify(hint, kind);
            }
        }
        if let Some(rest) = &made.rest {
            let kind = self.expr(rest, Some(whole));
            self.types.unify(whole, kind);
        }
        whole
    }

    fn path(&mut self, path: &syn::Path) -> Type {
        let steps = self.steps(path);
        if steps.len() == 1 {
            let name = steps[0].trim_start_matches("r#");
            if let Some(kind) = self.look_up(name) {
                self.note_kept(path);
                self.facts.locals.insert(key_of(path));
                return kind;
            }
            if name == "None" {
                let inner = match written_generic(path) {
                    Some(written) => self.lower(&written),
                    None => self.types.open(),
                };
                return self.types.data("Option", vec![inner]);
            }
        }
        match self.index.resolve(&self.module, &steps) {
            Some(Entry::Value(kind, id)) => {
                self.facts.constants.insert(key_of(path), id);
                return kind;
            }
            Some(Entry::Function(function)) => {
                self.facts.callees.insert(key_of(path), function.clone());
                return self.function_type(&function);
            }
            Some(Entry::Type(definition)) => {
                let arguments = Vec::new();
                return self.types.add(Node::Data(definition.id.clone(), arguments));
            }
            _ => {}
        }
        if steps.len() >= 2 {
            if let Some((whole, fields)) = self.variant_fields(path) {
                if fields.is_empty() {
                    return whole;
                }
                let inputs = fields.into_iter().map(|(_, kind)| kind).collect();
                return self.types.add(Node::Func(inputs, whole));
            }
            if let Some(kind) = self.owned_item(path, &steps) {
                return kind;
            }
        }
        if let [
            "Vec" | "String" | "HashMap" | "HashSet" | "Some" | "Ok" | "Rc",
            ..,
        ] = steps.iter().map(String::as_str).collect::<Vec<_>>()[..]
        {
            let hint = self.built_in_call(&steps, path, &[]);
            if let Some(result) = hint {
                return self.types.add(Node::Func(Vec::new(), result));
            }
        }
        if let Some(name) = steps.first() {
            let is_number = matches!(
                name.as_str(),
                "f64" | "f32" | "i32" | "u32" | "u64" | "usize" | "i64"
            );
            if is_number {
                return self.types.plain(name);
            }
        }
        self.types.open()
    }

    /// `Look::NONE`, `Timer::clear`: a constant or a function of a type.
    fn owned_item(&mut self, path: &syn::Path, steps: &[String]) -> Option<Type> {
        let (name, owner) = steps.split_last()?;
        let Some(Entry::Type(definition)) = self.index.resolve(&self.module, owner) else {
            return None;
        };
        let constant = definition.constants.borrow().get(name).copied();
        if let Some(kind) = constant {
            return Some(kind);
        }
        let method = definition.methods.borrow().get(name).cloned();
        if let Some(method) = method {
            self.facts.callees.insert(key_of(path), method.clone());
            let mut kind = self.function_type(&method);
            if method.has_receiver
                && let Node::Func(mut inputs, output) = self.types.node(kind).clone()
            {
                let mut arguments = Vec::new();
                for _ in &definition.generics {
                    arguments.push(self.types.open());
                }
                let this = self.types.add(Node::Data(definition.id.clone(), arguments));
                inputs.insert(0, this);
                kind = self.types.add(Node::Func(inputs, output));
            }
            return Some(kind);
        }
        if name == "default" {
            let mut arguments = Vec::new();
            for _ in &definition.generics {
                arguments.push(self.types.open());
            }
            let whole = self.types.add(Node::Data(definition.id.clone(), arguments));
            return Some(self.types.add(Node::Func(Vec::new(), whole)));
        }
        None
    }

    fn function_type(&mut self, function: &Rc<Function>) -> Type {
        let names: Vec<(Rc<str>, Type)> = function
            .generics
            .iter()
            .map(|name| (name.clone(), self.types.open()))
            .collect();
        let mut inputs = Vec::new();
        for parameter in &function.parameters {
            inputs.push(self.types.instantiate(parameter.kind, &names));
        }
        let mut output = self.types.instantiate(function.result, &names);
        if function.is_async {
            output = self.types.data("Future", vec![output]);
        }
        self.types.add(Node::Func(inputs, output))
    }

    fn calls(&mut self, callee: &Rc<Function>) {
        if let Some(caller) = &self.function {
            self.calls.edges.push((caller.clone(), callee.clone()));
        }
    }

    fn calls_hook(&mut self) {
        if let Some(caller) = &self.function {
            caller.needs_window.set(true);
            caller.needs_app.set(true);
        }
    }

    /// `cn(&[a, b])`: each part is a class of its own, and the parameter ties none of them.
    fn merged(&mut self, call: &syn::ExprCall) -> Type {
        for argument in &call.args {
            let list = match argument {
                Expr::Reference(reference) => &*reference.expr,
                other => other,
            };
            let Expr::Array(array) = list else {
                self.expr(argument, None);
                continue;
            };
            for part in &array.elems {
                let kind = self.expr(part, None);
                self.mark(kind, CLASS);
            }
        }
        let made = self.types.text(TextKind::Owned);
        self.mark(made, CLASS);
        made
    }

    fn call(&mut self, call: &syn::ExprCall) -> Type {
        if let Expr::Path(path) = &*call.func {
            let steps = self.steps(&path.path);
            let is_local = steps.len() == 1 && self.look_up(&steps[0]).is_some();
            let is_merge = steps.last().is_some_and(|last| last == "cn");
            if is_merge {
                return self.merged(call);
            }
            if !is_local {
                let resolved = self.index.resolve(&self.module, &steps);
                let is_known = matches!(resolved, Some(Entry::Function(_)));
                if !is_known {
                    let name = steps.last().map(String::as_str).unwrap_or_default();
                    if BUILT_IN_HOOKS.contains(&name) {
                        self.calls_hook();
                    }
                    let arguments: Vec<Expr> = call.args.iter().cloned().collect();
                    let known = self.built_in_call(&steps, &path.path, &arguments);
                    if let Some(kind) = known {
                        return kind;
                    }
                }
            }
        }
        let outer = self.called.replace(key_of(&call.func));
        let kind = self.expr(&call.func, None);
        self.called = outer;
        let callee = self.facts.callees.get(&key_of(&call.func)).cloned();
        if let Some(callee) = callee {
            self.calls(&callee);
            let arguments: Vec<Expr> = call.args.iter().cloned().collect();
            self.note_marks(&callee, &arguments);
        }
        match self.types.bare_node(kind).clone() {
            Node::Func(inputs, output) => {
                for (position, argument) in call.args.iter().enumerate() {
                    let hint = inputs.get(position).copied();
                    let given = self.expr(argument, hint);
                    if let Some(hint) = hint {
                        self.types.unify(hint, given);
                    }
                }
                output
            }
            Node::Data(name, items) if &*name == "Signal" && !items.is_empty() => items[0],
            Node::Data(name, items) if &*name == "Callback" && items.len() == 2 => {
                for argument in &call.args {
                    let given = self.expr(argument, Some(items[0]));
                    self.types.unify(items[0], given);
                }
                items[1]
            }
            _ => {
                self.all(&call.args);
                self.types.open()
            }
        }
    }

    /// The functions of Rust and of Dioxus the items use.
    fn built_in_call(
        &mut self,
        steps: &[String],
        path: &syn::Path,
        arguments: &[Expr],
    ) -> Option<Type> {
        let names: Vec<&str> = steps.iter().map(String::as_str).collect();
        let last = *names.last()?;
        let owner = match names.len() {
            0 | 1 => "",
            count => names[count - 2],
        };
        let first = arguments.first();
        let kind = match (owner, last) {
            (_, "use_signal") => {
                let made = self.made_by(first?);
                self.types.data("Signal", vec![made])
            }
            (_, "use_memo") => {
                let made = self.made_by(first?);
                self.types.data("Signal", vec![made])
            }
            (_, "use_hook") => self.made_by(first?),
            (_, "use_context_provider") => self.made_by(first?),
            (_, "use_effect" | "use_drop" | "use_future") => {
                self.made_by(first?);
                self.types.unit()
            }
            ("Callback" | "EventHandler", "new") | (_, "use_callback") => {
                let made = self.expr(first?, None);
                let (input, output) = match self.types.bare_node(made).clone() {
                    Node::Func(inputs, output) => {
                        let input = inputs.first().copied();
                        (input.unwrap_or_else(|| self.types.unit()), output)
                    }
                    _ => (self.types.open(), self.types.open()),
                };
                self.types.data("Callback", vec![input, output])
            }
            (_, "use_context" | "consume_context") => {
                let written = written_generic(path);
                match written {
                    Some(written) => self.lower(&written),
                    None => self.types.open(),
                }
            }
            (_, "try_use_context" | "try_consume_context") => {
                let inner = match written_generic(path) {
                    Some(written) => self.lower(&written),
                    None => self.types.open(),
                };
                self.types.data("Option", vec![inner])
            }
            (_, "provide_context") => self.expr(first?, None),
            (_, "use_reactive") => {
                let values = self.expr(first?, None);
                let inputs = self.unreferenced(values);
                let expected_result = self.types.open();
                let hint = self.types.add(Node::Func(vec![inputs], expected_result));
                self.expr(arguments.get(1)?, Some(hint));
                self.types.add(Node::Func(Vec::new(), expected_result))
            }
            ("" | "prelude", "spawn") => {
                self.expr(first?, None);
                self.types.plain("Task")
            }
            ("Signal" | "CopyValue", "new") => {
                let inner = self.expr(first?, None);
                self.types.data(owner, vec![inner])
            }
            ("Rc" | "Arc" | "Box", "new") => {
                let inner = self.expr(first?, None);
                self.types.data(owner, vec![inner])
            }
            ("Rc" | "Arc", "clone") => {
                let inner = self.expr(first?, None);
                self.dereferenced(inner)
            }
            ("RefCell" | "Cell", "new") => {
                let inner = self.expr(first?, None);
                self.types.data(owner, vec![inner])
            }
            ("RwLock" | "Mutex", "new") => {
                let inner = self.expr(first?, None);
                self.types.data("Guard", vec![inner])
            }
            ("LazyLock" | "OnceLock", "new") => {
                let inner = match first {
                    Some(first) => self.made_by(first),
                    None => self.types.open(),
                };
                self.types.data("LazyLock", vec![inner])
            }
            ("String", "new") => self.types.text(TextKind::Owned),
            ("String" | "Cow", "from" | "Borrowed" | "Owned") => {
                let given = self.expr(first?, None);
                match self.types.leaf_of(given) {
                    Some(leaf) => self.types.text_of(TextKind::Owned, leaf),
                    None => self.types.text(TextKind::Owned),
                }
            }
            ("Vec" | "VecDeque", "new" | "with_capacity") => {
                for argument in arguments {
                    self.expr(argument, None);
                }
                let inner = match written_owner_generic(path) {
                    Some(written) => self.lower(&written),
                    None => self.types.open(),
                };
                self.types.data(owner, vec![inner])
            }
            ("Vec" | "VecDeque", "from") => self.expr(first?, None),
            ("HashMap" | "BTreeMap", "new" | "with_capacity") => {
                let key = self.types.open();
                let value = self.types.open();
                self.types.data(owner, vec![key, value])
            }
            ("HashMap" | "BTreeMap" | "HashSet" | "BTreeSet", "from") => {
                let given = self.expr(first?, None);
                let item = self.item_of(given);
                self.collected_as(owner, item)
            }
            ("HashSet" | "BTreeSet", "new") => {
                let inner = self.types.open();
                self.types.data(owner, vec![inner])
            }
            ("", "Some") => {
                let inner = self.expr(first?, None);
                self.types.data("Option", vec![inner])
            }
            ("", "Ok") => {
                let inner = self.expr(first?, None);
                let error = self.types.open();
                self.types.data("Result", vec![inner, error])
            }
            ("", "Err") => {
                let error = self.expr(first?, None);
                let inner = self.types.open();
                self.types.data("Result", vec![inner, error])
            }
            ("mem", "take") => {
                let kind = self.expr(first?, None);
                self.dereferenced(kind)
            }
            ("mem", "replace") => {
                let kind = self.expr(first?, None);
                let inner = self.dereferenced(kind);
                let given = self.expr(arguments.get(1)?, Some(inner));
                self.types.unify(inner, given);
                inner
            }
            ("iter", "once") => {
                let item = self.expr(first?, None);
                self.types.data("Iterator", vec![item])
            }
            ("array", "from_fn") => {
                let inner = self.made_by(first?);
                self.types.data("Vec", vec![inner])
            }
            ("document", "eval") => {
                self.expr(first?, None);
                self.types.plain("Eval")
            }
            (
                "f64" | "f32" | "i32" | "u32" | "u64" | "usize" | "i64" | "u8" | "i8" | "u16",
                name,
            ) => {
                for argument in arguments {
                    self.expr(argument, None);
                }
                let number = self.types.plain(owner);
                match name.starts_with("try_from") {
                    true => {
                        let error = self.types.open();
                        self.types.data("Result", vec![number, error])
                    }
                    false => number,
                }
            }
            ("char", "from") => {
                self.expr(first?, None);
                self.types.plain("char")
            }
            ("char", "from_digit" | "from_u32") => {
                for argument in arguments {
                    self.expr(argument, None);
                }
                let inner = self.types.plain("char");
                self.types.data("Option", vec![inner])
            }
            ("cmp", "Reverse") | ("", "Reverse") => {
                self.expr(first?, None);
                self.types.plain("Reverse")
            }
            _ => return None,
        };
        Some(kind)
    }

    pub(super) fn collected_as(&mut self, name: &str, item: Type) -> Type {
        let is_map = matches!(name, "HashMap" | "BTreeMap");
        if !is_map {
            return self.types.data(name, vec![item]);
        }
        let pair = match self.types.bare_node(item).clone() {
            Node::Tuple(items) if items.len() == 2 => items,
            _ => vec![self.types.open(), self.types.open()],
        };
        self.types.data(name, pair)
    }

    fn unreferenced(&mut self, values: Type) -> Type {
        let items = match self.types.node(values).clone() {
            Node::Tuple(items) => items,
            Node::Ref(inner) => return inner,
            _ => return values,
        };
        let mut plain = Vec::new();
        for item in items {
            let inner = match self.types.node(item).clone() {
                Node::Ref(inner) => inner,
                Node::Text(TextKind::Borrowed, leaf) => self.types.text_of(TextKind::Owned, leaf),
                _ => item,
            };
            plain.push(inner);
        }
        self.types.add(Node::Tuple(plain))
    }

    /// The type a closure or a function gives when called.
    pub(super) fn made_by(&mut self, maker: &Expr) -> Type {
        let kind = self.expr(maker, None);
        match self.types.bare_node(kind) {
            Node::Func(_, output) => *output,
            _ => self.types.open(),
        }
    }

    fn method_call(&mut self, call: &syn::ExprMethodCall) -> Type {
        let receiver = self.expr(&call.receiver, None);
        let name = call.method.to_string();
        if let Expr::Path(path) = &*call.receiver
            && name == "clone"
            && let Some((function, name)) = self.drawn_parameter(&path.path)
        {
            self.calls.kept.push(Kept {
                function,
                name,
                when: None,
            });
        }
        let owned = self.own_method(receiver, &name);
        if let Some((function, names)) = owned {
            self.facts.callees.insert(key_of(call), function.clone());
            self.calls(&function);
            for (position, argument) in call.args.iter().enumerate() {
                let hint = function.parameters.get(position).map(|found| found.kind);
                let hint = hint.map(|kind| self.types.instantiate(kind, &names));
                let given = self.expr(argument, hint);
                if let Some(hint) = hint {
                    self.types.unify(hint, given);
                }
            }
            let result = self.types.instantiate(function.result, &names);
            if function.is_async {
                return self.types.data("Future", vec![result]);
            }
            return result;
        }
        self.built_in_method(receiver, &name, call)
    }

    fn own_method(&mut self, receiver: Type, name: &str) -> Option<(Rc<Function>, NamedTypes)> {
        let (definition, arguments) = self.definition_of(receiver)?;
        let function = definition.methods.borrow().get(name).cloned()?;
        let mut names = Self::named_generics(&definition, &arguments);
        for generic in &function.generics {
            let is_known = names.iter().any(|(known, _)| known == generic);
            if !is_known {
                names.push((generic.clone(), self.types.open()));
            }
        }
        Some((function, names))
    }

    pub(super) fn invoked(&mut self, found: &syn::Macro, expected: Option<Type>) -> Type {
        let name = found
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_default();
        match name.as_str() {
            "rsx" => {
                let nodes = self.facts.markup_of(found);
                self.nodes(&nodes);
                self.types.plain("Element")
            }
            "format" => self.formatted(found),
            "concat" => self.types.text(TextKind::Static),
            "vec" => {
                let repeated = found.parse_body::<Repeated>();
                if let Ok(repeated) = repeated {
                    let item = self.expr(&repeated.item, None);
                    self.expr(&repeated.count, None);
                    return self.types.data("Vec", vec![item]);
                }
                let hint = expected.and_then(|kind| self.types.argument(kind, "Vec"));
                let item = self.types.open();
                for argument in arguments_of(found) {
                    let kind = self.expr(&argument, hint);
                    self.types.unify(item, kind);
                }
                self.types.data("Vec", vec![item])
            }
            "matches" => {
                if let Ok(tested) = found.parse_body::<Matches>() {
                    let subject = self.expr(&tested.subject, None);
                    self.scopes.push(HashMap::new());
                    self.bind(&tested.pattern, subject);
                    if has_text(&tested.pattern) {
                        self.mark_text(subject);
                    }
                    if let Some(guard) = &tested.guard {
                        self.expr(guard, None);
                    }
                    self.scopes.pop();
                }
                self.types.plain("bool")
            }
            "use_reactive" => {
                if let Ok(closure) = found.parse_body::<syn::ExprClosure>() {
                    self.scopes.push(HashMap::new());
                    for input in &closure.inputs {
                        if let Pat::Ident(name) = input {
                            let kind = self.look_up(&name.ident.to_string());
                            let kind = kind.unwrap_or_else(|| self.types.open());
                            self.bind(input, kind);
                        }
                    }
                    let result = self.types.open();
                    self.results.push(result);
                    let made = self.expr(&closure.body, None);
                    self.results.pop();
                    self.types.unify(result, made);
                    self.scopes.pop();
                    return self.types.add(Node::Func(Vec::new(), result));
                }
                self.types.open()
            }
            _ => {
                for argument in arguments_of(found) {
                    self.expr(&argument, None);
                }
                self.types.open()
            }
        }
    }

    fn formatted(&mut self, found: &syn::Macro) -> Type {
        let leaf = self.types.leaf();
        let result = self.types.text_of(TextKind::Owned, leaf);
        let Some(format) = self.facts.format_of(found) else {
            for argument in arguments_of(found) {
                self.expr(&argument, None);
            }
            return result;
        };
        let (words, declarations) = self.text_words(&format.text);
        self.types.mix(leaf, words, declarations);
        result
    }

    /// Reads the values of a text and gives the leaves that stand for whole words, then the ones
    /// that stand for whole declarations.
    fn text_words(&mut self, text: &Text) -> (Vec<Leaf>, Vec<Leaf>) {
        let mut words = Vec::new();
        let mut declarations = Vec::new();
        let count = text.parts.len();
        for (position, part) in text.parts.iter().enumerate() {
            let Part::Value { expr, .. } = part else {
                continue;
            };
            let kind = self.expr(expr, None);
            let before = match position {
                0 => None,
                _ => text.parts.get(position - 1),
            };
            let after = match position + 1 < count {
                true => text.parts.get(position + 1),
                false => None,
            };
            let starts = before.is_none_or(ends_with_space);
            let ends = after.is_none_or(starts_with_space);
            let Some(leaf) = self.types.leaf_of(kind) else {
                continue;
            };
            if starts && ends {
                words.push(leaf);
            }
            if is_whole_declaration(before, after) {
                declarations.push(leaf);
            }
        }
        (words, declarations)
    }

    pub(super) fn nodes(&mut self, nodes: &[Markup]) {
        for node in nodes {
            self.node(node);
        }
    }

    fn node(&mut self, node: &Markup) {
        match node {
            Markup::Element(element) => {
                for attribute in &element.attributes {
                    self.element_attribute(&element.tag, attribute);
                }
                for spread in &element.spreads {
                    self.expr(spread, None);
                }
                self.nodes(&element.children);
            }
            Markup::Component(component) => self.component(component),
            Markup::Text(text) => self.shown_text(text),
            Markup::Value(value) => {
                let kind = self.expr(value, None);
                self.mark_text(kind);
            }
            Markup::Loop(looped) => {
                let items = self.expr(&looped.items, None);
                let item = self.item_of(items);
                self.scopes.push(HashMap::new());
                self.bind(&looped.pattern, item);
                self.nodes(&looped.body);
                self.scopes.pop();
            }
            Markup::Choice(choice) => {
                self.scopes.push(HashMap::new());
                self.expr(&choice.condition, None);
                self.nodes(&choice.then);
                self.scopes.pop();
                if let Some(otherwise) = &choice.otherwise {
                    self.nodes(otherwise);
                }
            }
        }
    }

    fn shown_text(&mut self, text: &Text) {
        for part in &text.parts {
            if let Part::Value { expr, .. } = part {
                let kind = self.expr(expr, None);
                self.mark_text(kind);
            }
        }
    }

    fn value(&mut self, value: &Value, expected: Option<Type>) -> Type {
        match value {
            Value::Expr(expr) => self.expr(expr, expected),
            Value::Text(text) => {
                if let Some(whole) = text.as_lone_value() {
                    let kind = self.expr(whole, None);
                    return match self.types.leaf_of(kind) {
                        Some(leaf) => self.types.text_of(TextKind::Owned, leaf),
                        None => self.types.text(TextKind::Owned),
                    };
                }
                let leaf = self.types.leaf();
                let (words, declarations) = self.text_words(text);
                self.types.mix(leaf, words, declarations);
                let kind = match text.as_static() {
                    Some(_) => TextKind::Static,
                    None => TextKind::Owned,
                };
                self.types.text_of(kind, leaf)
            }
            Value::Choice {
                condition,
                then,
                otherwise,
            } => {
                self.scopes.push(HashMap::new());
                self.expr(condition, None);
                let kind = self.value(then, expected);
                self.scopes.pop();
                if let Some(otherwise) = otherwise {
                    let other = self.value(otherwise, expected);
                    self.types.unify(kind, other);
                }
                kind
            }
        }
    }

    fn element_attribute(&mut self, tag: &str, attribute: &Attribute) {
        let is_event = attribute.name.starts_with("on");
        if is_event {
            let input = self.types.plain(event_of(tag, &attribute.name));
            let output = self.types.open();
            let hint = self.types.add(Node::Func(vec![input], output));
            let kind = self.value(&attribute.value, Some(hint));
            self.types.unify(hint, kind);
            return;
        }
        let kind = self.value(&attribute.value, None);
        match attribute.name.as_str() {
            "class" => self.mark(kind, CLASS),
            "style" => self.mark(kind, STYLE),
            // A class can tell the elements of a list apart: that shows nothing.
            "key" if attribute.value.as_lone_value().is_some() => {}
            _ => self.mark_text(kind),
        }
    }

    fn component(&mut self, component: &Component) {
        let steps = steps_of(&component.path);
        let entry = self.index.resolve(&self.module, &steps);
        let function = match entry {
            Some(Entry::Function(function)) => Some(function),
            _ => None,
        };
        if let Some(function) = &function {
            let key = key_of(&component.path);
            self.facts.components.insert(key, function.clone());
            self.calls(function);
        }
        if let Some(function) = &function {
            for property in &function.parameters {
                match property.name.as_str() {
                    "class" => self.mark(property.kind, CLASS),
                    "style" => self.mark(property.kind, STYLE),
                    _ => {}
                }
            }
        }
        let names: Vec<(Rc<str>, Type)> = match &function {
            Some(function) => function
                .generics
                .iter()
                .map(|name| (name.clone(), self.types.open()))
                .collect(),
            None => Vec::new(),
        };
        for attribute in &component.attributes {
            let property = function.as_ref().and_then(|function| {
                let mut parameters = function.parameters.iter();
                parameters.find(|found| found.name == attribute.name)
            });
            let Some(property) = property else {
                if function.is_none() && attribute.name != "key" {
                    // An icon takes what a drawn element takes.
                    self.element_attribute("svg", attribute);
                    continue;
                }
                self.element_attribute("div", attribute);
                continue;
            };
            if let (Some(function), Value::Expr(given)) = (&function, &attribute.value) {
                let mut parameters = function.parameters.iter();
                let position = parameters.position(|found| found.name == attribute.name);
                self.note_mark(function, position.unwrap_or_default(), given);
            }
            let kind = self.types.instantiate(property.kind, &names);
            let is_option = self.types.is_named(kind, "Option");
            let inner = self.types.argument(kind, "Option").unwrap_or(kind);
            let is_drawn = self.types.is_named(inner, "Element");
            if let (true, Some(function)) = (is_drawn, &function) {
                self.given_to
                    .push((function.clone(), attribute.name.clone()));
            }
            let given = self.value(&attribute.value, Some(inner));
            if is_drawn && function.is_some() {
                self.given_to.pop();
            }
            let gives_option = self.types.is_named(given, "Option");
            let target = match is_option && !gives_option {
                true => inner,
                false => kind,
            };
            self.types.unify(target, given);
        }
        for spread in &component.spreads {
            self.expr(spread, None);
        }
        let Some(function) = function else {
            self.nodes(&component.children);
            return;
        };
        self.given_to.push((function, "children".to_string()));
        self.nodes(&component.children);
        self.given_to.pop();
    }
}

/// `session.mark()`, and `session.mark().unwrap_or_default()`.
pub fn mark_call(expr: &Expr) -> Option<&syn::ExprMethodCall> {
    let Expr::MethodCall(call) = expr else {
        return None;
    };
    let name = call.method.to_string();
    match name.as_str() {
        "mark" | "autoplay_mark" | "kept_mark" => Some(call),
        "unwrap_or_default" | "clone" => mark_call(&call.receiver),
        _ => None,
    }
}

/// `mark`, `&mark` and `mark.clone()`
pub fn given_name(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
        Expr::Reference(reference) => given_name(&reference.expr),
        Expr::MethodCall(call) if call.method == "clone" => given_name(&call.receiver),
        _ => None,
    }
}

fn is_component_like(function: &Function) -> bool {
    function.is_component
}

/// The event type Dioxus hands to a handler.
pub fn event_of(_tag: &str, name: &str) -> &'static str {
    match name {
        "onclick" | "ondoubleclick" | "onmousedown" | "onmouseup" | "onmousemove"
        | "onmouseenter" | "onmouseleave" | "onmouseover" | "onmouseout" | "oncontextmenu" => {
            "MouseEvent"
        }
        "onkeydown" | "onkeyup" | "onkeypress" => "KeyboardEvent",
        "oninput" | "onchange" | "onsubmit" | "onreset" => "FormEvent",
        "onfocus" | "onblur" | "onfocusin" | "onfocusout" => "FocusEvent",
        "onmounted" => "MountedEvent",
        "onscroll" => "ScrollEvent",
        "onresize" => "ResizeEvent",
        "onvisible" => "VisibleEvent",
        "onwheel" => "WheelEvent",
        "onpaste" | "oncopy" | "oncut" => "ClipboardEvent",
        "ondrop" | "ondragover" | "ondragenter" | "ondragleave" | "ondragstart" | "ondragend"
        | "ondrag" => "DragEvent",
        name if name.starts_with("onpointer") => "PointerEvent",
        name if name.starts_with("ontouch") => "TouchEvent",
        _ => "Event",
    }
}

pub fn ends_with_space(part: &Part) -> bool {
    match part {
        Part::Raw(raw) => raw.ends_with(char::is_whitespace),
        Part::Value { .. } => false,
    }
}

pub fn starts_with_space(part: &Part) -> bool {
    match part {
        Part::Raw(raw) => raw.starts_with(char::is_whitespace),
        Part::Value { .. } => false,
    }
}

pub fn is_whole_declaration(before: Option<&Part>, after: Option<&Part>) -> bool {
    let starts = match before {
        None => true,
        Some(Part::Raw(raw)) => raw.trim_end().ends_with(';'),
        Some(Part::Value { .. }) => false,
    };
    let ends = match after {
        None => true,
        Some(Part::Raw(raw)) => raw.trim_start().starts_with(';'),
        Some(Part::Value { .. }) => false,
    };
    starts && ends
}

fn is_leaving(expr: &Expr) -> bool {
    matches!(expr, Expr::Return(_) | Expr::Break(_) | Expr::Continue(_))
}

fn has_text(pattern: &Pat) -> bool {
    match pattern {
        Pat::Lit(literal) => matches!(literal.lit, Lit::Str(_)),
        Pat::Or(pattern) => pattern.cases.iter().any(has_text),
        Pat::TupleStruct(pattern) => pattern.elems.iter().any(has_text),
        _ => false,
    }
}

pub fn arguments_of(found: &syn::Macro) -> Vec<Expr> {
    let parser = Punctuated::<Expr, Token![,]>::parse_terminated;
    match found.parse_body_with(parser) {
        Ok(arguments) => arguments.into_iter().collect(),
        Err(_) => Vec::new(),
    }
}

pub struct Repeated {
    pub item: Expr,
    pub count: Expr,
}

impl syn::parse::Parse for Repeated {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let item = input.parse()?;
        input.parse::<Token![;]>()?;
        let count = input.parse()?;
        Ok(Self { item, count })
    }
}

pub struct Matches {
    pub subject: Expr,
    pub pattern: Pat,
    pub guard: Option<Expr>,
}

impl syn::parse::Parse for Matches {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let subject = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern = Pat::parse_multi_with_leading_vert(input)?;
        let guard = match input.peek(Token![if]) {
            true => {
                input.parse::<Token![if]>()?;
                Some(input.parse()?)
            }
            false => None,
        };
        let _ = input.parse::<Option<Token![,]>>()?;
        Ok(Self {
            subject,
            pattern,
            guard,
        })
    }
}

fn written_generic(path: &syn::Path) -> Option<syn::Type> {
    generic_in(path.segments.last()?)
}

fn written_owner_generic(path: &syn::Path) -> Option<syn::Type> {
    let count = path.segments.len();
    if count < 2 {
        return None;
    }
    generic_in(&path.segments[count - 2])
}

fn generic_in(segment: &syn::PathSegment) -> Option<syn::Type> {
    let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };
    for argument in &arguments.args {
        if let syn::GenericArgument::Type(written) = argument {
            return Some(written.clone());
        }
    }
    None
}
