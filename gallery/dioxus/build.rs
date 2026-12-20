//! Writes the name, title and description of each item of the Dioxus
//! registry, read from the index that `cargo xtask build-registry` writes, so
//! the gallery shows the registry's own words and never retypes them.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const INDEX: &str = "../../dist/r/rs/dioxus/index.json";
const OUTPUT: &str = "registry_items.rs";
/// What the index calls a primitive.
const PRIMITIVE_TYPE: &str = "registry:ui";

fn main() {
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

    let mut code = String::from("/// Each item of the Dioxus registry, as its index gives it.\n");
    code.push_str("pub const REGISTRY_ITEMS: &[RegistryItem] = &[\n");
    let mut primitive_count = 0;
    for item in items {
        let name = text_of(item, "name");
        let title = text_of(item, "title");
        let description = text_of(item, "description");
        writeln!(
            code,
            "    RegistryItem {{ name: {name:?}, title: {title:?}, description: {description:?} }},"
        )
        .expect("writing to a String cannot fail");
        let is_primitive = text_of(item, "type") == PRIMITIVE_TYPE;
        if is_primitive {
            primitive_count += 1;
        }
    }
    code.push_str("];\n");
    writeln!(
        code,
        "/// How many primitives the registry has.\npub const PRIMITIVE_COUNT: usize = {primitive_count};"
    )
    .expect("writing to a String cannot fail");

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
