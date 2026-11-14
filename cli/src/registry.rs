//! The registry: one folder per flavour, each with a JSON file per item and
//! an `index.json`, as `cargo xtask build-registry` writes them.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::flavour::Flavour;

/// Where the public registry serves the items of each flavour. An item names
/// the items it needs by this address, and a registry folder on this machine
/// serves them from its own flavour folder.
const ITEM_ADDRESS: &str = "https://ui.ndekocode.dev/r/rs/";
const RESERVED_NAME: &str = "index";
const INDEX: &str = "index.json";

/// A registry read from a folder on this machine.
pub struct Registry {
    root: PathBuf,
}

/// The items of one flavour, in the registry's order.
#[derive(Deserialize)]
pub struct Index {
    pub flavour: String,
    pub items: Vec<IndexEntry>,
}

#[derive(Deserialize)]
pub struct IndexEntry {
    pub name: String,
    pub title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub flavour: String,
    pub registry_dependencies: Vec<String>,
    pub files: Vec<ItemFile>,
}

#[derive(Deserialize)]
pub struct ItemFile {
    pub target: String,
    pub sha256: String,
    pub content: String,
}

impl Registry {
    pub fn local(root: &Path) -> Result<Self, String> {
        let is_folder = root.is_dir();
        if !is_folder {
            return Err(format!("No registry folder at {}", root.display()));
        }
        let root = root.to_path_buf();
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn index(&self, flavour: Flavour) -> Result<Index, String> {
        let folder = self.root.join(flavour.name());
        let path = folder.join(INDEX);
        let index: Index = read_json(&path)?;
        check_flavour(&path, &index.flavour, flavour)?;
        Ok(index)
    }

    /// The named items, each after the items it needs, each once.
    pub fn items_with_needs(
        &self,
        flavour: Flavour,
        names: &[String],
    ) -> Result<Vec<Item>, String> {
        let mut seen = BTreeSet::new();
        let mut items = Vec::new();
        for name in names {
            check_name(name)?;
            self.gather(flavour, name, &mut seen, &mut items)?;
        }
        Ok(items)
    }

    fn gather(
        &self,
        flavour: Flavour,
        name: &str,
        seen: &mut BTreeSet<String>,
        items: &mut Vec<Item>,
    ) -> Result<(), String> {
        let is_new = seen.insert(name.to_string());
        if !is_new {
            return Ok(());
        }
        let item = self.item(flavour, name)?;
        for address in &item.registry_dependencies {
            let needed = needed_name(flavour, &item.name, address)?;
            self.gather(flavour, &needed, seen, items)?;
        }
        items.push(item);
        Ok(())
    }

    fn item(&self, flavour: Flavour, name: &str) -> Result<Item, String> {
        let folder = self.root.join(flavour.name());
        let file_name = format!("{name}.json");
        let path = folder.join(file_name);
        let is_listed = path.is_file();
        if !is_listed {
            return Err(format!(
                "The {} registry has no item named `{name}`: {} is missing. `cargo ndekoui list` shows the names.",
                flavour.title(),
                path.display()
            ));
        }
        let item: Item = read_json(&path)?;
        check_flavour(&path, &item.flavour, flavour)?;
        let is_named = item.name == name;
        if !is_named {
            return Err(format!(
                "{} holds `{}`, not `{name}`",
                path.display(),
                item.name
            ));
        }
        Ok(item)
    }
}

/// An item name becomes a file name in the registry, so it keeps to lowercase
/// letters, digits and dashes, and `index` names the index.
fn check_name(name: &str) -> Result<(), String> {
    let is_reserved = name == RESERVED_NAME;
    if is_reserved {
        return Err(format!(
            "`{name}` names the registry's list of items, not an item"
        ));
    }
    let has_characters = !name.is_empty();
    let is_clean = name.chars().all(is_name_character);
    let is_usable = has_characters && is_clean;
    if is_usable {
        return Ok(());
    }
    Err(format!(
        "`{name}` is not an item name: names use lowercase letters, digits and dashes"
    ))
}

fn is_name_character(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_dash = character == '-';
    is_letter || is_digit || is_dash
}

/// The item that an address of the same flavour points to:
/// `https://ui.ndekocode.dev/r/rs/leptos/theme.json` is `theme` for Leptos.
fn needed_name(flavour: Flavour, owner: &str, address: &str) -> Result<String, String> {
    let prefix = format!("{ITEM_ADDRESS}{}/", flavour.name());
    let file = address.strip_prefix(prefix.as_str());
    let name = file.and_then(|file| file.strip_suffix(".json"));
    let Some(name) = name else {
        return Err(format!(
            "`{owner}` needs {address}, which is not an item of the {} registry",
            flavour.title()
        ));
    };
    check_name(name)?;
    Ok(name.to_string())
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let shown = path.display();
    let text = fs::read_to_string(path).map_err(|error| format!("Cannot read {shown}: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("{shown} is not a registry file: {error}"))
}

/// A file found in a flavour's folder must say it belongs to that flavour.
fn check_flavour(path: &Path, written: &str, flavour: Flavour) -> Result<(), String> {
    let is_same = written == flavour.name();
    if is_same {
        return Ok(());
    }
    Err(format!(
        "{} belongs to the {written} flavour, not to {}",
        path.display(),
        flavour.name()
    ))
}
