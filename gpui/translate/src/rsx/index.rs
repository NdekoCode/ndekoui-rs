//! What every file declares: types, functions, constants and where each name leads.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use syn::{FnArg, GenericParam, ImplItem, Item, Pat, ReturnType, UseTree, Visibility};

use super::types::{Node, TextKind, Type, Types};

pub struct Property {
    pub name: String,
    pub kind: Type,
    pub written: Rc<syn::Type>,
    pub is_into: bool,
    pub is_explicit_option: bool,
    pub default: Option<syn::Expr>,
    pub has_default: bool,
    pub is_attributes: bool,
    /// Something drawn that outlives the draw: it is kept as a way to draw it again.
    pub is_kept: Cell<bool>,
    /// It only ever receives a mark of the page, which means nothing here.
    pub is_mark: Cell<bool>,
}

pub struct Function {
    pub id: String,
    pub name: String,
    pub module: String,
    pub generics: Vec<Rc<str>>,
    pub parameters: Vec<Property>,
    pub result: Type,
    pub has_receiver: bool,
    pub is_component: bool,
    pub is_async: bool,
    pub needs_window: Cell<bool>,
    pub needs_app: Cell<bool>,
    /// An element function whose body has several roots gives a list.
    pub gives_many: Cell<bool>,
    /// Given to something else, which calls it for one element, without the window.
    pub is_handed_on: Cell<bool>,
    /// It gives the shapes of a drawing, not elements.
    pub gives_shapes: Cell<bool>,
}

pub enum Shape {
    Struct(Vec<(String, Type)>),
    Enum(Vec<(String, Vec<(String, Type)>)>),
}

pub struct Definition {
    pub id: Rc<str>,
    pub module: String,
    pub generics: Vec<Rc<str>>,
    pub shape: RefCell<Shape>,
    pub derives: Vec<String>,
    pub is_copy: Cell<bool>,
    pub methods: RefCell<HashMap<String, Rc<Function>>>,
    pub constants: RefCell<HashMap<String, Type>>,
    /// `Copy` or not in Dioxus, it holds a look or a callback here: only `Clone`.
    pub is_owned_here: Cell<bool>,
    /// It holds something drawn, which cannot be compared nor cloned.
    pub is_drawn: Cell<bool>,
    /// It holds a look by value.
    pub has_look: Cell<bool>,
    /// It holds a callback.
    pub has_callback: Cell<bool>,
}

impl Definition {
    pub fn field(&self, name: &str) -> Option<Type> {
        let Shape::Struct(fields) = &*self.shape.borrow() else {
            return None;
        };
        let found = fields.iter().find(|(known, _)| known == name);
        found.map(|(_, kind)| *kind)
    }

    fn held_types(&self) -> Vec<Type> {
        match &*self.shape.borrow() {
            Shape::Struct(fields) => fields.iter().map(|(_, kind)| *kind).collect(),
            Shape::Enum(variants) => {
                let fields = variants.iter().flat_map(|(_, fields)| fields);
                fields.map(|(_, kind)| *kind).collect()
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Held {
    look: bool,
    callback: bool,
    drawn: bool,
}

impl Held {
    fn add(&mut self, index: &Index, types: &Types, kind: Type, depth: usize) {
        if depth > 6 {
            return;
        }
        match types.node(kind) {
            Node::Text(TextKind::Given, _) => {}
            Node::Text(_, leaf) => self.look |= types.role(*leaf).is_look(),
            Node::Tuple(items) => {
                for item in items {
                    self.add(index, types, *item, depth + 1);
                }
            }
            Node::Data(name, items) => {
                match &**name {
                    "Callback" => {
                        self.callback = true;
                        return;
                    }
                    "Element" => self.drawn = true,
                    // A handle is `Copy` whatever it holds.
                    "Signal" | "CopyValue" => return,
                    name => {
                        if let Some(known) = index.types.get(name) {
                            self.look |= known.has_look.get();
                            self.callback |= known.has_callback.get();
                            self.drawn |= known.is_drawn.get();
                        }
                    }
                }
                for item in items {
                    self.add(index, types, *item, depth + 1);
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone)]
pub enum Entry {
    Type(Rc<Definition>),
    Alias(Rc<Alias>),
    Function(Rc<Function>),
    Value(Type, Rc<str>),
    Use(Rc<Vec<String>>),
}

pub struct Alias {
    pub generics: Vec<Rc<str>>,
    pub written: syn::Type,
    pub module: String,
}

#[derive(Default)]
pub struct Module {
    entries: HashMap<String, Entry>,
    globs: Vec<Vec<String>>,
}

#[derive(Default)]
pub struct Index {
    pub modules: HashMap<String, Module>,
    pub types: HashMap<Rc<str>, Rc<Definition>>,
    pub functions: Vec<Rc<Function>>,
}

fn is_test(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        let is_cfg = attribute.path().is_ident("cfg");
        is_cfg && quote::quote!(#attribute).to_string().contains("test")
    })
}

pub fn has_attribute(attributes: &[syn::Attribute], name: &str) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident(name))
}

pub fn derives_of(attributes: &[syn::Attribute]) -> Vec<String> {
    let mut names = Vec::new();
    for attribute in attributes {
        if !attribute.path().is_ident("derive") {
            continue;
        }
        let _ = attribute.parse_nested_meta(|meta| {
            if let Some(last) = meta.path.segments.last() {
                names.push(last.ident.to_string());
            }
            Ok(())
        });
    }
    names
}

fn generics_of(generics: &syn::Generics) -> Vec<Rc<str>> {
    let mut names = Vec::new();
    for parameter in &generics.params {
        if let GenericParam::Type(parameter) = parameter {
            names.push(Rc::from(parameter.ident.to_string()));
        }
    }
    names
}

/// The generic names of a scope, with the closure or iterator type their bounds give them.
#[derive(Default, Clone)]
pub struct Scope {
    pub names: Vec<Rc<str>>,
    pub bounds: Vec<(Rc<str>, syn::TypeParamBound)>,
    pub this: Option<Type>,
    /// The type of a field or of a constant.
    pub is_held: bool,
}

impl Scope {
    fn held() -> Self {
        Self {
            is_held: true,
            ..Self::default()
        }
    }

    pub fn add(&mut self, generics: &syn::Generics) {
        self.names.extend(generics_of(generics));
        for parameter in &generics.params {
            let GenericParam::Type(parameter) = parameter else {
                continue;
            };
            let name: Rc<str> = Rc::from(parameter.ident.to_string());
            for bound in &parameter.bounds {
                self.bounds.push((name.clone(), bound.clone()));
            }
        }
        let Some(clause) = &generics.where_clause else {
            return;
        };
        for predicate in &clause.predicates {
            let syn::WherePredicate::Type(predicate) = predicate else {
                continue;
            };
            let syn::Type::Path(path) = &predicate.bounded_ty else {
                continue;
            };
            let Some(name) = path.path.get_ident() else {
                continue;
            };
            let name: Rc<str> = Rc::from(name.to_string());
            for bound in &predicate.bounds {
                self.bounds.push((name.clone(), bound.clone()));
            }
        }
    }
}

impl Index {
    pub fn names_of(&self, module: &str) -> impl Iterator<Item = &String> {
        let module = self.modules.get(module);
        module.into_iter().flat_map(|module| module.entries.keys())
    }

    /// First pass: the names. Types come after, since a file may use one that is read later.
    pub fn declare(&mut self, module: &str, file: &syn::File, types: &mut Types) {
        self.declare_items(module, &file.items, types);
    }

    fn declare_items(&mut self, module: &str, items: &[Item], types: &mut Types) {
        for item in items {
            self.declare_item(module, item, types);
        }
    }

    fn declare_item(&mut self, module: &str, item: &Item, types: &mut Types) {
        match item {
            Item::Struct(item) => {
                self.declare_type(module, &item.ident, &item.generics, &item.attrs);
            }
            Item::Enum(item) => {
                self.declare_type(module, &item.ident, &item.generics, &item.attrs);
            }
            Item::Type(item) => {
                let alias = Alias {
                    generics: generics_of(&item.generics),
                    written: (*item.ty).clone(),
                    module: module.to_string(),
                };
                self.insert(module, &item.ident, Entry::Alias(Rc::new(alias)));
            }
            Item::Const(item) => {
                let open = types.open();
                let id = Rc::from(format!("{module}::{}", item.ident));
                self.insert(module, &item.ident, Entry::Value(open, id));
            }
            Item::Static(item) => {
                let open = types.open();
                let id = Rc::from(format!("{module}::{}", item.ident));
                self.insert(module, &item.ident, Entry::Value(open, id));
            }
            Item::Use(item) => {
                let mut path = Vec::new();
                self.declare_use(module, &item.tree, &mut path);
            }
            Item::Mod(item) => {
                let inner = format!("{module}::{}", item.ident);
                let is_ignored = is_test(&item.attrs);
                if let (Some((_, items)), false) = (&item.content, is_ignored) {
                    self.declare_items(&inner, items, types);
                }
            }
            _ => {}
        }
    }

    fn module_mut(&mut self, module: &str) -> &mut Module {
        self.modules.entry(module.to_string()).or_default()
    }

    fn insert(&mut self, module: &str, name: &syn::Ident, entry: Entry) {
        let entries = &mut self.module_mut(module).entries;
        entries.insert(name.to_string(), entry);
    }

    fn declare_type(
        &mut self,
        module: &str,
        name: &syn::Ident,
        generics: &syn::Generics,
        attributes: &[syn::Attribute],
    ) {
        let id: Rc<str> = Rc::from(format!("{module}::{name}"));
        let derives = derives_of(attributes);
        let is_copy = derives.iter().any(|derive| derive == "Copy");
        let definition = Rc::new(Definition {
            id: id.clone(),
            module: module.to_string(),
            generics: generics_of(generics),
            shape: RefCell::new(Shape::Struct(Vec::new())),
            derives,
            is_copy: Cell::new(is_copy),
            methods: RefCell::default(),
            constants: RefCell::default(),
            is_owned_here: Cell::new(false),
            is_drawn: Cell::new(false),
            has_look: Cell::new(false),
            has_callback: Cell::new(false),
        });
        self.types.insert(id, definition.clone());
        self.insert(module, name, Entry::Type(definition));
    }

    fn declare_use(&mut self, module: &str, tree: &UseTree, path: &mut Vec<String>) {
        match tree {
            UseTree::Path(step) => {
                path.push(step.ident.to_string());
                self.declare_use(module, &step.tree, path);
                path.pop();
            }
            UseTree::Name(name) => {
                let is_self = name.ident == "self";
                let mut whole = path.clone();
                if !is_self {
                    whole.push(name.ident.to_string());
                }
                let Some(shown) = whole.last().cloned() else {
                    return;
                };
                let shown = syn::Ident::new(&shown, name.ident.span());
                self.insert(module, &shown, Entry::Use(Rc::new(whole)));
            }
            UseTree::Rename(rename) => {
                let mut whole = path.clone();
                whole.push(rename.ident.to_string());
                self.insert(module, &rename.rename, Entry::Use(Rc::new(whole)));
            }
            UseTree::Glob(_) => {
                let path = path.clone();
                self.module_mut(module).globs.push(path);
            }
            UseTree::Group(group) => {
                for tree in &group.items {
                    self.declare_use(module, tree, path);
                }
            }
        }
    }

    /// The module path a written path starts from, spelled out.
    fn spelled(&self, module: &str, path: &[String]) -> Vec<String> {
        let mut base: Vec<String> = module.split("::").map(str::to_string).collect();
        let mut rest = path;
        let root = base[0].clone();
        match rest.first().map(String::as_str) {
            Some("crate") => {
                base = vec![root];
                rest = &rest[1..];
            }
            Some("self") => rest = &rest[1..],
            Some("super") => {}
            Some("ndekoui_dioxus" | "ndekoui_core" | "dioxus" | "std" | "core") => base.clear(),
            _ => {}
        }
        while rest.first().is_some_and(|step| step == "super") {
            base.pop();
            rest = &rest[1..];
        }
        base.extend(rest.iter().cloned());
        base
    }

    pub fn resolve(&self, module: &str, path: &[String]) -> Option<Entry> {
        self.resolve_within(module, path, 0)
    }

    fn resolve_within(&self, module: &str, path: &[String], depth: usize) -> Option<Entry> {
        let is_too_deep = depth > 12;
        if is_too_deep || path.is_empty() {
            return None;
        }
        let first = path[0].as_str();
        let is_absolute = matches!(
            first,
            "crate" | "self" | "super" | "ndekoui_dioxus" | "ndekoui_core" | "dioxus" | "std"
        );
        if is_absolute {
            let whole = self.spelled(module, path);
            let (name, parents) = whole.split_last()?;
            return self.look_in(&parents.join("::"), name, depth + 1);
        }
        if path.len() == 1 {
            return self.look_in(module, first, depth + 1);
        }
        let start = self.modules.get(module)?.entries.get(first);
        if let Some(Entry::Use(target)) = start {
            let mut whole = self.spelled(module, target);
            whole.extend(path[1..].iter().cloned());
            let (name, parents) = whole.split_last()?;
            return self.look_in(&parents.join("::"), name, depth + 1);
        }
        let mut whole: Vec<String> = module.split("::").map(str::to_string).collect();
        whole.extend(path.iter().cloned());
        let (name, parents) = whole.split_last()?;
        self.look_in(&parents.join("::"), name, depth + 1)
    }

    fn look_in(&self, module: &str, name: &str, depth: usize) -> Option<Entry> {
        if depth > 12 {
            return None;
        }
        let Some(found) = self.modules.get(module) else {
            let module = self.shown_module(module)?;
            return self.look_in(&module, name, depth + 1);
        };
        if let Some(entry) = found.entries.get(name) {
            let Entry::Use(target) = entry else {
                return Some(entry.clone());
            };
            let whole = self.spelled(module, target);
            let (last, parents) = whole.split_last()?;
            let parent = parents.join("::");
            let is_itself = parent == module && last == name;
            if is_itself {
                return None;
            }
            return self.look_in(&parent, last, depth + 1);
        }
        for glob in &found.globs {
            let parent = self.spelled(module, glob).join("::");
            if parent == module {
                continue;
            }
            if let Some(entry) = self.look_in(&parent, name, depth + 1) {
                return Some(entry);
            }
        }
        None
    }

    /// The module behind `pub use ndekoui_core::pagination;`.
    fn shown_module(&self, module: &str) -> Option<String> {
        let (parent, name) = module.rsplit_once("::")?;
        let entry = self.modules.get(parent)?.entries.get(name)?;
        let Entry::Use(target) = entry else {
            return None;
        };
        Some(self.spelled(parent, target).join("::"))
    }

    /// Second pass: the types of the fields, the functions and the constants.
    pub fn describe(&mut self, module: &str, file: &syn::File, types: &mut Types) {
        self.describe_items(module, &file.items, types);
    }

    fn describe_items(&mut self, module: &str, items: &[Item], types: &mut Types) {
        for item in items {
            match item {
                Item::Struct(item) => self.describe_struct(module, item, types),
                Item::Enum(item) => self.describe_enum(module, item, types),
                Item::Fn(item) => {
                    let scope = Scope::default();
                    let is_component = has_attribute(&item.attrs, "component");
                    let function = self.function_of(module, &item.sig, &scope, is_component, types);
                    let function = Rc::new(function);
                    self.functions.push(function.clone());
                    self.insert(module, &item.sig.ident, Entry::Function(function));
                }
                Item::Impl(item) => self.describe_impl(module, item, types),
                Item::Const(item) => {
                    let kind = self.lower(module, &item.ty, &Scope::held(), types);
                    self.fill_value(module, &item.ident, kind, types);
                }
                Item::Static(item) => {
                    let kind = self.lower(module, &item.ty, &Scope::held(), types);
                    self.fill_value(module, &item.ident, kind, types);
                }
                Item::Mod(item) => {
                    let inner = format!("{module}::{}", item.ident);
                    let is_ignored = is_test(&item.attrs);
                    if let (Some((_, items)), false) = (&item.content, is_ignored) {
                        self.describe_items(&inner, items, types);
                    }
                }
                Item::Macro(item) => self.describe_macro(module, item, types),
                _ => {}
            }
        }
    }

    /// `icons! { PlusIcon = ..; }` and the like declare nothing the translator reads.
    fn describe_macro(&mut self, _module: &str, _item: &syn::ItemMacro, _types: &mut Types) {}

    fn fill_value(&mut self, module: &str, name: &syn::Ident, kind: Type, types: &mut Types) {
        let entry = self
            .modules
            .get(module)
            .and_then(|found| found.entries.get(&name.to_string()));
        if let Some(Entry::Value(open, _)) = entry {
            types.unify(*open, kind);
        }
    }

    /// Finds the types that hold a look, a callback or something drawn, through one another.
    pub fn weigh(&self, types: &Types) {
        loop {
            let mut has_changed = false;
            for definition in self.types.values() {
                let mut held = Held::default();
                for kind in definition.held_types() {
                    held.add(self, types, kind, 0);
                }
                has_changed |= definition.has_look.replace(held.look) != held.look;
                has_changed |= definition.has_callback.replace(held.callback) != held.callback;
                has_changed |= definition.is_drawn.replace(held.drawn) != held.drawn;
                let is_owned = held.look || held.callback || held.drawn;
                let was_copy = definition.is_copy.get();
                definition.is_owned_here.set(is_owned && was_copy);
            }
            if !has_changed {
                return;
            }
        }
    }

    fn describe_struct(&mut self, module: &str, item: &syn::ItemStruct, types: &mut Types) {
        let mut scope = Scope::held();
        scope.add(&item.generics);
        let fields = self.fields_of(module, &item.fields, &scope, types);
        let id = format!("{module}::{}", item.ident);
        if let Some(definition) = self.types.get(id.as_str()) {
            definition.shape.replace(Shape::Struct(fields));
        }
    }

    fn describe_enum(&mut self, module: &str, item: &syn::ItemEnum, types: &mut Types) {
        let mut scope = Scope::held();
        scope.add(&item.generics);
        let mut variants = Vec::new();
        for variant in &item.variants {
            let fields = self.fields_of(module, &variant.fields, &scope, types);
            variants.push((variant.ident.to_string(), fields));
        }
        let id = format!("{module}::{}", item.ident);
        if let Some(definition) = self.types.get(id.as_str()) {
            definition.shape.replace(Shape::Enum(variants));
        }
    }

    fn fields_of(
        &self,
        module: &str,
        fields: &syn::Fields,
        scope: &Scope,
        types: &mut Types,
    ) -> Vec<(String, Type)> {
        let mut described = Vec::new();
        for (position, field) in fields.iter().enumerate() {
            let name = match &field.ident {
                Some(name) => super::markup::plain_name(name).replace('-', "_"),
                None => position.to_string(),
            };
            let kind = self.lower(module, &field.ty, scope, types);
            described.push((name, kind));
        }
        described
    }

    fn describe_impl(&mut self, module: &str, item: &syn::ItemImpl, types: &mut Types) {
        let mut scope = Scope::default();
        scope.add(&item.generics);
        let this = self.lower(module, &item.self_ty, &scope, types);
        scope.this = Some(this);
        let id = match types.node(this) {
            Node::Data(id, _) => id.clone(),
            _ => return,
        };
        let Some(definition) = self.types.get(&id).cloned() else {
            return;
        };
        let trait_name = item
            .trait_
            .as_ref()
            .and_then(|(_, path, _)| path.segments.last())
            .map(|last| last.ident.to_string());
        if trait_name.as_deref() == Some("Copy") {
            definition.is_copy.set(true);
        }
        for inner in &item.items {
            match inner {
                ImplItem::Fn(method) => {
                    let function = self.function_of(module, &method.sig, &scope, false, types);
                    let function = Rc::new(Function {
                        id: format!("{id}::{}", method.sig.ident),
                        ..function
                    });
                    self.functions.push(function.clone());
                    let name = method.sig.ident.to_string();
                    let mut methods = definition.methods.borrow_mut();
                    methods.insert(name, function);
                }
                ImplItem::Const(constant) => {
                    let held = Scope {
                        is_held: true,
                        ..scope.clone()
                    };
                    let kind = self.lower(module, &constant.ty, &held, types);
                    let name = constant.ident.to_string();
                    definition.constants.borrow_mut().insert(name, kind);
                }
                _ => {}
            }
        }
    }

    fn function_of(
        &self,
        module: &str,
        signature: &syn::Signature,
        outer: &Scope,
        is_component: bool,
        types: &mut Types,
    ) -> Function {
        let mut scope = outer.clone();
        scope.add(&signature.generics);
        let mut parameters = Vec::new();
        let mut has_receiver = false;
        for input in &signature.inputs {
            let FnArg::Typed(input) = input else {
                has_receiver = true;
                continue;
            };
            let name = match &*input.pat {
                Pat::Ident(pattern) => pattern.ident.to_string(),
                _ => String::new(),
            };
            let name = name.trim_start_matches("r#").to_string();
            let kind = self.lower(module, &input.ty, &scope, types);
            parameters.push(property_of(name, kind, &input.ty, &input.attrs));
        }
        let result = match &signature.output {
            ReturnType::Default => types.unit(),
            ReturnType::Type(_, written) => self.lower(module, written, &scope, types),
        };
        let name = signature.ident.to_string();
        Function {
            id: format!("{module}::{name}"),
            name,
            module: module.to_string(),
            generics: scope.names.clone(),
            parameters,
            result,
            has_receiver,
            is_component,
            is_async: signature.asyncness.is_some(),
            needs_window: Cell::new(false),
            needs_app: Cell::new(false),
            gives_many: Cell::new(false),
            is_handed_on: Cell::new(false),
            gives_shapes: Cell::new(false),
        }
    }

    pub fn lower(
        &self,
        module: &str,
        written: &syn::Type,
        scope: &Scope,
        types: &mut Types,
    ) -> Type {
        match written {
            syn::Type::Reference(reference) => {
                let is_static = match &reference.lifetime {
                    Some(lifetime) => lifetime.ident == "static",
                    // `const NAME: &str` leaves it out.
                    None => scope.is_held,
                };
                let is_str =
                    matches!(&*reference.elem, syn::Type::Path(path) if path.path.is_ident("str"));
                if is_str {
                    let is_held = scope.is_held;
                    let kind = match (is_static, is_held) {
                        (true, true) => TextKind::Given,
                        (true, false) => TextKind::Static,
                        (false, _) => TextKind::Borrowed,
                    };
                    return types.text(kind);
                }
                let inner = self.lower(module, &reference.elem, scope, types);
                types.add(Node::Ref(inner))
            }
            syn::Type::Slice(slice) => {
                let inner = self.lower(module, &slice.elem, scope, types);
                types.data("Vec", vec![inner])
            }
            syn::Type::Array(array) => {
                let inner = self.lower(module, &array.elem, scope, types);
                types.data("Vec", vec![inner])
            }
            syn::Type::Tuple(tuple) => {
                let mut items = Vec::new();
                for item in &tuple.elems {
                    items.push(self.lower(module, item, scope, types));
                }
                types.add(Node::Tuple(items))
            }
            syn::Type::Paren(inner) => self.lower(module, &inner.elem, scope, types),
            syn::Type::Group(inner) => self.lower(module, &inner.elem, scope, types),
            syn::Type::BareFn(function) => {
                let scope = &Scope {
                    is_held: false,
                    ..scope.clone()
                };
                let mut inputs = Vec::new();
                for input in &function.inputs {
                    inputs.push(self.lower(module, &input.ty, scope, types));
                }
                let output = match &function.output {
                    ReturnType::Default => types.unit(),
                    ReturnType::Type(_, output) => self.lower(module, output, scope, types),
                };
                types.add(Node::Func(inputs, output))
            }
            syn::Type::ImplTrait(written) => {
                self.lower_bounds(module, written.bounds.iter(), scope, types)
            }
            syn::Type::TraitObject(written) => {
                self.lower_bounds(module, written.bounds.iter(), scope, types)
            }
            syn::Type::Path(path) => self.lower_path(module, path, scope, types),
            _ => types.open(),
        }
    }

    fn lower_bounds<'a>(
        &self,
        module: &str,
        bounds: impl Iterator<Item = &'a syn::TypeParamBound>,
        scope: &Scope,
        types: &mut Types,
    ) -> Type {
        for bound in bounds {
            let syn::TypeParamBound::Trait(bound) = bound else {
                continue;
            };
            let Some(last) = bound.path.segments.last() else {
                continue;
            };
            let name = last.ident.to_string();
            match (name.as_str(), &last.arguments) {
                ("Fn" | "FnMut" | "FnOnce", syn::PathArguments::Parenthesized(arguments)) => {
                    let mut inputs = Vec::new();
                    for input in &arguments.inputs {
                        inputs.push(self.lower(module, input, scope, types));
                    }
                    let output = match &arguments.output {
                        ReturnType::Default => types.unit(),
                        ReturnType::Type(_, output) => self.lower(module, output, scope, types),
                    };
                    return types.add(Node::Func(inputs, output));
                }
                (
                    "Iterator"
                    | "IntoIterator"
                    | "DoubleEndedIterator"
                    | "ExactSizeIterator"
                    | "Future",
                    syn::PathArguments::AngleBracketed(arguments),
                ) => {
                    for argument in &arguments.args {
                        if let syn::GenericArgument::AssocType(found) = argument {
                            let inner = self.lower(module, &found.ty, scope, types);
                            let name = match name.as_str() {
                                "Future" => "Future",
                                _ => "Iterator",
                            };
                            return types.data(name, vec![inner]);
                        }
                    }
                }
                ("Into" | "AsRef", syn::PathArguments::AngleBracketed(arguments)) => {
                    if let Some(syn::GenericArgument::Type(inner)) = arguments.args.first() {
                        let is_str =
                            matches!(inner, syn::Type::Path(path) if path.path.is_ident("str"));
                        if is_str {
                            return types.text(TextKind::Borrowed);
                        }
                        return self.lower(module, inner, scope, types);
                    }
                }
                ("ToString" | "Display", _) => return types.text(TextKind::Borrowed),
                _ => {}
            }
        }
        types.open()
    }

    fn lower_path(
        &self,
        module: &str,
        path: &syn::TypePath,
        scope: &Scope,
        types: &mut Types,
    ) -> Type {
        let steps = steps_of(&path.path);
        let Some(last) = path.path.segments.last() else {
            return types.open();
        };
        let name = last.ident.to_string();
        if steps.len() == 1 {
            if name == "Self"
                && let Some(this) = scope.this
            {
                return this;
            }
            if let Some(known) = scope.names.iter().find(|known| ***known == *name) {
                let bounds = scope.bounds.iter().filter(|(owner, _)| owner == known);
                let bounds: Vec<syn::TypeParamBound> =
                    bounds.map(|(_, bound)| bound.clone()).collect();
                let bounded = self.lower_bounds(module, bounds.iter(), scope, types);
                if !types.is_open(bounded) {
                    return bounded;
                }
                return types.add(Node::Generic(known.clone()));
            }
        }
        let mut arguments = Vec::new();
        if let syn::PathArguments::AngleBracketed(written) = &last.arguments {
            for argument in &written.args {
                if let syn::GenericArgument::Type(argument) = argument {
                    arguments.push(self.lower(module, argument, scope, types));
                }
            }
        }
        match self.resolve(module, &steps) {
            Some(Entry::Type(definition)) => {
                while arguments.len() < definition.generics.len() {
                    arguments.push(types.open());
                }
                return types.add(Node::Data(definition.id.clone(), arguments));
            }
            Some(Entry::Alias(alias)) => {
                let scope = Scope {
                    names: alias.generics.clone(),
                    is_held: scope.is_held,
                    ..Scope::default()
                };
                let lowered = self.lower(&alias.module, &alias.written, &scope, types);
                let names: Vec<(Rc<str>, Type)> =
                    alias.generics.iter().cloned().zip(arguments).collect();
                return types.instantiate(lowered, &names);
            }
            _ => {}
        }
        if let Some(event) = event_with(&last.arguments).filter(|_| name == "Event") {
            return types.plain(event);
        }
        match name.as_str() {
            "String" => types.text(TextKind::Owned),
            "str" => types.text(TextKind::Borrowed),
            "Cow" => types.text(TextKind::Owned),
            "SharedString" => types.text(TextKind::Owned),
            "EventHandler" | "Callback" => {
                if arguments.is_empty() {
                    arguments.push(types.unit());
                }
                if arguments.len() == 1 {
                    let unit = types.unit();
                    arguments.push(unit);
                }
                types.data("Callback", arguments)
            }
            "ReadSignal" | "ReadOnlySignal" | "WriteSignal" | "Memo" => {
                types.data("Signal", arguments)
            }
            "RwLock" | "Mutex" => types.data("Guard", arguments),
            _ => types.data(&name, arguments),
        }
    }
}

/// `Event<MouseData>` is `MouseEvent`.
pub fn event_with(arguments: &syn::PathArguments) -> Option<&'static str> {
    let written = quote::ToTokens::to_token_stream(arguments).to_string();
    let known = [
        ("MouseData", "MouseEvent"),
        ("PointerData", "PointerEvent"),
        ("KeyboardData", "KeyboardEvent"),
        ("FormData", "FormEvent"),
        ("FocusData", "FocusEvent"),
        ("WheelData", "WheelEvent"),
        ("ScrollData", "ScrollEvent"),
        ("DragData", "DragEvent"),
        ("ClipboardData", "ClipboardEvent"),
    ];
    let found = known.iter().find(|(data, _)| written.contains(data));
    found.map(|(_, event)| *event)
}

pub fn steps_of(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect()
}

fn property_of(
    name: String,
    kind: Type,
    written: &syn::Type,
    attributes: &[syn::Attribute],
) -> Property {
    let mut property = Property {
        name,
        kind,
        written: Rc::new(written.clone()),
        is_into: false,
        is_explicit_option: false,
        default: None,
        has_default: false,
        is_attributes: false,
        is_kept: Cell::new(false),
        is_mark: Cell::new(false),
    };
    for attribute in attributes {
        if !attribute.path().is_ident("props") {
            continue;
        }
        let _ = attribute.parse_nested_meta(|meta| {
            let name = match meta.path.get_ident() {
                Some(name) => name.to_string(),
                None => String::new(),
            };
            match name.as_str() {
                "into" => property.is_into = true,
                "default" => {
                    property.has_default = true;
                    if meta.input.peek(syn::Token![=]) {
                        let value = meta.value()?;
                        property.default = Some(value.parse()?);
                    }
                }
                "extends" => {
                    property.is_attributes = true;
                    let _: syn::Path = meta.value()?.parse()?;
                }
                _ => {}
            }
            Ok(())
        });
        let written = quote::quote!(#attribute).to_string();
        property.is_explicit_option =
            written.contains("! optional") || written.contains("!optional");
    }
    let is_attribute_list = quote::quote!(#written)
        .to_string()
        .contains("Vec < Attribute >");
    property.is_attributes |= is_attribute_list;
    property
}

pub fn is_public(visibility: &Visibility) -> bool {
    !matches!(visibility, Visibility::Inherited)
}
