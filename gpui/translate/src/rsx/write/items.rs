//! The items of a file: constants, types, functions and components.

use std::collections::HashSet;

use proc_macro2::{TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote};
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Attribute, Block, Expr, FnArg, Ident, ImplItem, Item, Pat, Stmt, Visibility};

use super::super::facts::Facts;
use super::super::index::{Entry, Function, Index, Property, Scope, derives_of, is_public};
use super::super::types::{Node, TextKind, Type, Types};
use super::attributes::raw_ident;
use super::exits::note_exits;
use super::names::{event_builder, look_function_name, look_name};
use super::print::{blank_item, mentions};
use super::props::{Prop, Shape, is_unit};
use super::rust::{BLANK, gap_before};
use super::{Needs, Rules, Writer, owned, text_of};

/// How the web edition calls a script it is given.
const SCRIPT_NAMES: &[&str] = &["body", "code", "script", "source", "template"];

/// One item of a file, written, with what it needs from the others.
pub struct Piece {
    pub module: String,
    pub name: String,
    pub is_root: bool,
    pub has_gap: bool,
    pub code: Vec<Item>,
    pub uses: HashSet<String>,
    pub stops: Vec<String>,
    pub misses: Vec<String>,
}

impl Piece {
    pub fn id(&self) -> String {
        format!("{}::{}", self.module, self.name)
    }
}

pub fn pieces_of(
    rules: &Rules,
    types: &mut Types,
    facts: &mut Facts,
    module: &str,
    file: &syn::File,
) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut previous_end = 0;
    for (position, item) in file.items.iter().enumerate() {
        let start = item.span().start().line;
        let end = item.span().end().line;
        let has_gap = gap_before(previous_end, start) || end > start;
        previous_end = end;
        let is_ignored = matches!(item, Item::Use(_) | Item::Mod(_));
        if is_ignored {
            continue;
        }
        let name = name_of(item).unwrap_or_else(|| format!("item {position}"));
        let replaced = replaced(rules, module, &name, item);
        let is_impl = matches!(item, Item::Impl(_));
        let by_hand = rules.by_hand.of(module);
        let is_whole = by_hand.is_some_and(|pieces| pieces.whole.contains(&name));
        if is_impl && is_whole {
            continue;
        }
        if let [Item::Impl(drawn)] = replaced.as_slice()
            && drawn.trait_.is_some()
            && matches!(item, Item::Fn(_))
        {
            let mut writer = Writer::new(rules, types, facts, module);
            let mut code = writer.guarded(item);
            draw_by_hand(&mut code, drawn);
            let uses = code.iter().flat_map(|item| uses_of(item, rules, module));
            pieces.push(Piece {
                module: module.to_string(),
                is_root: is_root(item),
                name,
                has_gap,
                uses: uses.collect(),
                code,
                stops: Vec::new(),
                misses: Vec::new(),
            });
            continue;
        }
        if !is_impl && !replaced.is_empty() {
            for item in replaced {
                pieces.push(piece_by_hand(rules, module, &name, item, has_gap));
            }
            continue;
        }
        let mut writer = Writer::new(rules, types, facts, module);
        let code = writer.guarded(item);
        let stops = std::mem::take(&mut writer.stops);
        let misses = std::mem::take(&mut writer.misses);
        pieces.push(Piece {
            module: module.to_string(),
            is_root: is_root(item),
            name,
            has_gap,
            code,
            uses: uses_of(&with_methods(rules, module, item), rules, module),
            stops,
            misses,
        });
    }
    let known: HashSet<String> = pieces.iter().map(|piece| piece.name.clone()).collect();
    if let Some(added) = rules.by_hand.of(module) {
        for (name, item) in &added.items {
            if !known.contains(name) {
                pieces.push(piece_by_hand(rules, module, name, item.clone(), true));
            }
        }
    }
    pieces
}

/// Whether the caller of a component ties something of its own to the element drawn.
pub(super) fn carries_mark(function: &Function) -> bool {
    let is_marked = function.parameters.iter().any(|given| given.is_mark.get());
    function.is_component && is_marked
}

/// A component whose `impl RenderOnce` alone is written by hand keeps its props and builders.
fn draw_by_hand(code: &mut [Item], drawn: &syn::ItemImpl) {
    for item in code {
        let Item::Impl(found) = item else {
            continue;
        };
        let trait_name = |found: &syn::ItemImpl| {
            let (_, path, _) = found.trait_.as_ref()?;
            path.segments.last().map(|last| last.ident.to_string())
        };
        let draws = matches!(
            trait_name(found).as_deref(),
            Some("RenderOnce" | "RenderRoots")
        );
        if draws {
            *found = drawn.clone();
        }
    }
}

/// What was written by hand under this name.
fn replaced(rules: &Rules, module: &str, name: &str, item: &Item) -> Vec<Item> {
    let is_impl = matches!(item, Item::Impl(_));
    let pieces = rules.by_hand.of(module).filter(|_| !is_impl);
    pieces.map(|pieces| pieces.named(name)).unwrap_or_default()
}

fn piece_by_hand(rules: &Rules, module: &str, name: &str, item: Item, has_gap: bool) -> Piece {
    Piece {
        module: module.to_string(),
        name: name.to_string(),
        is_root: is_public_component(&item),
        has_gap,
        uses: uses_of(&item, rules, module),
        code: vec![item],
        stops: Vec::new(),
        misses: Vec::new(),
    }
}

fn is_public_component(item: &Item) -> bool {
    let Item::Struct(item) = item else {
        return false;
    };
    is_public(&item.vis)
}

/// The item as its methods are written in the end, for what it leans on.
fn with_methods(rules: &Rules, module: &str, item: &Item) -> Item {
    let mut item = item.clone();
    let owner = name_of(&item).unwrap_or_default();
    let Item::Impl(found) = &mut item else {
        return item;
    };
    let Some(pieces) = rules.by_hand.of(module) else {
        return item;
    };
    for inner in &mut found.items {
        let ImplItem::Fn(method) = inner else {
            continue;
        };
        let name = (owner.clone(), method.sig.ident.to_string());
        if let Some(by_hand) = pieces.methods.get(&name) {
            *method = by_hand.clone();
        }
    }
    item
}

fn is_root(item: &Item) -> bool {
    let Item::Fn(item) = item else {
        return false;
    };
    let is_component = super::super::index::has_attribute(&item.attrs, "component");
    is_component && is_public(&item.vis)
}

fn name_of(item: &Item) -> Option<String> {
    let name = match item {
        Item::Fn(item) => &item.sig.ident,
        Item::Struct(item) => &item.ident,
        Item::Enum(item) => &item.ident,
        Item::Const(item) => &item.ident,
        Item::Static(item) => &item.ident,
        Item::Type(item) => &item.ident,
        Item::Trait(item) => &item.ident,
        Item::Impl(item) => {
            let syn::Type::Path(path) = &*item.self_ty else {
                return None;
            };
            &path.path.segments.last()?.ident
        }
        _ => return None,
    };
    Some(name.to_string())
}

/// A value called `theme` hides the function: it is then called by its whole path.
fn spell_out_theme(block: &mut syn::Block, names: &[String]) {
    struct Spell;
    impl syn::visit_mut::VisitMut for Spell {
        fn visit_expr_call_mut(&mut self, call: &mut syn::ExprCall) {
            syn::visit_mut::visit_expr_call_mut(self, call);
            let is_theme = matches!(&*call.func, Expr::Path(path) if path.path.is_ident("theme"));
            if is_theme && call.args.is_empty() {
                *call.func = syn::parse_quote!(ndekoui_gpui::theme::theme);
            }
        }
    }
    let is_local = block.stmts.iter().any(|statement| {
        let syn::Stmt::Local(local) = statement else {
            return false;
        };
        let mut found = Vec::new();
        owned::names_in(&local.pat, &mut found);
        found.iter().any(|name| name == "theme")
    });
    if is_local || names.iter().any(|name| name == "theme") {
        syn::visit_mut::VisitMut::visit_block_mut(&mut Spell, block);
    }
}

/// The registry items named inside another one.
fn uses_of(item: &Item, rules: &Rules, module: &str) -> HashSet<String> {
    let index = rules.index;
    let by_hand = rules.by_hand.of(module);
    let is_added = |step: &str| by_hand.is_some_and(|pieces| !pieces.named(step).is_empty());
    let mut paths = Vec::new();
    collect_paths(item.to_token_stream(), &mut paths);
    let mut uses = HashSet::new();
    for path in paths {
        let mut steps = path.as_slice();
        if let [name] = steps
            && is_added(name)
        {
            uses.insert(format!("{module}::{name}"));
        }
        while !steps.is_empty() {
            if let Some(id) = id_of(index, module, steps) {
                uses.insert(id);
                break;
            }
            steps = &steps[..steps.len() - 1];
        }
    }
    uses
}

pub fn id_of(index: &Index, module: &str, steps: &[String]) -> Option<String> {
    let id = match index.resolve(module, steps)? {
        Entry::Function(function) => function.id.clone(),
        Entry::Type(definition) => definition.id.to_string(),
        Entry::Value(_, id) => id.to_string(),
        Entry::Alias(alias) => format!("{}::{}", alias.module, steps.last()?),
        Entry::Use(_) => return None,
    };
    Some(id)
}

fn collect_paths(tokens: TokenStream, paths: &mut Vec<Vec<String>>) {
    let mut current: Vec<String> = Vec::new();
    let mut colons = 0;
    let mut is_member = false;
    for token in tokens {
        match token {
            TokenTree::Ident(name) => {
                let name = name.to_string();
                let goes_on = colons == 2 && !current.is_empty();
                if !goes_on {
                    flush(&mut current, paths);
                }
                if !is_member {
                    current.push(name);
                }
                colons = 0;
                is_member = false;
            }
            TokenTree::Punct(mark) if mark.as_char() == ':' => colons += 1,
            TokenTree::Punct(mark) => {
                flush(&mut current, paths);
                colons = 0;
                is_member = mark.as_char() == '.';
            }
            TokenTree::Group(group) => {
                flush(&mut current, paths);
                colons = 0;
                is_member = false;
                collect_paths(group.stream(), paths);
            }
            TokenTree::Literal(literal) => {
                flush(&mut current, paths);
                colons = 0;
                is_member = false;
                collect_holes(&literal.to_string(), paths);
            }
        }
    }
    flush(&mut current, paths);
}

fn flush(current: &mut Vec<String>, paths: &mut Vec<Vec<String>>) {
    if !current.is_empty() {
        paths.push(std::mem::take(current));
    }
}

/// `"{MAX_LENGTH} characters"` and `"{label_of(plan)}"`.
fn collect_holes(text: &str, paths: &mut Vec<Vec<String>>) {
    let is_text = text.starts_with('"') && text.contains('{');
    if !is_text {
        return;
    }
    for hole in text.split('{').skip(1) {
        let Some((inside, _)) = hole.split_once('}') else {
            continue;
        };
        if let Ok(tokens) = inside.parse::<TokenStream>() {
            collect_paths(tokens, paths);
        }
    }
}

fn kept_attributes(attributes: &[Attribute]) -> Vec<Attribute> {
    let kept = attributes.iter().filter(|attribute| {
        let is_dropped = ["component", "derive", "props"]
            .iter()
            .any(|name| attribute.path().is_ident(name));
        let is_about_names = text_of(attribute).contains("non_snake_case");
        !is_dropped && !is_about_names
    });
    kept.cloned().collect()
}

fn items_of(code: TokenStream) -> Result<Vec<Item>, String> {
    let file: Result<syn::File, _> = syn::parse2(code.clone());
    match file {
        Ok(file) => Ok(file.items),
        Err(error) => {
            let start: String = code.to_string().chars().take(160).collect();
            Err(format!("translator: {error} in {start}"))
        }
    }
}

thread_local! {
    static BROKE_AT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// A piece of code that cannot be parsed back stops its item, and only it.
pub fn note_panics() {
    std::panic::set_hook(Box::new(|panic| {
        let place = panic.location().map(ToString::to_string);
        let place = place.unwrap_or_default();
        BROKE_AT.with_borrow_mut(|broke_at| *broke_at = format!("{place}, {panic}"));
    }));
}

impl Writer<'_> {
    fn guarded(&mut self, item: &Item) -> Vec<Item> {
        let writing = std::panic::AssertUnwindSafe(|| self.item(item));
        let written = std::panic::catch_unwind(writing);
        written.unwrap_or_else(|_| {
            let place = BROKE_AT.with_borrow(|broke_at| {
                let line = broke_at.split(',').next().unwrap_or("");
                let what = broke_at.lines().last().unwrap_or("");
                format!("{line} {what}")
            });
            self.stop(format!("translator broke at {place}"));
            Vec::new()
        })
    }

    fn item(&mut self, item: &Item) -> Vec<Item> {
        let code = match item {
            Item::Const(item) => self.constant_item(
                &item.attrs,
                &item.vis,
                &item.ident,
                &item.ty,
                &item.expr,
                quote!(const),
            ),
            Item::Static(item) => self.constant_item(
                &item.attrs,
                &item.vis,
                &item.ident,
                &item.ty,
                &item.expr,
                quote!(static),
            ),
            Item::Struct(item) => self.structure(item),
            Item::Enum(item) => self.enumeration(item),
            Item::Type(item) => self.alias(item),
            Item::Fn(item) => self.function_item(item),
            Item::Impl(item) => self.implementation(item),
            Item::Trait(item) => self.trait_item(item),
            other => {
                let what: String = text_of(other).chars().take(40).collect();
                self.stop(format!("item: {what}"));
                TokenStream::new()
            }
        };
        match items_of(code) {
            Ok(items) => items,
            Err(error) => {
                self.stop(error);
                Vec::new()
            }
        }
    }

    fn constant_item(
        &mut self,
        attributes: &[Attribute],
        visibility: &Visibility,
        name: &Ident,
        written: &syn::Type,
        value: &Expr,
        word: TokenStream,
    ) -> TokenStream {
        let attributes = kept_attributes(attributes);
        let entry = self.index.resolve(&self.module, &[name.to_string()]);
        let Some(Entry::Value(kind, id)) = entry else {
            self.stop(format!("constant not read: {name}"));
            return TokenStream::new();
        };
        let is_look = self.types.role_of(kind).is_look();
        let is_alone = matches!(self.types.node(kind), Node::Text(..));
        if is_look && is_alone {
            self.check_shown(kind, name);
            let name = format_ident!("{}", self.constant_look_name(&id));
            let look = self.expr(value);
            return quote!(#(#attributes)* #visibility fn #name() -> Look { #look });
        }
        let ty = self.written_type(written, Some(kind));
        let value = self.held(value);
        let name = match self.holds_look(kind) {
            true => format_ident!("{}", look_name(&name.to_string())),
            false => name.clone(),
        };
        quote!(#(#attributes)* #visibility #word #name: #ty = #value;)
    }

    fn check_shown(&mut self, kind: Type, name: &Ident) {
        let role = self.types.role_of(kind);
        if role.is_text {
            self.stop(format!("{name} is both a look and a shown text"));
        }
    }

    /// A struct whose fields are all plain data.
    fn can_be_cloned(&self, name: &Ident) -> bool {
        let entry = self.index.resolve(&self.module, &[name.to_string()]);
        let Some(Entry::Type(definition)) = entry else {
            return false;
        };
        let shape = definition.shape.borrow();
        let super::super::index::Shape::Struct(fields) = &*shape else {
            return false;
        };
        let is_plain = !definition.has_callback.get() && !definition.is_drawn.get();
        is_plain && fields.iter().all(|(_, kind)| self.is_plain_data(*kind))
    }

    fn is_plain_data(&self, kind: Type) -> bool {
        match self.types.node(kind) {
            Node::Text(..) => true,
            Node::Data(name, items) => {
                let is_known = !name.contains("::");
                let is_index = self
                    .index
                    .types
                    .get(name)
                    .is_some_and(|known| known.derives.iter().any(|derive| derive == "Clone"));
                (is_known || is_index) && items.iter().all(|item| self.is_plain_data(*item))
            }
            Node::Tuple(items) => items.iter().all(|item| self.is_plain_data(*item)),
            _ => false,
        }
    }

    /// What can still be derived once looks, callbacks and elements are inside.
    fn derives(&self, attributes: &[Attribute], name: &Ident) -> TokenStream {
        let entry = self.index.resolve(&self.module, &[name.to_string()]);
        let mut dropped: Vec<&str> = Vec::new();
        if let Some(Entry::Type(definition)) = entry {
            if definition.has_callback.get() {
                dropped.extend(["Copy", "Eq", "Hash", "PartialOrd", "Ord"]);
            }
            if definition.has_look.get() {
                dropped.extend(["Copy", "Eq", "Hash", "PartialOrd", "Ord"]);
                dropped.extend(["PartialEq", "Debug"]);
            }
            if definition.is_drawn.get() {
                dropped.extend(["Copy", "Eq", "Hash", "PartialOrd", "Ord", "Debug"]);
            }
        }
        dropped.push("Props");
        let mut derives = derives_of(attributes);
        let is_copied = derives.iter().any(|derive| derive == "Clone");
        // A closure that read one field on the web keeps the whole value here.
        if !is_copied && self.can_be_cloned(name) {
            derives.push("Clone".to_string());
        }
        let kept: Vec<Ident> = derives
            .into_iter()
            .filter(|derive| !dropped.contains(&derive.as_str()))
            .map(|derive| format_ident!("{}", derive))
            .collect();
        if kept.is_empty() {
            return TokenStream::new();
        }
        quote!(#[derive(#(#kept),*)])
    }

    fn fields(&mut self, fields: &mut syn::Fields, kinds: &[(String, Type)]) {
        for (field, (_, kind)) in fields.iter_mut().zip(kinds) {
            field.attrs = kept_attributes(&field.attrs);
            self.is_field = true;
            field.ty = self.written_type(&field.ty, Some(*kind));
            self.is_field = false;
            if let Some(name) = &field.ident
                && self.holds_look(*kind)
            {
                field.ident = Some(format_ident!("{}", look_name(&name.to_string())));
            }
        }
    }

    fn structure(&mut self, item: &syn::ItemStruct) -> TokenStream {
        let entry = self.index.resolve(&self.module, &[item.ident.to_string()]);
        let kinds = match entry {
            Some(Entry::Type(definition)) => match &*definition.shape.borrow() {
                super::super::index::Shape::Struct(fields) => fields.clone(),
                super::super::index::Shape::Enum(_) => Vec::new(),
            },
            _ => Vec::new(),
        };
        let derives = self.derives(&item.attrs, &item.ident);
        let mut item = item.clone();
        item.attrs = kept_attributes(&item.attrs);
        self.fields(&mut item.fields, &kinds);
        self.open_marks(&mut item);
        quote!(#derives #item)
    }

    /// The fields an element of another file is tied to.
    fn open_marks(&self, item: &mut syn::ItemStruct) {
        if !is_public(&item.vis) {
            return;
        }
        let entry = self.index.resolve(&self.module, &[item.ident.to_string()]);
        let Some(Entry::Type(definition)) = entry else {
            return;
        };
        let start = format!("{}::", definition.id);
        for field in &mut item.fields {
            let Some(name) = &field.ident else {
                continue;
            };
            let is_tied = self.rules.handed_marks.iter().any(|(method, fields)| {
                method.starts_with(&start) && fields.iter().any(|(field, _)| name == field)
            });
            if is_tied && !is_public(&field.vis) {
                field.vis = syn::parse_quote!(pub(crate));
            }
        }
    }

    fn enumeration(&mut self, item: &syn::ItemEnum) -> TokenStream {
        let entry = self.index.resolve(&self.module, &[item.ident.to_string()]);
        let kinds = match entry {
            Some(Entry::Type(definition)) => match &*definition.shape.borrow() {
                super::super::index::Shape::Enum(variants) => variants.clone(),
                super::super::index::Shape::Struct(_) => Vec::new(),
            },
            _ => Vec::new(),
        };
        let derives = self.derives(&item.attrs, &item.ident);
        let mut item = item.clone();
        item.attrs = kept_attributes(&item.attrs);
        for (variant, (_, fields)) in item.variants.iter_mut().zip(&kinds) {
            self.fields(&mut variant.fields, fields);
        }
        quote!(#derives #item)
    }

    fn alias(&mut self, item: &syn::ItemType) -> TokenStream {
        let scope = Scope::default();
        let kind = self.index.lower(&self.module, &item.ty, &scope, self.types);
        let mut item = item.clone();
        let written = self.written_type(&item.ty, Some(kind));
        *item.ty = written;
        quote!(#item)
    }

    fn trait_item(&mut self, item: &syn::ItemTrait) -> TokenStream {
        let mut item = item.clone();
        for inner in &mut item.items {
            let syn::TraitItem::Fn(method) = inner else {
                continue;
            };
            let is_written = method.default.is_none();
            if !is_written {
                self.stop("a trait with a body");
            }
            for input in &mut method.sig.inputs {
                if let FnArg::Typed(input) = input {
                    *input.ty = self.written_type(&input.ty, None);
                }
            }
            if let syn::ReturnType::Type(_, written) = &mut method.sig.output {
                **written = self.written_type(written, None);
            }
        }
        quote!(#item)
    }

    fn function_item(&mut self, item: &syn::ItemFn) -> TokenStream {
        let entry = self
            .index
            .resolve(&self.module, &[item.sig.ident.to_string()]);
        let Some(Entry::Function(function)) = entry else {
            self.stop(format!("function not read: {}", item.sig.ident));
            return TokenStream::new();
        };
        if runs_what_it_is_given(&item.sig, &item.block) {
            return TokenStream::new();
        }
        let is_element = function.is_component && !function.gives_shapes.get();
        if is_element {
            return self.component_item(item, &function);
        }
        let attributes = kept_attributes(&item.attrs);
        let visibility = &item.vis;
        let (signature, block) = self.function(&item.sig, &item.block, &function);
        let is_hook = function.name.starts_with("use_");
        let place = is_hook.then(|| quote!(#[track_caller]));
        quote!(#(#attributes)* #place #visibility #signature #block)
    }

    fn implementation(&mut self, item: &syn::ItemImpl) -> TokenStream {
        let mut item = item.clone();
        item.attrs = kept_attributes(&item.attrs);
        let owner = name_of(&Item::Impl(item.clone())).unwrap_or_default();
        let entry = self
            .index
            .resolve(&self.module, std::slice::from_ref(&owner));
        let Some(Entry::Type(definition)) = entry else {
            self.stop(format!("methods of something else: {owner}"));
            return TokenStream::new();
        };
        if let Some((_, path, _)) = &item.trait_ {
            let name = text_of(path);
            let is_dropped = name == "Copy" && definition.is_owned_here.get();
            if is_dropped {
                return TokenStream::new();
            }
        }
        *item.self_ty = self.written_type(&item.self_ty, None);
        let mut written = Vec::new();
        let count = item.items.len();
        for (position, inner) in item.items.iter().enumerate() {
            let new = match inner {
                ImplItem::Fn(method) => {
                    let name = method.sig.ident.to_string();
                    let known = definition.methods.borrow().get(&name).cloned();
                    let Some(function) = known else {
                        continue;
                    };
                    let id = format!("{}::{name}", definition.id);
                    let only_marks = self.rules.handed_marks.contains_key(&id);
                    if only_marks {
                        continue;
                    }
                    if runs_what_it_is_given(&method.sig, &method.block) {
                        continue;
                    }
                    let by_hand = self.rules.by_hand.of(&self.module);
                    let by_hand = by_hand
                        .and_then(|pieces| pieces.methods.get(&(owner.clone(), name.clone())));
                    if let Some(by_hand) = by_hand {
                        written.push(quote!(#by_hand));
                        let blank = format_ident!("{}", BLANK);
                        written.push(quote!(#blank! {}));
                        continue;
                    }
                    self.tracked.clear();
                    let (signature, block) = self.function(&method.sig, &method.block, &function);
                    let attributes = kept_attributes(&method.attrs);
                    let visibility = &method.vis;
                    quote!(#(#attributes)* #visibility #signature #block)
                }
                ImplItem::Const(constant) => {
                    let name = constant.ident.to_string();
                    let kind = definition.constants.borrow().get(&name).copied();
                    self.own_constant(constant, kind)
                }
                other => quote!(#other),
            };
            written.push(new);
            let is_last = position + 1 == count;
            if !is_last {
                let blank = format_ident!("{}", BLANK);
                written.push(quote!(#blank! {}));
            }
        }
        let attributes = &item.attrs;
        let (generics, _, clause) = item.generics.split_for_impl();
        let this = &item.self_ty;
        let of = item
            .trait_
            .as_ref()
            .map(|(not, path, word)| quote!(#not #path #word));
        quote!(#(#attributes)* impl #generics #of #this #clause { #(#written)* })
    }

    fn own_constant(&mut self, constant: &syn::ImplItemConst, kind: Option<Type>) -> TokenStream {
        let visibility = &constant.vis;
        let name = &constant.ident;
        let is_look = kind.is_some_and(|kind| {
            let is_alone = matches!(self.types.node(kind), Node::Text(..));
            is_alone && self.types.role_of(kind).is_look()
        });
        if is_look {
            let name = format_ident!("{}", look_function_name(&name.to_string()));
            let look = self.expr(&constant.expr);
            return quote!(#visibility fn #name() -> Look { #look });
        }
        let ty = self.written_type(&constant.ty, kind);
        let value = self.held(&constant.expr);
        quote!(#visibility const #name: #ty = #value;)
    }

    /// The bounds of the generics, where a type may have changed.
    fn generics(&mut self, generics: &syn::Generics) -> syn::Generics {
        let mut generics = generics.clone();
        for parameter in &mut generics.params {
            if let syn::GenericParam::Type(parameter) = parameter {
                self.written_bounds(&mut parameter.bounds, None);
            }
        }
        if let Some(clause) = &mut generics.where_clause {
            for predicate in &mut clause.predicates {
                if let syn::WherePredicate::Type(predicate) = predicate {
                    self.written_bounds(&mut predicate.bounds, None);
                }
            }
        }
        generics
    }

    fn function(
        &mut self,
        signature: &syn::Signature,
        block: &Block,
        function: &Function,
    ) -> (syn::Signature, Block) {
        let needs = self.needs_of(function);
        self.has = needs;
        self.is_handed_on = function.is_handed_on.get();
        self.icon_props.clear();
        self.mark_locals.clear();
        self.hatch_locals.clear();
        self.handed_mark.clear();
        self.scripts.clear();
        self.quoted_texts.clear();
        note_exits(function, block, self.facts);
        let gives_many = function.gives_many.get();
        if function.is_async && (needs.window || needs.app) {
            self.stop(format!("{}: async and needs the window", function.name));
        }
        let mut signature = signature.clone();
        signature.generics = self.generics(&signature.generics);
        let name = self.function_name(function);
        signature.ident = format_ident!("{}", name);
        let mut inputs: Vec<FnArg> = Vec::new();
        let mut typed = Vec::new();
        let mut position = 0;
        for input in &signature.inputs {
            let FnArg::Typed(input) = input else {
                inputs.push(input.clone());
                continue;
            };
            let parameter = &function.parameters[position];
            let kind = parameter.kind;
            position += 1;
            if parameter.is_mark.get() {
                continue;
            }
            if parameter.is_kept.get() {
                self.stop(format!("{}: draws again what it is given", function.name));
            }
            let mut input = input.clone();
            input.attrs.clear();
            *input.ty = self.written_type(&input.ty, Some(kind));
            self.rewrite_pattern(&mut input.pat);
            typed.push(input);
        }
        let scripted = self.scripted(function, block);
        let mut written = scripted.unwrap_or_else(|| self.rewritten(block));
        let names = self.names_of(&typed);
        spell_out_theme(&mut written, &names);
        owned::settle(&mut written, &self.tracked, &names);
        owned::drop_unused(&mut written);
        if needs.window {
            let is_used = mentions(&written, "window");
            inputs.push(match is_used {
                true => syn::parse_quote!(window: &mut Window),
                false => syn::parse_quote!(_window: &mut Window),
            });
        }
        if needs.app {
            let is_used = mentions(&written, "cx");
            inputs.push(match is_used {
                true => syn::parse_quote!(cx: &mut App),
                false => syn::parse_quote!(_cx: &mut App),
            });
        }
        for mut input in typed {
            hide_unused(&mut input.pat, &written);
            inputs.push(FnArg::Typed(input));
        }
        signature.inputs = inputs.into_iter().collect();
        signature.output = match (gives_many, function.gives_shapes.get()) {
            (true, _) => syn::parse_quote!(-> Roots),
            (_, true) => syn::parse_quote!(-> Shapes),
            _ => self.returned_type(&signature.output, function.result),
        };
        let draws = ["Look", "theme", "rems", "px"];
        if draws.into_iter().any(|name| mentions(&written, name)) {
            signature.constness = None;
        }
        (signature, written)
    }

    /// The body, written a second time once the locals drawn again later are known.
    fn rewritten(&mut self, source: &Block) -> Block {
        self.drawn_locals.clear();
        let mut body = source.clone();
        self.rewrite_block(&mut body);
        if !self.drawn_locals.is_empty() {
            body = source.clone();
            self.rewrite_block(&mut body);
        }
        body
    }

    /// `use_context_provider(|| value)` is `provide(value, root)` around what the component draws.
    fn provide(&mut self, value: Expr, body: &mut Block, function: &Function) {
        let mut returns = Returns::default();
        returns.visit_block(body);
        if returns.is_found {
            self.stop("a context given below, with several exits");
        }
        let Some(Stmt::Expr(root, None)) = body.stmts.pop() else {
            self.stop("a context given below, around nothing");
            return;
        };
        let value = self.expr(&value);
        body.stmts.push(syn::parse_quote!(let root = #root;));
        let root = match function.gives_many.get() {
            true => syn::parse_quote!(root.provided(#value)),
            false => syn::parse_quote!(provide(#value, root)),
        };
        body.stmts.push(Stmt::Expr(root, None));
    }

    fn names_of(&self, inputs: &[syn::PatType]) -> Vec<String> {
        let mut names = Vec::new();
        for input in inputs {
            if let Pat::Ident(found) = &*input.pat {
                names.push(found.ident.to_string());
            }
        }
        names
    }

    fn component_item(&mut self, item: &syn::ItemFn, function: &Function) -> TokenStream {
        self.is_handed_on = false;
        self.has = Needs {
            window: true,
            app: true,
        };
        self.icon_props.clear();
        self.mark_locals.clear();
        self.hatch_locals.clear();
        self.handed_mark.clear();
        self.scripts.clear();
        self.quoted_texts.clear();
        note_exits(function, &item.block, self.facts);
        let keeps_children = function
            .parameters
            .iter()
            .any(|given| given.name == "children" && given.is_kept.get());
        self.children_name = (!keeps_children).then(|| "children".to_string());
        self.kept_names.clear();
        self.has_class = function
            .parameters
            .iter()
            .any(|given| given.name == "class");
        let mut props: Vec<(Prop, &Property)> = Vec::new();
        let carries_mark = carries_mark(function);
        for property in &function.parameters {
            let is_carried = property.is_mark.get() || self.is_mounted_handler(property);
            if carries_mark && is_carried {
                self.handed_mark.push(property.name.clone());
                continue;
            }
            if property.is_attributes {
                self.stop("a component that takes any attribute");
                continue;
            }
            let prop = Prop::of(property, self.types);
            let is_kept = matches!(prop.shape, Shape::Kept);
            if is_kept {
                self.kept_names
                    .insert(property.name.clone(), local_name(&prop));
            }
            let is_owned = is_kept || self.became_owned(property.kind);
            if is_owned {
                self.tracked.insert(local_name(&prop));
            }
            props.push((prop, property));
        }
        let mut body = (*item.block).clone();
        let given_below = given_below(&mut body);
        body = self.rewritten(&body);
        for value in given_below.into_iter().rev() {
            self.provide(value, &mut body, function);
        }
        let names: Vec<String> = props.iter().map(|(prop, _)| local_name(prop)).collect();
        spell_out_theme(&mut body, &names);
        owned::settle(&mut body, &self.tracked, &names);
        owned::drop_unused(&mut body);
        self.children_name = None;
        self.kept_names.clear();
        for (prop, _) in props.iter().rev() {
            let field = raw_ident(&local_name(prop));
            if prop.is_followed && mentions(&body, &local_name(prop)) {
                let follow = syn::parse_quote!(let #field = use_latest(window, cx, #field););
                body.stmts.insert(0, follow);
            }
        }

        let name = &item.sig.ident;
        let visibility = &item.vis;
        let attributes = kept_attributes(&item.attrs);
        let generics = self.generics(&item.sig.generics);
        let (bounds, given, clause) = generics.split_for_impl();
        let mut fields = Vec::new();
        let mut required = Vec::new();
        let mut firsts = Vec::new();
        let mut builders: Vec<TokenStream> = Vec::new();
        let mut taken: Vec<TokenStream> = Vec::new();
        let mut has_children = false;
        let mut has_unread = false;
        if carries_mark {
            fields.push(quote!(probes: Vec<AnyElement>));
            firsts.push(quote!(probes: Vec::new()));
            taken.push(quote!(probes));
            builders.push(quote!(
                /// What measures or watches the element for its caller.
                pub fn probe(mut self, probe: impl IntoElement) -> Self {
                    self.probes.push(probe.into_any_element());
                    self
                }
            ));
        }
        for (prop, property) in &props {
            let field = raw_ident(&local_name(prop));
            let apart = format!("own_{}", local_name(prop).trim_start_matches("r#"));
            let is_apart = self.local_look(&property.name) == apart && mentions(&body, &apart);
            let is_read = is_apart || mentions(&body, &local_name(prop));
            has_unread |= !is_read;
            if is_read {
                let is_changed = is_reassigned(&item.sig, &property.name, self.types, prop);
                let apart = raw_ident(&apart);
                taken.push(match (is_apart, is_changed) {
                    (true, true) => quote!(#field: mut #apart),
                    (true, false) => quote!(#field: #apart),
                    (false, true) => quote!(mut #field),
                    (false, false) => quote!(#field),
                });
            }
            if prop.is_children() {
                has_children = true;
                fields.push(quote!(children: Vec<AnyElement>));
                firsts.push(quote!(children: Vec::new()));
                continue;
            }
            let ty = self.field_type(prop, property);
            fields.push(quote!(#field: #ty));
            if prop.is_required(property, self.types) {
                let (argument, value) = self.argument(prop, property, &field);
                required.push(argument);
                firsts.push(field_value(&field, value));
                continue;
            }
            let first = self.first_value(prop, property);
            firsts.push(quote!(#field: #first));
            builders.push(self.builder(prop, property, &field));
        }
        let blank = format_ident!("{}", BLANK);
        let mut methods = vec![quote!(
            #[track_caller]
            pub fn new(#(#required),*) -> Self {
                Self { key: Key::here(), #(#firsts),* }
            }
        )];
        for builder in builders {
            methods.push(quote!(#blank! {}));
            methods.push(builder);
        }
        let window = named_or_ignored(&body, "window");
        let app = named_or_ignored(&body, "cx");
        let takes_nothing = taken.is_empty();
        let opening = match takes_nothing {
            true => TokenStream::new(),
            false => quote!(let Self { #(#taken,)* .. } = self; #blank!();),
        };
        let statements = &body.stmts;
        let gives_many = function.gives_many.get();
        let maker = match gives_many {
            true => format_ident!("roots"),
            false => format_ident!("component"),
        };
        let made = match generics.params.is_empty() {
            true => quote!(#maker!(#name);),
            false => {
                let params = &generics.params;
                quote!(#maker!([#params] #name #given);)
            }
        };
        let (kind, method, output) = match gives_many {
            true => (quote!(RenderRoots), quote!(render_roots), quote!(Roots)),
            false => (quote!(RenderOnce), quote!(render), quote!(impl IntoElement)),
        };
        let is_shown = is_public(&item.vis);
        let may_rest = is_shown || has_unread;
        let unused = may_rest.then(|| quote!(#[allow(dead_code)]));
        let unread = has_unread.then(|| quote!(#[allow(dead_code)]));
        let has_no_argument = required.is_empty();
        let has_plain_new = is_shown && has_no_argument;
        let rested = has_plain_new.then(|| match generics.params.is_empty() {
            true => quote!(ndekoui_gpui::default_new!(#name);),
            false => {
                let params = &generics.params;
                quote!(ndekoui_gpui::default_new!([#params] #name #given);)
            }
        });
        let gap = blank_item();
        let parent = has_children.then(|| {
            quote!(
                #gap
                impl #bounds ParentElement for #name #given #clause {
                    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                        self.children.extend(elements);
                    }
                }
            )
        });
        quote!(
            #(#attributes)*
            #unread
            #visibility struct #name #generics #clause {
                key: Key,
                #(#fields,)*
            }
            #gap
            #made
            #rested
            #gap
            #unused
            impl #bounds #name #given #clause {
                #(#methods)*
            }
            #parent
            #gap
            impl #bounds #kind for #name #given #clause {
                fn #method(self, #window: &mut Window, #app: &mut App) -> #output {
                    #opening
                    #(#statements)*
                }
            }
        )
    }

    pub(super) fn is_mounted_handler(&self, property: &Property) -> bool {
        let handler = self.types.argument(property.kind, "Option");
        let handler = handler.unwrap_or(property.kind);
        let given = self.types.argument(handler, "Callback");
        given.is_some_and(|given| self.types.is_named(given, "MountedEvent"))
    }

    /// The type a prop is kept with.
    fn field_type(&mut self, prop: &Prop, property: &Property) -> syn::Type {
        if prop.is_followed {
            let inner = option_inside(&property.written);
            return self.written_type(&inner, None);
        }
        if matches!(prop.shape, Shape::Kept) {
            return match prop.is_optional || prop.is_option_given {
                true => syn::parse_quote!(Option<Drawing>),
                false => syn::parse_quote!(Drawing),
            };
        }
        if matches!(prop.shape, Shape::Look) && !prop.is_optional && !prop.is_option_given {
            let is_held = self.types.text_kind(prop.kind) == Some(TextKind::Given);
            if !is_held {
                return syn::parse_quote!(Look);
            }
        }
        self.written_type(&property.written, Some(prop.kind))
    }

    /// The type a builder takes, and the value it keeps.
    fn taken(&mut self, prop: &Prop, property: &Property, name: &Ident) -> (TokenStream, Expr) {
        let bare = match prop.is_optional {
            true => option_inside(&property.written),
            false => (*property.written).clone(),
        };
        if prop.is_followed {
            let inner = option_inside(&property.written);
            let inner = self.written_type(&inner, None);
            return (quote!(#inner), syn::parse_quote!(#name));
        }
        match &prop.shape {
            Shape::Children | Shape::Drawn if !prop.is_option_given => (
                quote!(impl IntoElement),
                syn::parse_quote!(#name.into_any_element()),
            ),
            Shape::Kept => (quote!(impl Into<Drawing>), syn::parse_quote!(#name.into())),
            Shape::Words if !prop.is_option_given => {
                (quote!(impl Into<String>), syn::parse_quote!(#name.into()))
            }
            Shape::Look if !prop.is_option_given => {
                let written = self.written_type(&bare, Some(prop.inner));
                (quote!(#written), syn::parse_quote!(#name))
            }
            Shape::Handler { input, output } => {
                let (input, output) = (*input, *output);
                let inputs = handler_types(&bare);
                let given = match inputs.first() {
                    Some(written) => self.written_type(written, Some(input)),
                    None => syn::parse_quote!(()),
                };
                let value = syn::parse_quote!(Callback::new(#name));
                if is_unit(self.types, output) {
                    return (quote!(impl Fn(#given) + 'static), value);
                }
                let made = match inputs.get(1) {
                    Some(written) => self.written_type(written, Some(output)),
                    None => syn::parse_quote!(()),
                };
                (quote!(impl Fn(#given) -> #made + 'static), value)
            }
            Shape::Into => {
                let written = self.written_type(&bare, Some(prop.inner));
                (quote!(impl Into<#written>), syn::parse_quote!(#name.into()))
            }
            _ => {
                let written = self.written_type(&bare, Some(prop.inner));
                (quote!(#written), syn::parse_quote!(#name))
            }
        }
    }

    fn argument(&mut self, prop: &Prop, property: &Property, name: &Ident) -> (TokenStream, Expr) {
        let (ty, value) = self.taken(prop, property, name);
        (quote!(#name: #ty), value)
    }

    fn builder(&mut self, prop: &Prop, property: &Property, field: &Ident) -> TokenStream {
        let made = match event_builder(&prop.name) {
            Some(builder) => builder.to_string(),
            None => prop.name.clone(),
        };
        let name = raw_ident(&made);
        let (ty, value) = self.taken(prop, property, &name);
        let value: Expr = match prop.is_optional {
            true => syn::parse_quote!(Some(#value)),
            false => value,
        };
        quote!(
            pub fn #name(mut self, #name: #ty) -> Self {
                self.#field = #value;
                self
            }
        )
    }

    /// What a prop is worth when nobody gives it.
    pub(super) fn first_value(&mut self, prop: &Prop, property: &Property) -> Expr {
        if let Some(default) = &property.default {
            return self.default_value(prop, default);
        }
        if prop.is_optional || prop.is_option_given {
            return syn::parse_quote!(None);
        }
        match &prop.shape {
            Shape::Look => {
                let is_held = self.types.text_kind(prop.kind) == Some(TextKind::Given);
                match is_held {
                    true => syn::parse_quote!(Look::new),
                    false => syn::parse_quote!(Look::new()),
                }
            }
            Shape::Drawn => syn::parse_quote!(Empty.into_any_element()),
            Shape::Kept => syn::parse_quote!(Drawing::default()),
            Shape::Words => syn::parse_quote!(String::new()),
            Shape::Handler { .. } => syn::parse_quote!(Callback::new(|_| {})),
            _ => self.zero(prop.kind),
        }
    }

    fn zero(&mut self, kind: Type) -> Expr {
        match self.types.node(kind) {
            Node::Text(TextKind::Owned, _) => syn::parse_quote!(String::new()),
            Node::Text(..) => syn::parse_quote!(""),
            Node::Data(name, _) => match &**name {
                "bool" => syn::parse_quote!(false),
                "f64" | "f32" => syn::parse_quote!(0.0),
                "usize" | "isize" | "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" => {
                    syn::parse_quote!(0)
                }
                "Vec" => syn::parse_quote!(Default::default()),
                _ => syn::parse_quote!(Default::default()),
            },
            _ => syn::parse_quote!(Default::default()),
        }
    }

    fn default_value(&mut self, prop: &Prop, default: &Expr) -> Expr {
        if matches!(prop.shape, Shape::Look) {
            let role = self.types.role_of(prop.inner);
            let given = match default {
                Expr::MethodCall(call) if call.method == "to_string" => &*call.receiver,
                other => other,
            };
            let text = match given {
                Expr::Lit(literal) => match &literal.lit {
                    syn::Lit::Str(text) => Some(text.value()),
                    _ => None,
                },
                _ => None,
            };
            let Some(text) = text else {
                return self.stopped(format!("the default of a look: {}", text_of(default)));
            };
            return self.literal_look(&text, role);
        }
        match (&prop.shape, default) {
            (Shape::Words, Expr::Lit(_)) => syn::parse_quote!(#default.to_string()),
            _ => self.expr(default),
        }
    }
}

fn field_value(field: &Ident, value: Expr) -> TokenStream {
    let is_same = *field == text_of(&value);
    match is_same {
        true => quote!(#field),
        false => quote!(#field: #value),
    }
}

/// The name of a prop inside the body.
fn local_name(prop: &Prop) -> String {
    prop.name.trim_start_matches("r#").to_string()
}

fn named_or_ignored(body: &Block, name: &str) -> Ident {
    match mentions(body, name) {
        true => format_ident!("{}", name),
        false => format_ident!("_"),
    }
}

/// `mut value: i32`, which stays so unless it is a handle.
fn is_reassigned(signature: &syn::Signature, name: &str, types: &Types, prop: &Prop) -> bool {
    let is_handle = types.is_named(prop.kind, "Signal") || types.is_named(prop.kind, "CopyValue");
    if is_handle {
        return false;
    }
    signature.inputs.iter().any(|input| {
        let FnArg::Typed(input) = input else {
            return false;
        };
        let Pat::Ident(pattern) = &*input.pat else {
            return false;
        };
        pattern.mutability.is_some() && pattern.ident == name
    })
}

fn last_arguments(written: &syn::Type) -> Vec<syn::Type> {
    let syn::Type::Path(path) = written else {
        return Vec::new();
    };
    let Some(last) = path.path.segments.last() else {
        return Vec::new();
    };
    let syn::PathArguments::AngleBracketed(arguments) = &last.arguments else {
        return Vec::new();
    };
    let mut types = Vec::new();
    for argument in &arguments.args {
        if let syn::GenericArgument::Type(found) = argument {
            types.push(found.clone());
        }
    }
    types
}

fn option_inside(written: &syn::Type) -> syn::Type {
    let first = last_arguments(written).into_iter().next();
    first.unwrap_or_else(|| written.clone())
}

/// `EventHandler<A>` and `Callback<A, R>`.
fn handler_types(written: &syn::Type) -> Vec<syn::Type> {
    last_arguments(written)
}

fn hide_unused(pattern: &mut Pat, body: &Block) {
    let Pat::Ident(named) = pattern else {
        return;
    };
    let name = named.ident.to_string();
    let is_hidden = name.starts_with('_') || mentions(body, &name);
    if !is_hidden {
        named.ident = format_ident!("_{}", name);
        named.mutability = None;
    }
}

#[derive(Default)]
struct Returns {
    is_found: bool,
}

impl<'a> Visit<'a> for Returns {
    fn visit_expr_return(&mut self, _: &'a syn::ExprReturn) {
        self.is_found = true;
    }

    fn visit_expr_closure(&mut self, _: &'a syn::ExprClosure) {}

    fn visit_expr_async(&mut self, _: &'a syn::ExprAsync) {}
}

/// `fn run_on_field(script: &str, id: &str)`: its callers say what the script does.
fn runs_what_it_is_given(signature: &syn::Signature, block: &Block) -> bool {
    let body = text_of(block);
    if !body.contains("eval (") {
        return false;
    }
    signature.inputs.iter().any(|input| {
        let FnArg::Typed(input) = input else {
            return false;
        };
        let name = text_of(&input.pat);
        SCRIPT_NAMES.contains(&name.as_str())
    })
}

/// Takes the `use_context_provider(|| value);` lines out of a body.
fn given_below(body: &mut Block) -> Vec<Expr> {
    let mut given = Vec::new();
    body.stmts.retain(|statement| {
        let Stmt::Expr(Expr::Call(call), Some(_)) = statement else {
            return true;
        };
        let is_provider = text_of(&call.func).ends_with("use_context_provider");
        let Some(Expr::Closure(closure)) = call.args.first() else {
            return true;
        };
        if is_provider {
            given.push((*closure.body).clone());
        }
        !is_provider
    });
    given
}
