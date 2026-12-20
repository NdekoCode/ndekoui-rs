//! Writes the name and title of each item of the Leptos registry, read from
//! the index that `cargo xtask build-registry` writes, so the gallery shows
//! the registry's own words and never retypes them. It also lists the Rust
//! files the documentation shows: the examples and the core components.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const INDEX: &str = "../../dist/r/rs/leptos/index.json";
const OUTPUT: &str = "registry_items.rs";
const EXAMPLES: &str = "src/docs";
const CORE: &str = "../../registry/leptos/core";
const SOURCES_OUTPUT: &str = "docs_sources.rs";

fn main() {
    write_registry_items();
    write_docs_sources();
}

fn write_registry_items() {
    println!("cargo::rerun-if-changed={INDEX}");
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    let index_path = Path::new(&manifest_dir).join(INDEX);
    let text = fs::read_to_string(&index_path)
        .expect("the registry index should exist: run `cargo xtask build-registry`");
    let index: serde_json::Value =
        serde_json::from_str(&text).expect("the registry index should be JSON");
    let items = index["items"]
        .as_array()
        .expect("the registry index should list its items");

    let mut code = String::from("/// Each item of the Leptos registry, as its index gives it.\n");
    code.push_str("pub const REGISTRY_ITEMS: &[RegistryItem] = &[\n");
    for item in items {
        let name = text_of(item, "name");
        let title = text_of(item, "title");
        writeln!(
            code,
            "    RegistryItem {{ name: {name:?}, title: {title:?} }},"
        )
        .expect("writing to a String cannot fail");
    }
    code.push_str("];\n");

    let out_dir = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    let output_path = Path::new(&out_dir).join(OUTPUT);
    fs::write(output_path, code).expect("the build folder should be writable");
}

/// Lists each file under `docs/<page>/` and `core/` with its text.
fn write_docs_sources() {
    println!("cargo::rerun-if-changed={EXAMPLES}");
    println!("cargo::rerun-if-changed={CORE}");
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    let manifest_dir = Path::new(&manifest_dir);

    let mut code = String::from("/// The Rust files the documentation shows, by name.\n");
    code.push_str("const DOCS_SOURCES: &[(&str, &str)] = &[\n");
    for folder in entries_of(&manifest_dir.join(EXAMPLES)) {
        if folder.is_dir() {
            let prefix = format!("docs/{}", name_of(&folder));
            write_sources(&mut code, &prefix, &folder);
        }
    }
    write_sources(&mut code, "core", &manifest_dir.join(CORE));
    code.push_str("];\n");

    let out_dir = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    let output_path = Path::new(&out_dir).join(SOURCES_OUTPUT);
    fs::write(output_path, code).expect("the build folder should be writable");
}

fn write_sources(code: &mut String, prefix: &str, folder: &Path) {
    for file in entries_of(folder) {
        let is_rust = file.extension().is_some_and(|extension| extension == "rs");
        if !is_rust {
            continue;
        }
        let name = format!("{prefix}/{}", name_of(&file));
        writeln!(code, "    ({name:?}, include_str!({file:?})),")
            .expect("writing to a String cannot fail");
    }
}

/// What a folder holds, by name.
fn entries_of(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} should be readable: {error}", folder.display()));
    let paths = entries.map(|entry| entry.expect("a folder's entry should be readable").path());
    let mut paths: Vec<PathBuf> = paths.collect();
    paths.sort();
    paths
}

fn name_of(path: &Path) -> &str {
    let name = path.file_name().and_then(|name| name.to_str());
    name.expect("each file should have a name in UTF-8")
}

fn text_of<'a>(item: &'a serde_json::Value, field: &str) -> &'a str {
    let value = &item[field];
    value
        .as_str()
        .unwrap_or_else(|| panic!("each registry item should have a text `{field}`"))
}
