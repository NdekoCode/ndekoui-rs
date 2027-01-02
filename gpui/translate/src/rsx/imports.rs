//! The `use` lines of a file, with the names and the places things have here.

use std::collections::HashSet;

use quote::ToTokens;
use syn::{Item, UseTree};

use super::facts::Facts;
use super::index::Entry;
use super::types::Types;
use super::write::{Import, Rules, SHOWN_AS, Writer, id_of, roots_of, words_of};

const PRELUDE: &str = "ndekoui_gpui::prelude";

/// An import as it is written here, or why it cannot be.
pub struct Found {
    pub import: Import,
    /// No code names it: a trait, or everything of a module.
    pub is_silent: bool,
    pub missing: Option<String>,
}

struct Line {
    steps: Vec<String>,
    renamed: Option<String>,
    is_glob: bool,
}

fn flatten(tree: &UseTree, before: &mut Vec<String>, lines: &mut Vec<Line>) {
    match tree {
        UseTree::Path(step) => {
            before.push(step.ident.to_string());
            flatten(&step.tree, before, lines);
            before.pop();
        }
        UseTree::Name(name) => {
            let mut steps = before.clone();
            if name.ident != "self" {
                steps.push(name.ident.to_string());
            }
            lines.push(Line {
                steps,
                renamed: None,
                is_glob: false,
            });
        }
        UseTree::Rename(rename) => {
            let mut steps = before.clone();
            if rename.ident != "self" {
                steps.push(rename.ident.to_string());
            }
            lines.push(Line {
                steps,
                renamed: Some(rename.rename.to_string()),
                is_glob: false,
            });
        }
        UseTree::Glob(_) => lines.push(Line {
            steps: before.clone(),
            renamed: None,
            is_glob: true,
        }),
        UseTree::Group(group) => {
            for tree in &group.items {
                flatten(tree, before, lines);
            }
        }
    }
}

/// The names of a `use` line written by hand.
pub fn written(item: &syn::ItemUse) -> Vec<Found> {
    let mut lines = Vec::new();
    flatten(&item.tree, &mut Vec::new(), &mut lines);
    let mut imports = Vec::new();
    for line in &lines {
        let Some((name, parents)) = line.steps.split_last() else {
            continue;
        };
        imports.push(match line.is_glob {
            true => found(line.steps.join("::"), "*", line, ""),
            false => found(parents.join("::"), name, line, ""),
        });
    }
    imports
}

fn found(parent: String, name: &str, line: &Line, visibility: &str) -> Found {
    Found {
        import: Import {
            parent,
            name: name.to_string(),
            renamed: line.renamed.clone(),
            visibility: visibility.to_string(),
        },
        is_silent: line.is_glob,
        missing: None,
    }
}

pub fn imports_of(rules: &Rules, types: &mut Types, module: &str, file: &syn::File) -> Vec<Found> {
    let mut imports = Vec::new();
    let mut facts = Facts::default();
    let mut writer = Writer::new(rules, types, &mut facts, module);
    let mentioned = source_words(file);
    for item in &file.items {
        let Item::Use(item) = item else {
            continue;
        };
        let visibility = item.vis.to_token_stream().to_string().replace(' ', "");
        let mut lines = Vec::new();
        flatten(&item.tree, &mut Vec::new(), &mut lines);
        for line in &lines {
            let Some(mut import) = converted(&mut writer, line, &visibility) else {
                continue;
            };
            let known = line.renamed.as_ref().or(line.steps.last());
            let is_named = known.is_some_and(|name| mentioned.contains(name));
            let is_shown = !visibility.is_empty();
            import.is_silent |= !is_named || is_shown;
            imports.push(import);
        }
    }
    imports
}

fn source_words(file: &syn::File) -> HashSet<String> {
    let mut words = HashSet::new();
    for item in &file.items {
        if !matches!(item, Item::Use(_)) {
            words.extend(words_of(item));
        }
    }
    words
}

fn converted(writer: &mut Writer, line: &Line, visibility: &str) -> Option<Found> {
    let first = line.steps.first()?.as_str();
    match first {
        "dioxus" => {
            let is_prelude = line.is_glob && line.steps.len() == 2;
            is_prelude.then(|| found(PRELUDE.to_string(), "*", line, visibility))
        }
        "ndekoui_dioxus" | "ndekoui_core" => from_crate(writer, line, visibility),
        "crate" | "super" | "self" => Some(from_registry(writer, line, visibility)),
        _ => {
            if line.is_glob {
                return Some(found(line.steps.join("::"), "*", line, visibility));
            }
            let (name, parents) = line.steps.split_last()?;
            let is_own = writer.index.resolve(&writer.module, &line.steps).is_some();
            if is_own {
                return Some(from_registry(writer, line, visibility));
            }
            Some(found(parents.join("::"), name, line, visibility))
        }
    }
}

fn from_crate(writer: &mut Writer, line: &Line, visibility: &str) -> Option<Found> {
    let twins = writer.rules.twins;
    let mut steps = line.steps.clone();
    steps[0] = "ndekoui_gpui".to_string();
    if line.is_glob {
        return Some(found(steps.join("::"), "*", line, visibility));
    }
    let entry = writer.index.resolve(&writer.module, &line.steps);
    let name = steps.pop()?;
    let shown = match &entry {
        Some(entry) => writer.shown_name(entry, &name),
        None => name.clone(),
    };
    let parent = steps.join("::");
    let is_in_prelude = twins.gives(PRELUDE, &shown);
    if is_in_prelude && line.renamed.is_none() && visibility.is_empty() {
        return None;
    }
    if twins.gives(&parent, &shown) {
        return Some(found(parent, &shown, line, visibility));
    }
    if let Some(parent) = twins.place_of(&shown) {
        return Some(found(parent, &shown, line, visibility));
    }
    let mut import = found(parent.clone(), &shown, line, visibility);
    let place = parent
        .trim_start_matches("ndekoui_gpui")
        .trim_start_matches("::");
    import.missing = Some(format!("not in the runtime: {place}::{name}"));
    Some(import)
}

fn from_registry(writer: &mut Writer, line: &Line, visibility: &str) -> Found {
    if line.is_glob {
        return found(line.steps.join("::"), "*", line, visibility);
    }
    let steps = &line.steps;
    let (name, parents) = steps.split_last().expect("a path has a step");
    let entry = writer.index.resolve(&writer.module, steps);
    let Some(entry) = entry else {
        return found(parents.join("::"), name, line, visibility);
    };
    let shown = writer.shown_name(&entry, name);
    let mut import = found(parents.join("::"), &shown, line, visibility);
    let id = id_of(writer.index, &writer.module, steps).unwrap_or_default();
    let owner = id.rsplit_once("::").map(|(owner, _)| owner.to_string());
    let owner = owner.unwrap_or_default();
    let twins = writer.rules.twins;
    let is_by_hand = twins.is_by_hand(&owner) && owner.starts_with("crate::");
    if !is_by_hand {
        return import;
    }
    let written_in = written_place(&writer.module, parents);
    if twins.gives(&written_in, &shown) || twins.gives(&owner, &shown) {
        return import;
    }
    let place = owner.trim_start_matches("crate::components::");
    import.missing = Some(format!("not written by hand yet: {place}::{shown}"));
    import
}

fn written_place(module: &str, parents: &[String]) -> String {
    let is_whole = parents.first().is_some_and(|first| first == "crate");
    match is_whole {
        true => parents.join("::"),
        false => module.to_string(),
    }
}

/// The imports the written code still names, with those it needs beside.
pub fn needed(
    found: &[Found],
    code: &[&Item],
    declared: &HashSet<String>,
    rules: &Rules,
) -> Vec<Import> {
    let mut words = HashSet::new();
    let mut roots = HashSet::new();
    for item in code {
        words.extend(words_of(item));
        roots.extend(roots_of(item));
    }
    let mut imports: Vec<Import> = Vec::new();
    let mut shown: HashSet<String> = HashSet::new();
    for import in found {
        let name = import.import.shown();
        let is_named = words.contains(name);
        let is_missing = import.missing.is_some();
        if (is_named || import.is_silent) && !is_missing {
            shown.insert(name.to_string());
            imports.push(import.import.clone());
        }
    }
    for (name, parent) in SHOWN_AS {
        let is_module = name.starts_with(char::is_lowercase);
        let is_named = match is_module {
            true => roots.contains(*name) || called(&words, name),
            false => words.contains(*name),
        };
        let is_known =
            shown.contains(*name) || declared.contains(*name) || rules.twins.gives(PRELUDE, name);
        if is_named && !is_known {
            imports.push(Import {
                parent: (*parent).to_string(),
                name: (*name).to_string(),
                renamed: None,
                visibility: String::new(),
            });
        }
    }
    let has_prelude = imports.iter().any(|import| import.parent == PRELUDE);
    let has_code = words
        .iter()
        .any(|word| PRELUDE_WORDS.contains(&word.as_str()));
    if !has_prelude && has_code {
        imports.push(Import {
            parent: PRELUDE.to_string(),
            name: "*".to_string(),
            renamed: None,
            visibility: String::new(),
        });
    }
    if has_prelude && !has_code && !words.iter().any(|word| rules.twins.gives(PRELUDE, word)) {
        imports.retain(|import| import.parent != PRELUDE);
    }
    imports.sort();
    imports.dedup();
    imports
}

const PRELUDE_WORDS: &[&str] = &[
    "AnyElement",
    "App",
    "Callback",
    "EventHandler",
    "Look",
    "Signal",
    "Window",
];

/// The free functions among the names, which no module path announces.
fn called(words: &HashSet<String>, name: &str) -> bool {
    let is_function = matches!(
        name,
        "css" | "css_color" | "css_length" | "prevent_default" | "roots" | "stop_propagation"
    );
    is_function && words.contains(name)
}

impl Writer<'_> {
    /// The name something of the source has here.
    pub fn shown_name(&mut self, entry: &Entry, name: &str) -> String {
        match entry {
            Entry::Function(function) if !function.is_component || function.gives_shapes.get() => {
                self.name_here(function)
            }
            Entry::Value(kind, id) => self.constant_name(*kind, id, name),
            _ => name.to_string(),
        }
    }
}
