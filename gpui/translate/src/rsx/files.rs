//! Where the sources are, and which module each file is.

use std::path::{Path, PathBuf};

pub struct Source {
    pub path: PathBuf,
    /// From `registry/dioxus`, with forward slashes. Empty for the files of the crates.
    pub place: String,
    pub module: String,
}

/// The folders the translator writes.
pub const WRITTEN: &[&str] = &["components", "blocks", "templates"];

const FOLDERS: &[&str] = &[
    "ui",
    "core",
    "hooks",
    "lib",
    "components",
    "blocks",
    "templates",
];

pub fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    collect(folder, &mut found);
    found.sort();
    found
}

fn collect(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
            continue;
        }
        let is_rust = path.extension().is_some_and(|extension| extension == "rs");
        if is_rust {
            found.push(path);
        }
    }
}

fn module_in(root: &str, relative: &str) -> String {
    let stem = relative.trim_end_matches(".rs");
    let stem = stem.strip_suffix("/mod").unwrap_or(stem);
    let is_root = matches!(stem, "lib" | "mod");
    if is_root {
        return root.to_string();
    }
    format!("{root}::{}", stem.replace('/', "::"))
}

pub fn relative_to(path: &Path, folder: &Path) -> String {
    let relative = path.strip_prefix(folder).unwrap_or(path);
    relative.to_string_lossy().replace('\\', "/")
}

pub fn module_of_place(place: &str) -> String {
    let inside = place.strip_prefix("components/").unwrap_or(place);
    module_in("crate::components", inside)
}

pub fn registry_sources(registry: &Path) -> Vec<Source> {
    let mut sources = Vec::new();
    for folder in FOLDERS {
        for path in rust_files(&registry.join(folder)) {
            let place = relative_to(&path, registry);
            let module = module_of_place(&place);
            sources.push(Source {
                path,
                place,
                module,
            });
        }
    }
    sources
}

pub fn crate_sources(folder: &Path, name: &str) -> Vec<Source> {
    let mut sources = Vec::new();
    for path in rust_files(folder) {
        let relative = relative_to(&path, folder);
        let module = module_in(name, &relative);
        sources.push(Source {
            path,
            place: String::new(),
            module,
        });
    }
    sources
}

/// The item a file belongs to: `blocks/pricing/pricing_01` or `components/badge/badge_03`.
pub fn item_of(place: &str) -> String {
    let place = place.trim_end_matches(".rs");
    let mut steps = place.split('/');
    let first: Vec<&str> = steps.by_ref().take(3).collect();
    let is_shared = first.get(2).is_some_and(|step| *step == "parts");
    if !is_shared {
        return first.join("/");
    }
    let rest: Vec<&str> = steps.collect();
    format!("{}/{}", first.join("/"), rest.join("/"))
}

/// Files several items share, which are not items themselves.
pub fn is_shared(item: &str) -> bool {
    item.contains("/parts/")
}
