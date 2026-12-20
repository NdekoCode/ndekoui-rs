//! The items an item's Rust files import that ndekoui's `registry.json`
//! does not make it need. The Rust port shares a hook or a list of presets
//! where the React file has code of its own, so installed alone the item
//! would miss a module.

use std::collections::{BTreeMap, BTreeSet};

use super::Item;

const COMPONENTS_PATH: &str = "crate::components::";
const COMPONENTS_TARGET: &str = "src/components/";
/// The folders whose files each belong to an item of their own. The other
/// folders hold parts, which every item that reaches them brings along.
const SHARED_FOLDERS: [&str; 4] = ["core", "hooks", "lib", "ui"];

/// Adds each imported item that the needs do not already bring.
pub(super) fn add(items: &mut [Item]) {
    let owners = module_owners(items);
    let needs = needs_by_name(items);
    for item in items {
        let brought = closure(&item.info.name, &needs);
        for module in imported_modules(item) {
            let Some(owner) = owners.get(&module) else {
                continue;
            };
            let is_brought = brought.contains(owner);
            let is_listed = item.info.needs.contains(owner);
            let is_missing = !is_brought && !is_listed;
            if is_missing {
                item.info.needs.push(owner.clone());
            }
        }
    }
}

/// The item that installs each shared module, such as `button` for
/// `ui/button`.
fn module_owners(items: &[Item]) -> BTreeMap<String, String> {
    let mut owners = BTreeMap::new();
    for item in items {
        for module in own_modules(item) {
            let name = item.info.name.clone();
            owners.entry(module).or_insert(name);
        }
    }
    owners
}

fn own_modules(item: &Item) -> BTreeSet<String> {
    let mut modules = BTreeSet::new();
    for file in &item.files {
        let in_components = file.target.strip_prefix(COMPONENTS_TARGET);
        let module = in_components.and_then(|path| path.strip_suffix(".rs"));
        let Some(module) = module else {
            continue;
        };
        let folder = module.split('/').next().unwrap_or_default();
        let is_shared = SHARED_FOLDERS.contains(&folder);
        if is_shared {
            modules.insert(module.to_string());
        }
    }
    modules
}

fn needs_by_name(items: &[Item]) -> BTreeMap<String, Vec<String>> {
    let mut needs = BTreeMap::new();
    for item in items {
        let name = item.info.name.clone();
        let item_needs = item.info.needs.clone();
        needs.insert(name, item_needs);
    }
    needs
}

/// The item and every item it brings, however far.
fn closure(name: &str, needs: &BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
    let mut brought = BTreeSet::new();
    let mut waiting = vec![name.to_string()];
    while let Some(current) = waiting.pop() {
        let next = needs.get(&current);
        let is_new = brought.insert(current);
        if !is_new {
            continue;
        }
        if let Some(next) = next {
            waiting.extend(next.iter().cloned());
        }
    }
    brought
}

/// The shared modules the item's files import, but not its own.
fn imported_modules(item: &Item) -> BTreeSet<String> {
    let mut modules = BTreeSet::new();
    for file in &item.files {
        for (start, _) in file.content.match_indices(COMPONENTS_PATH) {
            let path = &file.content[start + COMPONENTS_PATH.len()..];
            if let Some(module) = shared_module(path) {
                modules.insert(module);
            }
        }
    }
    let own = own_modules(item);
    modules.retain(|module| !own.contains(module));
    modules
}

/// `ui/button` for `ui::button::Button;`.
fn shared_module(path: &str) -> Option<String> {
    let (folder, rest) = path.split_once("::")?;
    let is_shared = SHARED_FOLDERS.contains(&folder);
    if !is_shared {
        return None;
    }
    let end = rest.find(|character: char| !is_module_character(character))?;
    let module = &rest[..end];
    Some(format!("{folder}/{module}"))
}

fn is_module_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_underscore = character == '_';
    is_alphanumeric || is_underscore
}
