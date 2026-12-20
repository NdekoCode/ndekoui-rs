//! The items of the Dioxus registry, with what its index says of each and the
//! source of its Rust files. `build.rs` writes the list from
//! `dist/r/rs/dioxus/index.json`.

/// One Rust file of an item.
#[derive(PartialEq)]
pub struct CodeFile {
    /// Where a project gets it, such as `src/components/ui/button.rs`.
    pub label: &'static str,
    /// What it holds.
    pub source: &'static str,
}

/// One item of the registry.
#[derive(PartialEq)]
pub struct RegistryItem {
    /// The name `cargo ndekoui add` takes, such as `button`.
    pub name: &'static str,
    /// The title the gallery shows, such as `Button`.
    pub title: &'static str,
    /// The line that says what it is.
    pub description: &'static str,
    /// Its Rust files, in the order of the index.
    pub files: &'static [CodeFile],
}

include!(concat!(env!("OUT_DIR"), "/registry_items.rs"));

/// The registry item called `name`, when there is one.
pub fn registry_item_of(name: &str) -> Option<&'static RegistryItem> {
    REGISTRY_ITEMS.iter().find(|item| item.name == name)
}

/// The Rust files of the item called `name`: those the index lists, or
/// those the registry's folders hold while the index does not list it yet.
pub fn code_files_of(name: &str) -> &'static [CodeFile] {
    if let Some(item) = registry_item_of(name) {
        return item.files;
    }
    let mut unlisted = UNLISTED_FILES.iter();
    let entry = unlisted.find(|(unlisted_name, _)| *unlisted_name == name);
    let Some((_, files)) = entry else {
        return &[];
    };
    files
}
