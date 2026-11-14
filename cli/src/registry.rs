//! The registry: one folder per flavour, each with a JSON file per item and
//! an `index.json`, as `cargo xtask build-registry` writes them.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::flavour::Flavour;

const RESERVED_NAME: &str = "index";

/// A registry read from a folder on this machine.
pub struct Registry {
    root: PathBuf,
}

#[derive(Deserialize)]
pub struct Item {
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub flavour: String,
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

    /// The named items, each once.
    pub fn items(&self, flavour: Flavour, names: &[String]) -> Result<Vec<Item>, String> {
        let mut seen = BTreeSet::new();
        let mut items = Vec::new();
        for name in names {
            check_name(name)?;
            let is_new = seen.insert(name.to_string());
            if !is_new {
                continue;
            }
            let item = self.item(flavour, name)?;
            items.push(item);
        }
        Ok(items)
    }

    fn item(&self, flavour: Flavour, name: &str) -> Result<Item, String> {
        let folder = self.root.join(flavour.name());
        let file_name = format!("{name}.json");
        let path = folder.join(file_name);
        let is_listed = path.is_file();
        if !is_listed {
            return Err(format!(
                "The {} registry has no item named `{name}`: {} is missing",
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
