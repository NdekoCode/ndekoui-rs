//! Finds the Rust files of the ported items that the registry's index does
//! not list yet, for the build script of each gallery. The index is written
//! once for many ported items, so it can run behind the registry's folders.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders of whole items, each item in a folder of its own.
const BUNDLE_KINDS: [&str; 2] = ["blocks", "templates"];

/// The file that holds an item kept in a folder.
const MAIN_FILE: &str = "mod.rs";

/// One file of an item.
pub struct FoundFile {
    /// Where a project gets it.
    pub target: String,
    pub path: PathBuf,
}

/// An item found in the registry's folders.
pub struct FoundItem {
    pub name: String,
    pub files: Vec<FoundFile>,
}

fn sorted_entries_of(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).expect("the registry's folders should be readable");
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.expect("the registry's folders should be readable");
        paths.push(entry.path());
    }
    paths.sort();
    paths
}

/// The last part of a path, without `.rs`.
fn stem_of(path: &Path) -> &str {
    let stem = path.file_stem().and_then(|stem| stem.to_str());
    stem.expect("the registry's files should have plain names")
}

fn is_rust(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
}

/// `accordion_01` is the file of `accordion-01`.
fn item_name_of(stem: &str) -> String {
    stem.replace('_', "-")
}

/// The components: a file each, in the folder of their category. The parts
/// that several components share sit in folders of their own.
fn components_in(registry: &Path) -> Vec<FoundItem> {
    let mut items = Vec::new();
    for category in sorted_entries_of(&registry.join("components")) {
        let category_name = stem_of(&category);
        for path in sorted_entries_of(&category) {
            if !is_rust(&path) {
                continue;
            }
            let stem = stem_of(&path);
            let target = format!("src/components/{category_name}/{stem}.rs");
            items.push(FoundItem {
                name: item_name_of(stem),
                files: vec![FoundFile { target, path }],
            });
        }
    }
    items
}

/// The Rust files of an item kept in a folder, its main file first.
fn files_in(folder: &Path, kind: &str) -> Vec<FoundFile> {
    let item_folder = stem_of(folder);
    let mut paths = sorted_entries_of(folder);
    paths.retain(|path| is_rust(path));
    paths.sort_by_key(|path| !path.ends_with(MAIN_FILE));
    let mut files = Vec::new();
    for path in paths {
        let stem = stem_of(&path);
        let target = format!("src/components/{kind}/{item_folder}/{stem}.rs");
        files.push(FoundFile { target, path });
    }
    files
}

/// The blocks or the templates: a folder each, in the folder of their group.
fn bundles_in(registry: &Path, kind: &str) -> Vec<FoundItem> {
    let mut items = Vec::new();
    for group in sorted_entries_of(&registry.join(kind)) {
        for folder in sorted_entries_of(&group) {
            items.push(FoundItem {
                name: item_name_of(stem_of(&folder)),
                files: files_in(&folder, kind),
            });
        }
    }
    items
}

/// Every component, block and template of a flavour's registry.
pub fn items_in(registry: &Path) -> Vec<FoundItem> {
    let mut items = components_in(registry);
    for kind in BUNDLE_KINDS {
        let bundles = bundles_in(registry, kind);
        items.extend(bundles);
    }
    items
}
