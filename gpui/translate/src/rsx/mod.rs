//! Reads the Dioxus items and writes the GPUI ones.

mod facts;
mod files;
mod imports;
mod index;
mod infer;
mod markup;
mod methods;
mod pieces;
mod read_data;
mod report;
mod twins;
mod types;
mod unbound;
mod write;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::{ImplItem, Item};

use facts::Facts;
use files::{Source, WRITTEN, is_shared, item_of};
use imports::{Found, imports_of};
use index::{Entry, Index};
use infer::{Calls, Reader};
use pieces::ByHand;
use report::Report;
use twins::Twins;
use types::Types;
use write::{
    File, Piece, Rules, draws_many, draws_shapes, note_panics, pieces_of, print, words_of,
};

#[derive(Default)]
pub struct Options {
    /// The places to look at, all of them when empty.
    pub only: Vec<String>,
    pub writes: bool,
    /// Lists what stops each item.
    pub explains: bool,
}

impl Options {
    fn takes(&self, item: &str) -> bool {
        self.only.is_empty()
            || self
                .only
                .iter()
                .any(|start| item.starts_with(start.as_str()))
    }
}

struct Read {
    source: Source,
    file: syn::File,
    facts: Facts,
}

impl Read {
    fn is_written(&self) -> bool {
        let folder = self.source.place.split('/').next().unwrap_or("");
        WRITTEN.contains(&folder)
    }
}

/// A file on its way out.
struct Draft {
    place: String,
    module: String,
    item: String,
    docs: Vec<syn::Attribute>,
    modules: Vec<Item>,
    imports: Vec<Found>,
    pieces: Vec<Piece>,
}

impl Draft {
    /// The file that gives the item its component.
    fn is_main(&self) -> bool {
        is_main_place(&self.place)
    }
}

fn is_main_place(place: &str) -> bool {
    let stem = place.trim_end_matches(".rs");
    let stem = stem.strip_suffix("/mod").unwrap_or(stem);
    stem == item_of(place)
}

/// The names of an item that GPUI's own code takes here, and what stands for them.
const TAKEN: &[(&str, &str)] = &[
    ("Look", "Appearance"),
    ("App", "AppEntry"),
    ("Role", "RoleName"),
];

/// The folder whose files share the names an item declares.
fn scope_of(source: &Source) -> Option<PathBuf> {
    let steps: Vec<&str> = source.place.split('/').collect();
    let depth = match steps.first() {
        Some(&"components") => 2,
        Some(&"blocks" | &"templates") => 3,
        _ => return None,
    };
    let below = steps.len().checked_sub(depth)?;
    source.path.ancestors().nth(below).map(Path::to_path_buf)
}

/// Whether a file of the item declares this name.
fn declares(folder: &Path, name: &str) -> bool {
    let kinds = ["struct", "enum", "type"];
    files::rust_files(folder).iter().any(|path| {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let is_declared = |kind: &str| {
            let start = format!("{kind} {name}");
            text.match_indices(&start).any(|(at, _)| {
                let next = text[at + start.len()..].chars().next();
                next.is_some_and(|next| !next.is_alphanumeric())
            })
        };
        kinds.into_iter().any(is_declared)
    })
}

fn parse(source: &Source) -> Result<syn::File, String> {
    let text = std::fs::read_to_string(&source.path).map_err(|error| error.to_string())?;
    let mut renames = Vec::new();
    // The pages a pagination shows are a `window` too: that name is the one of GPUI here.
    if text.contains("let window =") {
        renames.push(("window", "page_window"));
    }
    let scope = scope_of(source);
    for (name, given) in TAKEN {
        let is_named = text.contains(name);
        let is_own = is_named && scope.as_deref().is_some_and(|scope| declares(scope, name));
        if is_own {
            renames.push((name, given));
        }
    }
    let file = match renames.is_empty() {
        true => syn::parse_file(&text),
        false => text.parse().map_err(syn::Error::from).and_then(|code| {
            let code = renamed(code, &renames);
            syn::parse2(code)
        }),
    };
    file.map_err(|error| format!("{}: {error}", source.path.display()))
}

fn renamed(code: TokenStream, renames: &[(&str, &str)]) -> TokenStream {
    let tokens = code.into_iter().map(|token| match token {
        TokenTree::Ident(name) => {
            let found = renames.iter().find(|(old, _)| name == old);
            let given = found.map(|(_, given)| proc_macro2::Ident::new(given, name.span()));
            TokenTree::Ident(given.unwrap_or(name))
        }
        TokenTree::Group(group) => {
            let inner = renamed(group.stream(), renames);
            let mut renamed = proc_macro2::Group::new(group.delimiter(), inner);
            renamed.set_span(group.span());
            TokenTree::Group(renamed)
        }
        other => other,
    });
    tokens.collect()
}

fn sources_of(root: &Path) -> Vec<Source> {
    let registry = root.join("registry/dioxus");
    let mut sources = files::crate_sources(&root.join("crates/core/src"), "ndekoui_core");
    sources.extend(files::crate_sources(
        &root.join("crates/dioxus/src"),
        "ndekoui_dioxus",
    ));
    sources.extend(files::registry_sources(&registry));
    sources
}

pub fn run(root: &Path, options: &Options) -> Result<(), String> {
    let mut types = Types::default();
    let mut index = Index::default();
    let mut reads = Vec::new();
    for source in sources_of(root) {
        let file = parse(&source)?;
        index.declare(&source.module, &file, &mut types);
        reads.push(Read {
            source,
            file,
            facts: Facts::default(),
        });
    }
    for read in &reads {
        index.describe(&read.source.module, &read.file, &mut types);
    }
    let twins = Twins::read(root);
    let item_modules = reads.iter().filter(|read| read.is_written());
    let item_modules: HashSet<String> = item_modules
        .map(|read| read.source.module.clone())
        .collect();
    for function in &index.functions {
        let module = function
            .id
            .rsplit_once("::")
            .map_or("", |(module, _)| module);
        if item_modules.contains(module) {
            continue;
        }
        if let Some(output) = twins.output_of(&function.id) {
            types.becomes(function.result, output);
        }
    }
    let mut calls = Calls::default();
    for read in &mut reads {
        let is_registry = !read.source.place.is_empty();
        if !is_registry {
            continue;
        }
        let module = &read.source.module;
        let mut reader = Reader::new(&index, &mut types, &mut read.facts, &mut calls, module);
        reader.read_file(&read.file);
    }
    types.settle();
    index.weigh(&types);
    let by_hand = ByHand::read(root)?;
    follow_marks(&calls);
    follow_kept(&index, &twins, &calls);
    loop {
        let mut has_changed = false;
        for read in reads.iter_mut().filter(|read| read.is_written()) {
            has_changed |= count_roots(&index, &by_hand, &types, read);
        }
        if !has_changed {
            break;
        }
    }
    hand_the_window(&index, &twins, &by_hand, &calls);
    let read_data = read_data::read(reads.iter().map(|read| &read.file), root);
    let written = reads.iter().filter(|read| read.is_written());
    let written: HashSet<String> = written.map(|read| read.source.module.clone()).collect();
    let texts = texts_of(&reads);
    let scripts = scripts_of(&texts);
    let handed_marks = handed_marks_of(&index, &reads);
    let rules = Rules {
        scripts: &scripts,
        texts: &texts,
        handed_marks: &handed_marks,
        index: &index,
        twins: &twins,
        read_data: &read_data.names,
        searched: &read_data.searched,
        written: &written,
        by_hand: &by_hand,
    };
    let mut drafts = Vec::new();
    note_panics();
    for read in &mut reads {
        if read.is_written() {
            drafts.push(draft_of(&rules, &mut types, read));
        }
    }
    let _ = std::panic::take_hook();
    let mut report = Report::default();
    finish(root, options, &rules, drafts, &mut report)?;
    report.print(options.explains);
    Ok(())
}

/// The methods that do nothing but hand a mark on to fields of their own.
fn handed_marks_of(index: &Index, reads: &[Read]) -> HashMap<String, Vec<(String, String)>> {
    let mut handed = HashMap::new();
    for read in reads.iter().filter(|read| read.is_written()) {
        for item in &read.file.items {
            let Item::Impl(item) = item else {
                continue;
            };
            let syn::Type::Path(path) = &*item.self_ty else {
                continue;
            };
            let entry = index.resolve(&read.source.module, &index::steps_of(&path.path));
            let Some(Entry::Type(definition)) = entry else {
                continue;
            };
            for inner in &item.items {
                let ImplItem::Fn(method) = inner else {
                    continue;
                };
                if let Some(fields) = marks_in(&method.block) {
                    let name = format!("{}::{}", definition.id, method.sig.ident);
                    handed.insert(name, fields);
                }
            }
        }
    }
    handed
}

fn marks_in(block: &syn::Block) -> Option<Vec<(String, String)>> {
    let mut fields = Vec::new();
    for statement in &block.stmts {
        let syn::Stmt::Expr(syn::Expr::MethodCall(call), _) = statement else {
            return None;
        };
        let method = call.method.to_string();
        let is_mark =
            method.ends_with("mark") || matches!(method.as_str(), "on_mounted" | "measure");
        let syn::Expr::Field(field) = &*call.receiver else {
            return None;
        };
        let is_own = matches!(&*field.base, syn::Expr::Path(path) if path.path.is_ident("self"));
        let syn::Member::Named(name) = &field.member else {
            return None;
        };
        if !(is_mark && is_own) {
            return None;
        }
        fields.push((name.to_string(), method));
    }
    let is_empty = fields.is_empty();
    (!is_empty).then_some(fields)
}

/// The constants that hold a plain text.
fn texts_of(reads: &[Read]) -> HashMap<String, String> {
    let mut texts = HashMap::new();
    for read in reads {
        for item in &read.file.items {
            let Item::Const(item) = item else {
                continue;
            };
            let syn::Expr::Lit(literal) = &*item.expr else {
                continue;
            };
            let syn::Lit::Str(text) = &literal.lit else {
                continue;
            };
            texts.insert(
                format!("{}::{}", read.source.module, item.ident),
                text.value(),
            );
        }
    }
    texts
}

/// The ones that hold a script of the page.
fn scripts_of(texts: &HashMap<String, String>) -> HashMap<String, String> {
    let is_script = |text: &str| {
        ["document.", "dioxus.", "navigator."]
            .iter()
            .any(|word| text.contains(word))
    };
    let scripts = texts.iter().filter(|(_, text)| is_script(text));
    scripts
        .map(|(id, text)| (id.clone(), text.clone()))
        .collect()
}

/// The parameters that only ever receive a mark.
fn follow_marks(calls: &Calls) {
    let is_mark = |given: &infer::Marked| {
        let from = given.from.as_ref();
        let from = from
            .and_then(|(caller, name)| caller.parameters.iter().find(|found| found.name == *name));
        given.is_mark || from.is_some_and(|from| from.is_mark.get())
    };
    loop {
        let mut has_changed = false;
        for given in &calls.marks {
            let Some(parameter) = given.function.parameters.get(given.position) else {
                continue;
            };
            let is_new = is_mark(given) && !parameter.is_mark.replace(true);
            has_changed |= is_new;
        }
        if !has_changed {
            break;
        }
    }
}

/// The drawn props that are drawn again later: those kept in a struct, or handed to one that is.
fn follow_kept(index: &Index, twins: &Twins, calls: &Calls) {
    let is_kept = |function: &index::Function, name: &str| {
        if twins.is_by_hand(&function.module) {
            return name == "children" && twins.draws_again(&function.id);
        }
        let mut parameters = function.parameters.iter();
        parameters.any(|found| found.name == name && found.is_kept.get())
    };
    for function in &index.functions {
        if is_kept(function, "children") {
            set_kept(function, "children");
        }
    }
    loop {
        let mut has_changed = false;
        for kept in &calls.kept {
            let holds = match &kept.when {
                None => true,
                Some((function, name)) => is_kept(function, name),
            };
            has_changed |= holds && set_kept(&kept.function, &kept.name);
        }
        if !has_changed {
            return;
        }
    }
}

fn set_kept(function: &index::Function, name: &str) -> bool {
    let mut parameters = function.parameters.iter();
    let found = parameters.find(|found| found.name == name);
    found.is_some_and(|found| !found.is_kept.replace(true))
}

/// Which functions take the window and the app: those that call one that does.
fn hand_the_window(index: &Index, twins: &Twins, by_hand: &ByHand, calls: &Calls) {
    let mut known = HashSet::new();
    for function in &index.functions {
        if let Some(needs) = by_hand.needs.get(&function.id) {
            function.needs_window.set(needs.window);
            function.needs_app.set(needs.app);
            known.insert(function.id.clone());
        }
    }
    for function in &index.functions {
        if !twins.is_by_hand(&function.module) {
            continue;
        }
        if let Some(needs) = twins.needs_of(&function.id) {
            function.needs_window.set(needs.window);
            function.needs_app.set(needs.app);
            known.insert(function.id.clone());
        }
    }
    loop {
        let mut has_changed = false;
        for (caller, callee) in &calls.edges {
            let is_list = callee.gives_many.get();
            let is_element = callee.is_component && !is_list && !callee.gives_shapes.get();
            if known.contains(&caller.id) || is_element {
                continue;
            }
            let is_lazy = caller.is_handed_on.get();
            if callee.is_component && is_lazy {
                continue;
            }
            let draws_here = callee.is_component && is_list && !is_lazy;
            let window = caller.needs_window.get() || callee.needs_window.get() || draws_here;
            let app = caller.needs_app.get() || callee.needs_app.get() || draws_here;
            has_changed |= caller.needs_window.replace(window) != window;
            has_changed |= caller.needs_app.replace(app) != app;
        }
        if !has_changed {
            return;
        }
    }
}

/// Whether something new was learnt.
fn count_roots(index: &Index, by_hand: &ByHand, types: &Types, read: &mut Read) -> bool {
    let module = read.source.module.clone();
    let is_main = is_main_place(&read.source.place);
    let mut has_changed = false;
    for item in &read.file.items {
        match item {
            Item::Fn(item) => {
                let entry = index.resolve(&module, &[item.sig.ident.to_string()]);
                if let Some(Entry::Function(function)) = entry {
                    let is_entry = is_main && function.is_component && index::is_public(&item.vis);
                    let pieces = by_hand.of(&module);
                    let name = item.sig.ident.to_string();
                    let is_by_hand = pieces.is_some_and(|pieces| !pieces.named(&name).is_empty());
                    if is_entry || is_by_hand {
                        continue;
                    }
                    let is_drawing = draws_shapes(&function, &item.block, &mut read.facts, types);
                    has_changed |= function.gives_shapes.replace(is_drawing) != is_drawing;
                    if is_drawing {
                        continue;
                    }
                    let is_many = draws_many(&function, &item.block, &mut read.facts, types);
                    has_changed |= function.gives_many.replace(is_many) != is_many;
                }
            }
            Item::Impl(item) => {
                let syn::Type::Path(path) = &*item.self_ty else {
                    continue;
                };
                let entry = index.resolve(&module, &index::steps_of(&path.path));
                let Some(Entry::Type(definition)) = entry else {
                    continue;
                };
                for inner in &item.items {
                    let ImplItem::Fn(method) = inner else {
                        continue;
                    };
                    let name = method.sig.ident.to_string();
                    let known = definition.methods.borrow().get(&name).cloned();
                    if let Some(function) = known {
                        let is_many = draws_many(&function, &method.block, &mut read.facts, types);
                        has_changed |= function.gives_many.replace(is_many) != is_many;
                    }
                }
            }
            _ => {}
        }
    }
    has_changed
}

fn draft_of(rules: &Rules, types: &mut Types, read: &mut Read) -> Draft {
    let module = read.source.module.clone();
    let mut imports = imports_of(rules, types, &module, &read.file);
    if let Some(pieces) = rules.by_hand.of(&module) {
        imports.extend(pieces.imports.iter().flat_map(imports::written));
    }
    let mut pieces = pieces_of(rules, types, &mut read.facts, &module, &read.file);
    for piece in &mut pieces {
        let mut words = HashSet::new();
        for item in &piece.code {
            words.extend(words_of(item));
        }
        for import in &imports {
            if let Some(missing) = &import.missing
                && words.contains(import.import.shown())
            {
                piece.stops.push(missing.clone());
            }
        }
        for problem in &read.facts.problems {
            piece.stops.push(problem.clone());
        }
    }
    let modules = read.file.items.iter();
    let modules = modules.filter(|item| matches!(item, Item::Mod(item) if item.content.is_none()));
    let docs = read.file.attrs.iter();
    let docs = docs.filter(|attribute| attribute.path().is_ident("doc"));
    Draft {
        place: read.source.place.clone(),
        item: item_of(&read.source.place),
        module,
        docs: docs.cloned().collect(),
        modules: modules.cloned().collect(),
        imports,
        pieces,
    }
}

/// The items each node leans on, through one another.
struct Graph<'a> {
    nodes: HashMap<String, Vec<&'a Piece>>,
}

impl<'a> Graph<'a> {
    fn new(drafts: &'a [Draft]) -> Self {
        let mut nodes: HashMap<String, Vec<&'a Piece>> = HashMap::new();
        for draft in drafts {
            for piece in &draft.pieces {
                nodes.entry(piece.id()).or_default().push(piece);
            }
        }
        Self { nodes }
    }

    fn reasons_of(&self, start: &str) -> BTreeSet<String> {
        let mut reasons = BTreeSet::new();
        let mut seen = HashSet::new();
        let mut waiting = vec![start.to_string()];
        while let Some(id) = waiting.pop() {
            if !seen.insert(id.clone()) {
                continue;
            }
            let Some(pieces) = self.nodes.get(&id) else {
                continue;
            };
            for piece in pieces {
                let stops = piece.stops.iter();
                reasons.extend(stops.map(|reason| report::placed(reason, &id)));
                waiting.extend(piece.uses.iter().cloned());
            }
        }
        reasons
    }
}

fn finish(
    root: &Path,
    options: &Options,
    rules: &Rules,
    drafts: Vec<Draft>,
    report: &mut Report,
) -> Result<(), String> {
    let graph = Graph::new(&drafts);
    let mut stops: HashMap<String, BTreeSet<String>> = HashMap::new();
    for id in graph.nodes.keys() {
        stops.insert(id.clone(), graph.reasons_of(id));
    }
    let mut items: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for draft in &drafts {
        let reasons = items.entry(draft.item.clone()).or_default();
        if !draft.is_main() {
            continue;
        }
        // What the items share is written as far as it goes: who needs the rest is stopped by it.
        let has_clean = draft
            .pieces
            .iter()
            .any(|piece| stops[&piece.id()].is_empty());
        if is_shared(&draft.item) && has_clean {
            continue;
        }
        let has_root = draft.pieces.iter().any(|piece| piece.is_root);
        for piece in &draft.pieces {
            if piece.is_root || !has_root {
                reasons.extend(stops[&piece.id()].iter().cloned());
            }
        }
    }
    for draft in &drafts {
        for piece in &draft.pieces {
            for miss in &piece.misses {
                *report.misses.entry(miss.clone()).or_default() += 1;
            }
        }
    }
    let mut outputs: Vec<(String, String)> = Vec::new();
    for draft in &drafts {
        let is_done = items.get(&draft.item).is_some_and(BTreeSet::is_empty);
        let is_asked = options.takes(&draft.item);
        if !(is_done && is_asked) {
            continue;
        }
        let file = file_of(rules, draft, &stops, &items);
        let is_checked = options.writes || options.explains || !options.only.is_empty();
        if !is_checked {
            continue;
        }
        match print(&file).and_then(|code| checked(&code).map(|()| code)) {
            Ok(code) => outputs.push((draft.place.clone(), code)),
            Err(error) => {
                if options.explains && is_shared(&draft.item) {
                    println!("shared {}: {error}", draft.place);
                }
                if let Some(reasons) = items.get_mut(&draft.item) {
                    reasons.insert(error);
                }
            }
        }
    }
    outputs.retain(|(place, _)| items.get(&item_of(place)).is_some_and(BTreeSet::is_empty));
    report.files = outputs.len();
    for (item, reasons) in items {
        let is_item = !is_shared(&item) && options.takes(&item);
        if is_item {
            report.items.insert(item, reasons);
        }
    }
    if options.writes {
        return save(root, &outputs);
    }
    if !options.only.is_empty() {
        for (place, code) in &outputs {
            println!("// ---- {place}");
            println!("{code}");
        }
    }
    Ok(())
}

fn file_of(
    rules: &Rules,
    draft: &Draft,
    stops: &HashMap<String, BTreeSet<String>>,
    items: &BTreeMap<String, BTreeSet<String>>,
) -> File {
    let is_clean = |piece: &&Piece| stops[&piece.id()].is_empty();
    let kept: Vec<&Piece> = draft.pieces.iter().filter(is_clean).collect();
    let kept = named_somewhere(kept);
    let code: Vec<&Item> = kept.iter().flat_map(|piece| &piece.code).collect();
    let mut declared = HashSet::new();
    for item in &code {
        declared.extend(declared_name(item));
    }
    let modules = draft.modules.iter().filter(|item| {
        let Item::Mod(item) = item else {
            return false;
        };
        let inner = format!("{}::{}", draft.module, item.ident);
        let is_known = rules.written.contains(&inner);
        let owner = format!("{}/{}", draft.item, item.ident);
        is_known && items.get(&owner).is_none_or(BTreeSet::is_empty)
    });
    let imports = imports::needed(&draft.imports, &code, &declared, rules);
    let items = kept.iter().map(|piece| (piece.has_gap, piece.code.clone()));
    File {
        docs: draft.docs.clone(),
        modules: modules.cloned().collect(),
        items: items.collect(),
        imports,
    }
}

/// Without the private items that nothing names any more: the script of a page, for one.
fn named_somewhere(mut kept: Vec<&Piece>) -> Vec<&Piece> {
    loop {
        let count = kept.len();
        let texts: Vec<(&str, HashSet<String>, String)> = kept
            .iter()
            .map(|piece| {
                let code = piece.code.iter().map(|item| item.to_token_stream());
                let code: TokenStream = code.collect();
                (piece.name.as_str(), words_of(&code), code.to_string())
            })
            .collect();
        let shown: HashSet<&str> = kept
            .iter()
            .filter(|piece| piece.code.iter().any(is_shown))
            .map(|piece| piece.name.as_str())
            .collect();
        let is_named = |piece: &Piece| {
            let names: Vec<String> = kept
                .iter()
                .filter(|other| other.name == piece.name)
                .flat_map(|other| other.code.iter().filter_map(declared_name))
                .collect();
            // What a type of another file learns to do here.
            if names.is_empty() {
                return true;
            }
            texts.iter().any(|(owner, words, text)| {
                let is_other = *owner != piece.name;
                let names_it = |name: &String| {
                    let in_a_text = format!("{{{name}");
                    words.contains(name) || text.contains(&in_a_text)
                };
                is_other && names.iter().any(names_it)
            })
        };
        let left: Vec<&Piece> = kept
            .iter()
            .copied()
            .filter(|piece| shown.contains(piece.name.as_str()) || is_named(piece))
            .collect();
        if left.len() == count {
            return left;
        }
        kept = left;
    }
}

fn is_shown(item: &Item) -> bool {
    let visibility = match item {
        Item::Fn(item) => &item.vis,
        Item::Struct(item) => &item.vis,
        Item::Enum(item) => &item.vis,
        Item::Const(item) => &item.vis,
        Item::Static(item) => &item.vis,
        Item::Type(item) => &item.vis,
        Item::Trait(item) => &item.vis,
        _ => return false,
    };
    !matches!(visibility, syn::Visibility::Inherited)
}

fn declared_name(item: &Item) -> Option<String> {
    let name = match item {
        Item::Fn(item) => &item.sig.ident,
        Item::Struct(item) => &item.ident,
        Item::Enum(item) => &item.ident,
        Item::Const(item) => &item.ident,
        Item::Static(item) => &item.ident,
        Item::Type(item) => &item.ident,
        Item::Trait(item) => &item.ident,
        _ => return None,
    };
    Some(name.to_string())
}

/// Traces of the web edition that would not compile, whatever wrote them.
const TRACES: &[&str] = &[
    "Element {",
    "MountedData",
    "MountedEvent",
    "VNode",
    "__own",
    "blank_line_here",
    "dioxus",
    "document::eval",
    "hole_",
    "rsx!",
    "not_translated",
];

fn checked(code: &str) -> Result<(), String> {
    let file = syn::parse_file(code).map_err(|error| format!("translator: {error}"))?;
    if let Some(name) = unbound::unbound_in(&file) {
        return Err(format!("translator: nothing declares {name}"));
    }
    for trace in TRACES {
        if let Some(line) = code.lines().find(|line| names_trace(line, trace)) {
            let line: String = line.trim().chars().take(80).collect();
            return Err(format!("translator: {trace} left in {line}"));
        }
    }
    Ok(())
}

/// The trace as a word of its own, not inside another one or a text.
fn names_trace(line: &str, trace: &str) -> bool {
    let Some(start) = line.find(trace) else {
        return false;
    };
    let before = &line[..start];
    let is_in_text = before.matches('"').count() % 2 == 1;
    let joins = |letter: char| letter.is_alphanumeric() || letter == '_';
    let is_joined = before.ends_with(joins);
    let after = &line[start + trace.len()..];
    let goes_on = !trace.ends_with('_') && after.starts_with(joins);
    let is_comment = line.trim_start().starts_with("//");
    !is_in_text && !is_joined && !goes_on && !is_comment
}

fn protected(root: &Path) -> Result<Vec<String>, String> {
    let list = root.join("gpui/translate/by-hand.txt");
    let list = std::fs::read_to_string(&list).map_err(|error| format!("by-hand.txt: {error}"))?;
    let lines = list.lines().map(str::trim);
    let lines = lines.filter(|line| !line.is_empty() && !line.starts_with('#'));
    Ok(lines.map(str::to_string).collect())
}

fn save(root: &Path, outputs: &[(String, String)]) -> Result<(), String> {
    let registry = root.join("registry/gpui");
    let by_hand = protected(root)?;
    let mut folders: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    let mut written = HashSet::new();
    for (place, code) in outputs {
        let is_protected = by_hand
            .iter()
            .any(|start| place.starts_with(start.as_str()));
        if is_protected {
            continue;
        }
        let path = registry.join(place);
        // Once written, an item is edited by hand: it is never replaced.
        if path.exists() {
            continue;
        }
        write_file(&path, code)?;
        written.insert(PathBuf::from(place));
    }
    for place in &written {
        let mut child = place.with_extension("");
        if child.ends_with("mod") {
            child.pop();
        }
        while let (Some(parent), Some(name)) = (child.parent(), child.file_name()) {
            let is_top = parent.as_os_str().is_empty();
            if is_top {
                break;
            }
            let name = name.to_string_lossy().into_owned();
            folders
                .entry(parent.to_path_buf())
                .or_default()
                .insert(name);
            child = parent.to_path_buf();
        }
    }
    for (folder, names) in folders {
        let own = folder.join("mod.rs");
        if written.contains(&own) {
            continue;
        }
        let path = registry.join(own);
        let mut code = std::fs::read_to_string(&path).unwrap_or_default();
        for name in names {
            let line = format!("pub mod {name};\n");
            if !code.contains(&line) {
                code.push_str(&line);
            }
        }
        write_file(&path, &code)?;
    }
    Ok(())
}

fn write_file(path: &Path, code: &str) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    }
    std::fs::write(path, code).map_err(|error| format!("{}: {error}", path.display()))
}
