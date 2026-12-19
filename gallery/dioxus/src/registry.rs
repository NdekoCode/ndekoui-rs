//! The items of the Dioxus registry, with the name, title and description
//! its index gives each of them. `build.rs` writes the list from `dist/r/rs/dioxus/index.json`.

/// One item of the registry.
#[derive(PartialEq)]
pub struct RegistryItem {
    /// The name `cargo ndekoui add` takes, such as `button`.
    pub name: &'static str,
    /// The title the gallery shows, such as `Button`.
    pub title: &'static str,
    /// What the item is, in a sentence.
    pub description: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/registry_items.rs"));

/// The registry item called `name`, when there is one.
pub fn registry_item_of(name: &str) -> Option<&'static RegistryItem> {
    REGISTRY_ITEMS.iter().find(|item| item.name == name)
}
