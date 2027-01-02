//! The `registry.json` a person writes, and the files the command reads once it is built.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::Value;

use crate::flavour::Flavour;
use crate::install;
use crate::registry::{Index, IndexEntry, Item, ItemFile, check_name, parse_json};

pub const FILE: &str = "registry.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRegistry {
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    pub name: String,
    pub homepage: String,
    pub items: Vec<SourceItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SourceItem {
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub flavour: Flavour,
    #[serde(default)]
    pub dependencies: Vec<Value>,
    #[serde(default)]
    pub registry_dependencies: Vec<String>,
    pub files: Vec<SourceFile>,
    #[serde(default)]
    pub categories: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: String,
    pub target: String,
}

/// Gives the text of a file of the registry, by its path from `registry.json`.
pub type ReadFile<'a> = dyn Fn(&str) -> Result<Option<String>, String> + 'a;

impl SourceRegistry {
    pub fn parse(place: &str, text: &str) -> Result<Self, String> {
        let source: Self = parse_json(place, text)?;
        let mut seen = BTreeSet::new();
        for item in &source.items {
            check_name(&item.name).map_err(|error| format!("{error}, in {place}"))?;
            let key = (item.flavour.name(), item.name.as_str());
            let is_new = seen.insert(key);
            if !is_new {
                return Err(format!(
                    "{place} has two {} items named `{}`",
                    item.flavour.title(),
                    item.name
                ));
            }
        }
        Ok(source)
    }

    pub fn flavours(&self) -> Vec<Flavour> {
        let mut found = Vec::new();
        for flavour in Flavour::ALL {
            let is_used = self.items.iter().any(|item| item.flavour == flavour);
            if is_used {
                found.push(flavour);
            }
        }
        found
    }

    pub fn index(&self, flavour: Flavour) -> Index {
        let mut items = Vec::new();
        for item in &self.items {
            let is_wanted = item.flavour == flavour;
            if !is_wanted {
                continue;
            }
            items.push(IndexEntry {
                name: item.name.clone(),
                item_type: item.item_type.clone(),
                title: item.title.clone(),
                description: item.description.clone(),
                categories: item.categories.clone(),
                dependencies: Vec::new(),
                files: Vec::new(),
            });
        }
        Index {
            name: self.name.clone(),
            homepage: self.homepage.clone(),
            flavour: flavour.name().to_string(),
            items,
            pagination: None,
        }
    }

    pub fn find(&self, flavour: Flavour, name: &str) -> Option<&SourceItem> {
        let mut items = self.items.iter();
        items.find(|item| item.flavour == flavour && item.name == name)
    }
}

impl SourceItem {
    pub fn built(&self, read: &ReadFile) -> Result<Item, String> {
        let mut files = Vec::new();
        for file in &self.files {
            check_path(&self.name, &file.path)?;
            install::check_target(&self.name, &file.target)?;
            let Some(content) = read(&file.path)? else {
                return Err(format!(
                    "`{}` names the file `{}`, which does not exist",
                    self.name, file.path
                ));
            };
            let sha256 = install::sha256_hex(content.as_bytes());
            files.push(ItemFile {
                path: file.path.clone(),
                file_type: file.file_type.clone(),
                target: file.target.clone(),
                sha256,
                content,
            });
        }
        Ok(Item {
            name: self.name.clone(),
            item_type: self.item_type.clone(),
            title: self.title.clone(),
            description: self.description.clone(),
            flavour: self.flavour.name().to_string(),
            dependencies: self.dependencies.clone(),
            registry_dependencies: self.registry_dependencies.clone(),
            files,
            categories: self.categories.clone(),
            origin: None,
        })
    }
}

fn check_path(item: &str, path: &str) -> Result<(), String> {
    let is_inside = install::target_problem(path).is_none();
    let is_clean = path.chars().all(is_path_character);
    let is_usable = is_inside && is_clean;
    if is_usable {
        return Ok(());
    }
    Err(format!(
        "`{item}` names the file `{path}`: a path starts from the folder of {FILE}, stays inside it, and uses letters, digits, `.`, `_`, `-` and `/`"
    ))
}

fn is_path_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_mark = matches!(character, '.' | '_' | '-' | '/');
    is_alphanumeric || is_mark
}
