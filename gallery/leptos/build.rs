//! Writes the name, title, description and Rust files of each item of the
//! Leptos registry, read from the index that `cargo xtask build-registry`
//! writes, so the gallery shows the registry's own words and never retypes
//! them. The files of a ported item that the index does not list yet are
//! read from the registry's folders.

#[path = "../shared/unlisted_files.rs"]
mod unlisted_files;

use std::collections::HashSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use unlisted_files::items_in;

const INDEX: &str = "../../dist/r/rs/leptos/index.json";
/// The flavour's registry.
const REGISTRY: &str = "../../registry/leptos";
/// The folder the index names its files from.
const WORKSPACE: &str = "../..";
const OUTPUT: &str = "registry_items.rs";

fn main() {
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

    let mut code = String::from("/// Each item of the Leptos registry, as its index gives it.\n");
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
