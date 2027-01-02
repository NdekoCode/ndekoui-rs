use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const INDEX: &str = "../../dist/r/rs/dioxus/index.json";
const GPUI_INDEX: &str = "../../dist/r/rs/gpui/index.json";
const GPUI_PAGES: &str = "../../gpui/gallery/pages.json";
const OUTPUT: &str = "registry_items.rs";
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

    let gpui_path = Path::new(&manifest_dir).join(GPUI_INDEX);
    let gpui_names = names_in(&gpui_path);
    writeln!(
        code,
        "/// The items that have a GPUI version.\npub const GPUI_ITEMS: &[&str] = &{gpui_names:?};"
    )
    .expect("writing to a String cannot fail");

    let pages_path = Path::new(&manifest_dir).join(GPUI_PAGES);
    let page_names = keys_in(&pages_path);
    writeln!(
        code,
        "/// The items and the examples that GPUI draws on a page of its own.\npub const GPUI_PAGES: &[&str] = &{page_names:?};"
    )
    .expect("writing to a String cannot fail");

    let out_dir = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    let output_path = Path::new(&out_dir).join(OUTPUT);
    fs::write(output_path, code).expect("the build folder should be writable");
}

fn names_in(index_path: &Path) -> Vec<String> {
    println!("cargo::rerun-if-changed={GPUI_INDEX}");
    let Ok(text) = fs::read_to_string(index_path) else {
        println!("cargo::warning=no GPUI registry: every item will say it has no GPUI version");
        return Vec::new();
    };
    let index: serde_json::Value =
        serde_json::from_str(&text).expect("the GPUI registry index should be JSON");
    let items = index["items"]
        .as_array()
        .expect("the GPUI registry index should list its items");
    let names = items.iter().map(|item| text_of(item, "name").to_string());
    names.collect()
}

fn keys_in(pages_path: &Path) -> Vec<String> {
    println!("cargo::rerun-if-changed={GPUI_PAGES}");
    let text = fs::read_to_string(pages_path)
        .expect("the GPUI pages should be listed: run `python3 gpui/tools/catalogue.py`");
    let pages: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text).expect("the list of GPUI pages should be JSON");
    pages.keys().cloned().collect()
}

fn text_of<'a>(item: &'a serde_json::Value, field: &str) -> &'a str {
    let value = &item[field];
    value
        .as_str()
        .unwrap_or_else(|| panic!("each registry item should have a text `{field}`"))
}
