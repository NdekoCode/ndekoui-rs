#[derive(PartialEq)]
pub struct RegistryItem {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/registry_items.rs"));

pub fn registry_item_of(name: &str) -> Option<&'static RegistryItem> {
    REGISTRY_ITEMS.iter().find(|item| item.name == name)
}
