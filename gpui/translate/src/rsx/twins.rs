//! What the GPUI side already offers, read from its own files: the builders of the components
//! written by hand, and which functions ask for the window or the app.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use quote::ToTokens;
use syn::{FnArg, ImplItem, Item};

use super::files::{Source, module_of_place, rust_files};

#[derive(Clone, Debug)]
pub enum Slot {
    /// `value: T`
    Plain(String),
    /// `value: impl Into<T>`
    Into(String),
    /// `value: impl Into<Option<T>>`
    IntoOption(String),
    /// `value: impl Fn(A) + 'static`
    Handler(Vec<String>),
    /// `value: impl IntoElement`
    Element,
    /// A builder without a value.
    Flag,
}

#[derive(Clone, Copy, Default)]
pub struct Needs {
    pub window: bool,
    pub app: bool,
}

#[derive(Default)]
pub struct Twins {
    pub builders: HashMap<String, HashMap<String, Slot>>,
    pub needs: HashMap<String, Needs>,
    /// What the functions written by hand give, where that is not what the source gives.
    pub outputs: HashMap<String, String>,
    /// The names given to a kind of callback.
    callbacks: HashSet<String>,
    /// Every name a module gives, as `module::name`.
    pub names: HashSet<String>,
    pub modules: HashSet<String>,
    crate_needs: HashMap<String, Needs>,
    /// The components whose `content` gives a list.
    lists: HashSet<String>,
    /// The shortest module that gives a name, among those an item can import.
    places: HashMap<String, String>,
    reexports: Vec<(String, String)>,
}

impl Twins {
    pub fn read(root: &Path) -> Self {
        let mut twins = Self::default();
        let runtime = root.join("gpui/runtime/src");
        for source in super::files::crate_sources(&root.join("crates/core/src"), "ndekoui_core") {
            twins.read_source(&source);
        }
        for source in super::files::crate_sources(&runtime, "ndekoui_gpui") {
            twins.read_source(&source);
        }
        let registry = root.join("registry/gpui");
        for path in rust_files(&registry) {
            let place = path.strip_prefix(&registry).unwrap_or(&path);
            let place = place.to_string_lossy().replace('\\', "/");
            let is_an_item = ["blocks/", "components/", "templates/"]
                .iter()
                .any(|folder| place.starts_with(folder));
            if is_an_item {
                continue;
            }
            let module = module_of_place(&place);
            let source = Source {
                path,
                place,
                module,
            };
            twins.read_source(&source);
            twins.read_promises(&source);
        }
        twins.follow_reexports();
        twins.sort_places();
        twins
    }

    /// What the files written by hand import from the runtime is there, or is on its way.
    fn read_promises(&mut self, source: &Source) {
        let text = std::fs::read_to_string(&source.path).unwrap_or_default();
        let Ok(file) = syn::parse_file(&text) else {
            return;
        };
        for item in &file.items {
            let Item::Use(item) = item else {
                continue;
            };
            let mut paths = Vec::new();
            spell_out(&item.tree, String::new(), &mut paths);
            for path in paths {
                let is_runtime = path.starts_with("ndekoui_gpui::");
                if is_runtime && !path.ends_with('*') {
                    self.names.insert(path);
                }
            }
        }
    }

    fn sort_places(&mut self) {
        for whole in &self.names {
            let Some((parent, name)) = whole.rsplit_once("::") else {
                continue;
            };
            let is_open = parent.starts_with("ndekoui_gpui")
                || parent.starts_with("crate::components::ui")
                || parent.starts_with("crate::components::core");
            if !is_open || parent.ends_with("prelude") {
                continue;
            }
            let rank = |place: &str| (!place.starts_with("ndekoui_gpui"), place.len());
            let known = self.places.get(name);
            let is_better = known.is_none_or(|known| rank(parent) < rank(known));
            if is_better {
                self.places.insert(name.to_string(), parent.to_string());
            }
        }
    }

    pub fn place_of(&self, name: &str) -> Option<String> {
        self.places.get(name).cloned()
    }

    /// Whether a module gives a name, itself or through the crate under it.
    pub fn gives(&self, module: &str, name: &str) -> bool {
        let is_here = self.names.contains(&format!("{module}::{name}"));
        let is_module = self.modules.contains(&format!("{module}::{name}"));
        if is_here || is_module {
            return true;
        }
        let Some(rest) = module.strip_prefix("ndekoui_gpui::") else {
            return false;
        };
        let is_shared = self.names.contains(&format!("ndekoui_gpui::{rest}"));
        is_shared
            && self
                .names
                .contains(&format!("ndekoui_core::{rest}::{name}"))
    }

    fn read_source(&mut self, source: &Source) {
        let Ok(text) = std::fs::read_to_string(&source.path) else {
            return;
        };
        let Ok(file) = syn::parse_file(&text) else {
            return;
        };
        self.modules.insert(source.module.clone());
        for item in &file.items {
            self.read_item(&source.module, item);
        }
    }

    fn note_output(&mut self, id: &str, signature: &syn::Signature) {
        let syn::ReturnType::Type(_, written) = &signature.output else {
            return;
        };
        let written = written.to_token_stream().to_string();
        let is_other = matches!(written.as_str(), "Hsla" | "bool");
        if is_other {
            self.outputs.insert(short(id).to_string(), written);
        }
    }

    pub fn output_of(&self, id: &str) -> Option<&str> {
        self.outputs.get(short(id)).map(String::as_str)
    }

    pub fn is_callback(&self, written: &str) -> bool {
        written.starts_with("Callback") || self.callbacks.contains(written)
    }

    fn name(&mut self, module: &str, name: &syn::Ident) {
        self.names.insert(format!("{module}::{name}"));
    }

    fn read_item(&mut self, module: &str, item: &Item) {
        match item {
            Item::Fn(item) => {
                self.name(module, &item.sig.ident);
                let id = format!("{module}::{}", item.sig.ident);
                let needs = needs_of(&item.sig);
                let is_public = matches!(item.vis, syn::Visibility::Public(_));
                if is_public {
                    self.note_output(&id, &item.sig);
                }
                self.needs.insert(id, needs);
                let is_crate = module.starts_with("ndekoui_");
                if is_crate {
                    self.crate_needs.insert(item.sig.ident.to_string(), needs);
                }
            }
            Item::Struct(item) => self.name(module, &item.ident),
            Item::Enum(item) => self.name(module, &item.ident),
            Item::Const(item) => self.name(module, &item.ident),
            Item::Static(item) => self.name(module, &item.ident),
            Item::Type(item) => {
                self.name(module, &item.ident);
                let written = item.ty.to_token_stream().to_string();
                if written.starts_with("Callback") {
                    self.callbacks.insert(item.ident.to_string());
                }
            }
            Item::Trait(item) => self.name(module, &item.ident),
            Item::Impl(item) => self.read_impl(module, item),
            Item::Use(item) => {
                let is_shown = super::index::is_public(&item.vis);
                if is_shown {
                    self.read_use(module, &item.tree, String::new());
                }
            }
            Item::Macro(item)
                if item
                    .mac
                    .path
                    .segments
                    .last()
                    .is_some_and(|last| last.ident == "control") =>
            {
                self.read_control(module, item.mac.tokens.clone());
            }
            Item::Macro(item) => {
                // `icons! { PlusIcon = ".."; }`
                for word in item.mac.tokens.clone() {
                    if let proc_macro2::TokenTree::Ident(name) = word {
                        self.name(module, &name);
                    }
                }
            }
            _ => {}
        }
    }

    /// `control! { Chip as "chip" { options { color: Hsla } } }`
    fn read_control(&mut self, module: &str, tokens: proc_macro2::TokenStream) {
        let mut name = None;
        let mut groups = Vec::new();
        for token in tokens {
            match token {
                proc_macro2::TokenTree::Ident(found) if name.is_none() => name = Some(found),
                proc_macro2::TokenTree::Group(group) => groups.push(group.stream()),
                _ => {}
            }
        }
        let Some(name) = name else {
            return;
        };
        self.name(module, &name);
        let owner = format!("{module}::{name}");
        let builders = self.builders.entry(owner).or_default();
        builders.insert("children".to_string(), Slot::Element);
        for (attribute, slot) in attribute_builders() {
            builders.insert(attribute.to_string(), slot);
        }
        let Some(body) = groups.pop() else {
            return;
        };
        let mut section = String::new();
        for token in body {
            match token {
                proc_macro2::TokenTree::Ident(found) => section = found.to_string(),
                proc_macro2::TokenTree::Group(group) => {
                    read_section(&section, group.stream(), builders);
                }
                _ => {}
            }
        }
    }

    fn read_use(&mut self, module: &str, tree: &syn::UseTree, before: String) {
        match tree {
            syn::UseTree::Path(step) => {
                let before = format!("{before}{}::", step.ident);
                self.read_use(module, &step.tree, before);
            }
            syn::UseTree::Name(name) => {
                self.name(module, &name.ident);
                let from = format!("{before}{}", name.ident);
                let shown = format!("{module}::{}", name.ident);
                self.reexports.push((shown, from));
            }
            syn::UseTree::Rename(name) => {
                self.name(module, &name.rename);
                let from = format!("{before}{}", name.ident);
                let shown = format!("{module}::{}", name.rename);
                self.reexports.push((shown, from));
            }
            syn::UseTree::Glob(_) => {
                self.reexports
                    .push((format!("{module}::*"), format!("{before}*")));
            }
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    self.read_use(module, tree, before.clone());
                }
            }
        }
    }

    fn follow_reexports(&mut self) {
        for _ in 0..3 {
            for (shown, from) in self.reexports.clone() {
                let module = shown
                    .rsplit_once("::")
                    .map(|(module, _)| module.to_string());
                let Some(module) = module else {
                    continue;
                };
                let from = spelled(&module, &from);
                if let Some(parent) = from.strip_suffix("::*") {
                    self.copy_all(parent, &module);
                    continue;
                }
                if let Some(needs) = self.needs.get(&from).copied() {
                    self.needs.insert(shown.clone(), needs);
                }
                if let Some(builders) = self.builders.get(&from).cloned() {
                    self.builders.insert(shown.clone(), builders);
                }
            }
        }
    }

    fn copy_all(&mut self, from: &str, to: &str) {
        let start = format!("{from}::");
        let modules: Vec<String> = self
            .modules
            .iter()
            .filter_map(|module| module.strip_prefix(&start))
            .map(|module| format!("{to}::{module}"))
            .collect();
        self.modules.extend(modules);
        let names: Vec<String> = self
            .names
            .iter()
            .filter(|name| name.starts_with(&start))
            .cloned()
            .collect();
        for name in names {
            let short = name[start.len()..].to_string();
            let shown = format!("{to}::{short}");
            if let Some(needs) = self.needs.get(&name).copied() {
                self.needs.insert(shown.clone(), needs);
            }
            if let Some(builders) = self.builders.get(&name).cloned() {
                self.builders.insert(shown.clone(), builders);
            }
            self.names.insert(shown);
        }
    }

    fn read_impl(&mut self, module: &str, item: &syn::ItemImpl) {
        let syn::Type::Path(path) = &*item.self_ty else {
            return;
        };
        let Some(last) = path.path.segments.last() else {
            return;
        };
        let owner = format!("{module}::{}", last.ident);
        let trait_name = item
            .trait_
            .as_ref()
            .and_then(|(_, path, _)| path.segments.last())
            .map(|last| last.ident.to_string());
        if let Some(trait_name) = trait_name {
            if trait_name == "ParentElement" {
                let builders = self.builders.entry(owner).or_default();
                builders.insert("children".to_string(), Slot::Element);
            }
            return;
        }
        for inner in &item.items {
            let ImplItem::Fn(method) = inner else {
                continue;
            };
            let name = method.sig.ident.to_string();
            let name = name.trim_start_matches("r#").to_string();
            let needs = needs_of(&method.sig);
            self.needs.insert(format!("{owner}::{name}"), needs);
            self.note_output(&format!("{owner}::{name}"), &method.sig);
            let is_crate = module.starts_with("ndekoui_");
            if is_crate {
                self.crate_needs
                    .insert(format!("{}::{name}", last.ident), needs);
            }
            let output = method.sig.output.to_token_stream().to_string();
            let gives_itself = output.trim_start_matches("-> ") == "Self";
            let takes_itself = method
                .sig
                .receiver()
                .is_some_and(|found| found.reference.is_none());
            if !(gives_itself && takes_itself) {
                continue;
            }
            let given = method.sig.inputs.iter().nth(1);
            let slot = match given {
                Some(FnArg::Typed(given)) => slot_of(&given.ty),
                _ => Slot::Flag,
            };
            let gives_list = given.is_some_and(|given| {
                let written = given.to_token_stream().to_string();
                written.contains("-> Vec < AnyElement >")
            });
            if gives_list && name == "content" {
                self.lists.insert(owner.clone());
            }
            let builders = self.builders.entry(owner.clone()).or_default();
            builders.insert(name, slot);
        }
    }

    pub fn builders_of(&self, id: &str) -> Option<&HashMap<String, Slot>> {
        self.builders.get(&self.module_here(id))
    }

    /// Whether a component takes a way to draw its children, for later.
    pub fn draws_again(&self, id: &str) -> bool {
        let builders = self.builders_of(id);
        let content = builders.and_then(|builders| builders.get("content"));
        matches!(content, Some(Slot::Handler(inputs)) if inputs.is_empty())
    }

    /// Whether that way gives a list.
    pub fn draws_many_again(&self, id: &str) -> bool {
        self.lists.contains(&self.module_here(id))
    }

    /// The name here of something named in the source.
    pub fn module_here(&self, id: &str) -> String {
        id.replacen("ndekoui_dioxus", "ndekoui_gpui", 1)
    }

    /// What the twin of a function of the source asks for, once it is written.
    pub fn needs_of(&self, id: &str) -> Option<Needs> {
        let here = self.module_here(id);
        if let Some(needs) = self.needs.get(&here) {
            return Some(*needs);
        }
        let is_crate = here.starts_with("ndekoui_gpui::") || here.starts_with("ndekoui_core::");
        let mut steps = here.rsplit("::");
        let name = steps.next()?;
        let owner = steps.next()?;
        if !is_crate {
            return None;
        }
        let is_method = owner.starts_with(char::is_uppercase);
        match is_method {
            true => self.crate_needs.get(&format!("{owner}::{name}")).copied(),
            false => self.crate_needs.get(name).copied(),
        }
    }

    /// Whether a module belongs to the part written by hand.
    pub fn is_by_hand(&self, module: &str) -> bool {
        let is_crate = module.starts_with("ndekoui_");
        let folder = module.strip_prefix("crate::components::").unwrap_or("");
        let folder = folder.split("::").next().unwrap_or("");
        is_crate || matches!(folder, "ui" | "core" | "hooks" | "lib")
    }
}

fn spell_out(tree: &syn::UseTree, before: String, paths: &mut Vec<String>) {
    match tree {
        syn::UseTree::Path(step) => {
            spell_out(&step.tree, format!("{before}{}::", step.ident), paths);
        }
        syn::UseTree::Name(name) => paths.push(format!("{before}{}", name.ident)),
        syn::UseTree::Rename(name) => paths.push(format!("{before}{}", name.ident)),
        syn::UseTree::Glob(_) => {}
        syn::UseTree::Group(group) => {
            for tree in &group.items {
                spell_out(tree, before.clone(), paths);
            }
        }
    }
}

/// What `control!` and `attributes!` give to every control.
fn attribute_builders() -> Vec<(&'static str, Slot)> {
    let mut builders = Vec::new();
    let texts = ["id", "title", "aria_label", "aria_haspopup", "aria_current"];
    for name in texts {
        builders.push((name, Slot::Into("SharedString".to_string())));
    }
    let flags = [
        "aria_expanded",
        "aria_pressed",
        "aria_selected",
        "aria_busy",
        "aria_disabled",
        "aria_invalid",
    ];
    for name in flags {
        builders.push((name, Slot::Plain("bool".to_string())));
    }
    builders.push(("look", Slot::Plain("Look".to_string())));
    builders.push(("data", Slot::Flag));
    builders.push(("role", Slot::Plain("Role".to_string())));
    builders.push(("tabindex", Slot::Plain("i32".to_string())));
    builders
}

/// One `name: Type = default` or `name(Type)` for each comma.
fn read_section(
    section: &str,
    tokens: proc_macro2::TokenStream,
    builders: &mut HashMap<String, Slot>,
) {
    let mut entry: Vec<proc_macro2::TokenTree> = Vec::new();
    let mut entries = Vec::new();
    let mut depth = 0;
    for token in tokens {
        if let proc_macro2::TokenTree::Punct(mark) = &token {
            match mark.as_char() {
                '<' => depth += 1,
                '>' => depth -= 1,
                ',' if depth == 0 => {
                    entries.push(std::mem::take(&mut entry));
                    continue;
                }
                _ => {}
            }
        }
        entry.push(token);
    }
    entries.push(entry);
    for entry in entries {
        let Some(proc_macro2::TokenTree::Ident(name)) = entry.first() else {
            continue;
        };
        let name = name.to_string();
        let name = name.trim_start_matches("r#");
        let written = entry[1..].iter().map(ToString::to_string);
        let written: Vec<String> = written.collect();
        let written = written.join(" ");
        let kind = written
            .trim_start_matches(':')
            .split('=')
            .next()
            .unwrap_or("");
        let kind = kind.trim().to_string();
        let slot = match section {
            "texts" => Slot::Into("SharedString".to_string()),
            "events" => {
                let inside = kind.trim_start_matches('(').trim_end_matches(')');
                Slot::Handler(vec![inside.trim().to_string()])
            }
            "numbers" => Slot::Into("ToString".to_string()),
            _ => Slot::Plain(kind),
        };
        builders.insert(name.to_string(), slot);
    }
}

/// `dnd::Draggable::aria_pressed`: the crates do not keep their modules in the same places.
fn short(id: &str) -> &str {
    let mut starts = id.rmatch_indices("::").map(|(place, _)| place + 2);
    let last = starts.next().unwrap_or(0);
    let owner = starts.next().unwrap_or(0);
    let is_method = id[owner..].starts_with(char::is_uppercase);
    match is_method {
        true => &id[owner..],
        false => &id[last..],
    }
}

fn spelled(module: &str, path: &str) -> String {
    let mut parents: Vec<&str> = module.split("::").collect();
    let mut steps: Vec<&str> = path.split("::").collect();
    match steps.first().copied() {
        Some("crate") => {
            parents.truncate(1);
            steps.remove(0);
        }
        Some("self") => {
            steps.remove(0);
        }
        Some("super") => {
            while steps.first() == Some(&"super") {
                parents.pop();
                steps.remove(0);
            }
        }
        Some("ndekoui_core" | "ndekoui_gpui" | "gpui" | "gpui_base" | "std") => parents.clear(),
        _ => {}
    }
    parents.extend(steps);
    parents.join("::")
}

fn needs_of(signature: &syn::Signature) -> Needs {
    let mut needs = Needs::default();
    for input in &signature.inputs {
        let FnArg::Typed(input) = input else {
            continue;
        };
        let written = input.ty.to_token_stream().to_string();
        needs.window |= written.ends_with("Window");
        needs.app |= written.ends_with("App");
    }
    needs
}

fn slot_of(written: &syn::Type) -> Slot {
    let syn::Type::ImplTrait(bounds) = written else {
        return Slot::Plain(written.to_token_stream().to_string());
    };
    for bound in &bounds.bounds {
        let syn::TypeParamBound::Trait(bound) = bound else {
            continue;
        };
        let Some(last) = bound.path.segments.last() else {
            continue;
        };
        let name = last.ident.to_string();
        match (name.as_str(), &last.arguments) {
            ("Into", syn::PathArguments::AngleBracketed(arguments)) => {
                let inner = arguments.args.to_token_stream().to_string();
                let optional = inner.strip_prefix("Option <");
                if let Some(optional) = optional {
                    let optional = optional.trim_end_matches('>').trim().to_string();
                    return Slot::IntoOption(optional);
                }
                return Slot::Into(inner);
            }
            ("Fn" | "FnMut" | "FnOnce", syn::PathArguments::Parenthesized(arguments)) => {
                let inputs = arguments.inputs.iter();
                let inputs = inputs.map(|input| input.to_token_stream().to_string());
                return Slot::Handler(inputs.collect());
            }
            ("IntoElement", _) => return Slot::Element,
            _ => {}
        }
    }
    Slot::Plain(written.to_token_stream().to_string())
}
