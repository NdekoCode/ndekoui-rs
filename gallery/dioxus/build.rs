//! Writes the name, title, description and Rust files of each item of the
//! Dioxus registry, read from the index that `cargo xtask build-registry`
//! writes, so the gallery shows the registry's own words and never retypes
//! them. The files of a ported item that the index does not list yet are
//! read from the registry's folders. It also lists the Rust files the
//! documentation shows: the examples and the core components.

#[path = "../shared/unlisted_files.rs"]
mod unlisted_files;

use std::collections::HashSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use unlisted_files::items_in;

const INDEX: &str = "../../dist/r/rs/dioxus/index.json";
/// The flavour's registry.
const REGISTRY: &str = "../../registry/dioxus";
/// The folder the index names its files from.
const WORKSPACE: &str = "../..";
const OUTPUT: &str = "registry_items.rs";
const EXAMPLES: &str = "src/docs";
const CORE: &str = "../../registry/dioxus/core";
/// What the index calls a primitive.
const PRIMITIVE_TYPE: &str = "registry:ui";
const SOURCES_OUTPUT: &str = "docs_sources.rs";

fn main() {
    write_registry_items();
    write_docs_sources();
}

fn write_registry_items() {
    println!("cargo::rerun-if-changed={INDEX}");
    println!("cargo::rerun-if-changed={REGISTRY}");
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    let manifest_dir = Path::new(&manifest_dir);
    let index_path = manifest_dir.join(INDEX);
    let workspace = manifest_dir.join(WORKSPACE);
    let text = fs::read_to_string(&index_path)
        .expect("the registry index should exist: run `cargo xtask build-registry`");
    let index: serde_json::Value =
        serde_json::from_str(&text).expect("the registry index should be JSON");
    let items = index["items"]
        .as_array()
        .expect("the registry index should list its items");

    let mut code = String::from("/// Each item of the Dioxus registry, as its index gives it.\n");
    code.push_str("pub const REGISTRY_ITEMS: &[RegistryItem] = &[\n");
    for item in items {
        let name = text_of(item, "name");
        let title = text_of(item, "title");
        let description = text_of(item, "description");
        let files = code_files_of(item, &workspace);
        writeln!(
            code,
            "    RegistryItem {{ name: {name:?}, title: {title:?}, description: {description:?}, files: &[{files}] }},"
        )
        .expect("writing to a String cannot fail");
    }
    code.push_str("];\n");
    let mut primitive_count = 0;
    for item in items {
        let is_primitive = text_of(item, "type") == PRIMITIVE_TYPE;
        if is_primitive {
            primitive_count += 1;
        }
    }
    writeln!(
        code,
        "/// How many primitives the registry has.\npub const PRIMITIVE_COUNT: usize = {primitive_count};"
    )
    .expect("writing to a String cannot fail");

    let mut listed_names = HashSet::new();
    for item in items {
        let name = text_of(item, "name");
        listed_names.insert(name);
    }
    code.push_str("/// The Rust files of the ported items the index does not list yet.\n");
    code.push_str("const UNLISTED_FILES: &[(&str, &[CodeFile])] = &[\n");
    let registry = manifest_dir.join(REGISTRY);
    for item in items_in(&registry) {
        let name = item.name.as_str();
        let is_listed = listed_names.contains(name);
        if is_listed {
            continue;
        }
        let mut files = String::new();
        for file in &item.files {
            let code_file = code_file_of(&file.target, &file.path);
            files.push_str(&code_file);
        }
        writeln!(code, "    ({name:?}, &[{files}]),").expect("writing to a String cannot fail");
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

/// A `CodeFile` that holds the file at `path`.
fn code_file_of(target: &str, path: &Path) -> String {
    format!("CodeFile {{ label: {target:?}, source: include_str!({path:?}) }}, ")
}

/// The Rust files of an item, each with its place in a project and its
/// source. The other files, such as a theme's stylesheet, are left out.
fn code_files_of(item: &serde_json::Value, workspace: &Path) -> String {
    let files = item["files"]
        .as_array()
        .expect("each registry item should list its files");
    let mut code = String::new();
    for file in files {
        let path = text_of(file, "path");
        let is_rust = path.ends_with(".rs");
        if !is_rust {
            continue;
        }
        let target = text_of(file, "target");
        let source_path = workspace.join(path);
        let code_file = code_file_of(target, &source_path);
        code.push_str(&code_file);
    }
    code
}
