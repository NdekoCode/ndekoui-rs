//! The crates the items need, merged into the project's `Cargo.toml` with
//! `toml_edit`, which keeps the rest of the file as it is. Until the crates
//! are published, a project reaches them through git, at the tag of their
//! version in the repository this tool is built from. An entry the manifest
//! already has stays as it is: it may point at a copy of the crate on
//! purpose.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value as JsonValue;
use toml_edit::{Array, DocumentMut, InlineTable, Item as TomlItem, TableLike, Value};

use crate::flavour::Flavour;
use crate::project::{MANIFEST, Project};
use crate::registry::Item;
use crate::tailwind;

/// The repository of this tool, which also holds the crates the items use.
pub const CRATES_REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// A release of the crates is tagged `v` and its version, as ndekoui's are.
const TAG_PREFIX: &str = "v";
const DEPENDENCIES: &str = "dependencies";
const GIT: &str = "git";
const TAG: &str = "tag";
const FEATURES: &str = "features";
const PACKAGE: &str = "package";
const LINE_FEED: &str = "\n";
const CRLF: &str = "\r\n";

/// A crate an item needs, as the registry writes it.
#[derive(Deserialize)]
struct CrateNeed {
    name: String,
    version: String,
    #[serde(default)]
    features: Vec<String>,
}

/// One crate, with what every item asks of it.
struct Need {
    name: String,
    version: String,
    features: Vec<String>,
    items: Vec<String>,
}

/// What `add` does with a crate.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CrateAction {
    /// The manifest does not name the crate yet.
    Add,
    /// The manifest names it as `add` would.
    Same,
    /// The manifest names it otherwise, and stays as it is.
    Keep,
}

impl CrateAction {
    pub fn label(self) -> &'static str {
        match self {
            CrateAction::Add => "add",
            CrateAction::Same => "same",
            CrateAction::Keep => "keep",
        }
    }
}

pub struct CrateStep {
    pub name: String,
    /// The entry as `add` writes it, or as the manifest has it.
    pub entry: String,
    /// The entry `add` writes, for the note on a kept one.
    pub wanted: String,
    pub action: CrateAction,
}

/// The manifest as `add` leaves it.
pub struct ManifestPlan {
    pub path: PathBuf,
    /// The manifest's file name, for the messages.
    pub name: String,
    pub content: String,
    pub steps: Vec<CrateStep>,
}

impl ManifestPlan {
    pub fn writes(&self) -> bool {
        let added = self.added();
        added > 0
    }

    pub fn added(&self) -> usize {
        let steps = self.steps.iter();
        steps.filter(|step| step.action == CrateAction::Add).count()
    }
}

/// The manifest with each crate the items need. Nothing is written here.
pub fn plan(project: &Project, items: &[Item]) -> Result<ManifestPlan, String> {
    let needs = needs(project.flavour, items)?;
    let path = project.manifest.clone();
    let name = manifest_name(&project.manifest);
    let mut steps = Vec::new();
    let has_needs = !needs.is_empty();
    if !has_needs {
        let content = String::new();
        return Ok(ManifestPlan {
            path,
            name,
            content,
            steps,
        });
    }

    let shown = path.display().to_string();
    let text =
        fs::read_to_string(&path).map_err(|error| format!("Cannot read {shown}: {error}"))?;
    let mut document: DocumentMut = text
        .parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))?;
    let table = dependencies(&mut document, &shown)?;
    let was_sorted = is_sorted(table);
    for need in needs {
        let step = merge_need(table, need);
        steps.push(step);
    }
    let adds_one = steps.iter().any(|step| step.action == CrateAction::Add);
    let keeps_order = adds_one && was_sorted;
    if keeps_order {
        table.sort_values();
    }
    let written = document.to_string();
    let newline = tailwind::newline_of(&text);
    let content = with_newline(&written, newline);
    Ok(ManifestPlan {
        path,
        name,
        content,
        steps,
    })
}

/// Writes the manifest when it gains a crate.
pub fn apply(plan: &ManifestPlan) -> Result<(), String> {
    let writes = plan.writes();
    if !writes {
        return Ok(());
    }
    fs::write(&plan.path, &plan.content)
        .map_err(|error| format!("Cannot write {}: {error}", plan.path.display()))
}

fn manifest_name(manifest: &Path) -> String {
    let Some(name) = manifest.file_name() else {
        return MANIFEST.to_string();
    };
    let name = name.to_string_lossy();
    name.into_owned()
}

/// The crates of the items, each once, in the order they come.
fn needs(flavour: Flavour, items: &[Item]) -> Result<Vec<Need>, String> {
    let mut needs: Vec<Need> = Vec::new();
    for item in items {
        for value in &item.dependencies {
            let asked = crate_need(&item.name, value)?;
            check_need(flavour, &item.name, &asked)?;
            let known = needs.iter_mut().find(|need| need.name == asked.name);
            let Some(need) = known else {
                let items = vec![item.name.clone()];
                let need = Need {
                    name: asked.name,
                    version: asked.version,
                    features: asked.features,
                    items,
                };
                needs.push(need);
                continue;
            };
            merge_features(need, asked, &item.name)?;
        }
    }
    Ok(needs)
}

fn crate_need(item: &str, value: &JsonValue) -> Result<CrateNeed, String> {
    let copy = value.clone();
    serde_json::from_value(copy).map_err(|error| {
        format!("`{item}` names a crate it needs in a way cargo ndekoui cannot read: {error}")
    })
}

/// An item of a flavour reaches the flavour's own crate only, so far, so no
/// registry can bring another crate into the project.
fn check_need(flavour: Flavour, item: &str, need: &CrateNeed) -> Result<(), String> {
    let own = flavour.crate_name();
    let is_own = need.name == own;
    if !is_own {
        return Err(format!(
            "`{item}` needs the crate {}, and this version of cargo ndekoui adds {own} only to a {} project",
            need.name,
            flavour.title()
        ));
    }
    let is_version = is_plain_version(&need.version);
    if !is_version {
        return Err(format!(
            "`{item}` needs {} at `{}`, which is not a version",
            need.name, need.version
        ));
    }
    for feature in &need.features {
        let is_feature = is_feature_name(feature);
        if !is_feature {
            return Err(format!(
                "`{item}` needs {} with the feature `{feature}`, which is not a feature name",
                need.name
            ));
        }
    }
    Ok(())
}

/// Two items that need one crate need the same version of it, and the
/// project gets every feature either asks for.
fn merge_features(need: &mut Need, asked: CrateNeed, item: &str) -> Result<(), String> {
    let is_same_version = need.version == asked.version;
    if !is_same_version {
        let first = &need.items[0];
        return Err(format!(
            "`{first}` needs {} {} and `{item}` needs {}: a project takes one version of a crate",
            need.name, need.version, asked.version
        ));
    }
    for feature in asked.features {
        let is_known = need.features.contains(&feature);
        if !is_known {
            need.features.push(feature);
        }
    }
    let item = item.to_string();
    need.items.push(item);
    Ok(())
}

/// `0.1.0`, or a pre-release such as `0.2.0-alpha.1`. It names a git tag.
fn is_plain_version(version: &str) -> bool {
    let first = version.chars().next();
    let starts_with_digit = first.is_some_and(|character| character.is_ascii_digit());
    let is_clean = version.chars().all(is_version_character);
    starts_with_digit && is_clean
}

fn is_version_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_separator = matches!(character, '.' | '-' | '+');
    is_alphanumeric || is_separator
}

fn is_feature_name(feature: &str) -> bool {
    let has_characters = !feature.is_empty();
    let is_clean = feature.chars().all(is_feature_character);
    has_characters && is_clean
}

fn is_feature_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_separator = matches!(character, '_' | '-' | '+' | '.');
    is_alphanumeric || is_separator
}

/// The `[dependencies]` table, created when the manifest has none.
fn dependencies<'a>(
    document: &'a mut DocumentMut,
    shown: &str,
) -> Result<&'a mut dyn TableLike, String> {
    let has_table = document.contains_key(DEPENDENCIES);
    if !has_table {
        let table = toml_edit::table();
        document.insert(DEPENDENCIES, table);
    }
    let section = &mut document[DEPENDENCIES];
    let Some(table) = section.as_table_like_mut() else {
        return Err(format!("`{DEPENDENCIES}` in {shown} is not a table"));
    };
    Ok(table)
}

/// Whether the crates the table names on their own lines come in
/// alphabetical order: a new crate then takes its place among them, and
/// goes last otherwise.
fn is_sorted(table: &dyn TableLike) -> bool {
    let mut previous: Option<&str> = None;
    for (key, entry) in table.iter() {
        let is_value = entry.is_value();
        if !is_value {
            continue;
        }
        if let Some(before) = previous {
            let is_in_order = before <= key;
            if !is_in_order {
                return false;
            }
        }
        previous = Some(key);
    }
    true
}

/// The crate's entry, added when the table lacks it.
fn merge_need(table: &mut dyn TableLike, need: Need) -> CrateStep {
    let value = entry_value(&need);
    let written = value.to_string();
    let wanted = format!("{} = {}", need.name, written.trim());
    let found = find_entry(table, &need.name);
    let Some(key) = found else {
        let entry = TomlItem::Value(value);
        table.insert(&need.name, entry);
        let shown = wanted.clone();
        return CrateStep {
            name: need.name,
            entry: shown,
            wanted,
            action: CrateAction::Add,
        };
    };
    let mut action = CrateAction::Keep;
    let mut entry = format!("[{DEPENDENCIES}.{key}]");
    if let Some(current) = table.get(&key) {
        let is_same = matches_need(current, &need);
        if is_same {
            action = CrateAction::Same;
        }
        entry = entry_text(&key, current);
    }
    CrateStep {
        name: need.name,
        entry,
        wanted,
        action,
    }
}

/// `{ git = "https://github.com/NdekoCode/ndekoui-rs", tag = "v0.1.0" }`,
/// with the features when the items ask for some.
fn entry_value(need: &Need) -> Value {
    let tag = format!("{TAG_PREFIX}{}", need.version);
    let mut table = InlineTable::new();
    table.insert(GIT, Value::from(CRATES_REPOSITORY));
    table.insert(TAG, Value::from(tag));
    let has_features = !need.features.is_empty();
    if has_features {
        let names = need.features.iter().map(String::as_str);
        let features = Array::from_iter(names);
        table.insert(FEATURES, Value::Array(features));
    }
    Value::InlineTable(table)
}

/// The key of the entry that names the crate, under its own name or renamed
/// with `package`.
fn find_entry(table: &dyn TableLike, name: &str) -> Option<String> {
    for (key, entry) in table.iter() {
        let is_named = key == name;
        let package = entry.get(PACKAGE);
        let renamed = package.and_then(TomlItem::as_str);
        let is_renamed_crate = renamed == Some(name);
        let names_crate = is_named || is_renamed_crate;
        if names_crate {
            return Some(key.to_string());
        }
    }
    None
}

/// Whether the entry reaches the crate as `add` writes it: from the same
/// repository, at the same tag, with every feature the items need.
fn matches_need(entry: &TomlItem, need: &Need) -> bool {
    let tag = format!("{TAG_PREFIX}{}", need.version);
    let git = entry.get(GIT);
    let repository = git.and_then(TomlItem::as_str);
    let written_tag = entry.get(TAG);
    let entry_tag = written_tag.and_then(TomlItem::as_str);
    let is_same_repository = repository == Some(CRATES_REPOSITORY);
    let is_same_tag = entry_tag == Some(tag.as_str());
    let has_features = has_every_feature(entry, &need.features);
    is_same_repository && is_same_tag && has_features
}

fn has_every_feature(entry: &TomlItem, wanted: &[String]) -> bool {
    let features = entry.get(FEATURES);
    let listed = features.and_then(TomlItem::as_array);
    for feature in wanted {
        let is_listed = listed.is_some_and(|array| lists(array, feature));
        if !is_listed {
            return false;
        }
    }
    true
}

fn lists(array: &Array, feature: &str) -> bool {
    for value in array.iter() {
        let name = value.as_str();
        let is_feature = name == Some(feature);
        if is_feature {
            return true;
        }
    }
    false
}

/// The entry as the manifest writes it, on one line when it is a value.
fn entry_text(key: &str, entry: &TomlItem) -> String {
    let Some(value) = entry.as_value() else {
        return format!("[{DEPENDENCIES}.{key}]");
    };
    let written = value.to_string();
    let trimmed = written.trim();
    format!("{key} = {trimmed}")
}

/// toml_edit writes `\n` between lines: a manifest that uses `\r\n` keeps it.
fn with_newline(text: &str, newline: &str) -> String {
    let is_crlf = newline == CRLF;
    if !is_crlf {
        return text.to_string();
    }
    let unified = text.replace(CRLF, LINE_FEED);
    unified.replace(LINE_FEED, CRLF)
}
