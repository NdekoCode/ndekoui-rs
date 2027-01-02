use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value as JsonValue;
use toml_edit::{Array, DocumentMut, InlineTable, Item as TomlItem, TableLike, Value};

use crate::flavour::Flavour;
use crate::project::{MANIFEST, Project};
use crate::registry::Item;
use crate::tailwind;
use crate::writes::Writes;

pub const CRATES_REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const TAG_PREFIX: &str = "v";
const DEPENDENCIES: &str = "dependencies";
const GIT: &str = "git";
const TAG: &str = "tag";
const VERSION: &str = "version";
const EXACT: char = '=';
const FEATURES: &str = "features";
const PACKAGE: &str = "package";
const LINE_FEED: &str = "\n";
const CRLF: &str = "\r\n";

#[derive(Deserialize)]
struct CrateNeed {
    name: String,
    version: String,
    #[serde(default)]
    features: Vec<String>,
}

struct Need {
    name: String,
    version: String,
    is_own: bool,
    features: Vec<String>,
    items: Vec<String>,
}

/// What happens to an entry that names an older version of ndekoui's crate.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Older {
    Keep,
    Raise,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CrateAction {
    Add,
    Raise,
    Same,
    Keep,
}

impl CrateAction {
    pub fn label(self) -> &'static str {
        match self {
            CrateAction::Add => "add",
            CrateAction::Raise => "raise",
            CrateAction::Same => "same",
            CrateAction::Keep => "keep",
        }
    }
}

pub struct CrateStep {
    pub name: String,
    pub entry: String,
    pub wanted: String,
    pub action: CrateAction,
    /// The entry names an older version, which `ndekoui update` can raise.
    pub is_older: bool,
}

pub struct ManifestPlan {
    pub path: PathBuf,
    pub name: String,
    pub content: String,
    pub steps: Vec<CrateStep>,
}

impl ManifestPlan {
    pub fn writes(&self) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|step| matches!(step.action, CrateAction::Add | CrateAction::Raise))
    }

    pub fn raises(&self) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|step| step.action == CrateAction::Raise)
    }

    pub fn added(&self) -> usize {
        let steps = self.steps.iter();
        steps.filter(|step| step.action == CrateAction::Add).count()
    }
}

pub fn plan(project: &Project, items: &[&Item], older: Older) -> Result<ManifestPlan, String> {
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
        let step = merge_need(table, need, older);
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

pub fn apply(plan: &ManifestPlan, writes: &mut Writes) -> Result<(), String> {
    let has_changes = plan.writes();
    if !has_changes {
        return Ok(());
    }
    let shown = plan.path.display().to_string();
    writes.write(&plan.path, &shown, &plan.content)
}

/// What Cargo.toml says of ndekoui's own crate.
pub fn own_entry(project: &Project) -> Result<Option<String>, String> {
    let shown = project.manifest.display();
    let text = fs::read_to_string(&project.manifest)
        .map_err(|error| format!("Cannot read {shown}: {error}"))?;
    let document: DocumentMut = text
        .parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))?;
    let Some(table) = document.get(DEPENDENCIES).and_then(TomlItem::as_table_like) else {
        return Ok(None);
    };
    let Some(key) = find_entry(table, project.flavour.crate_name()) else {
        return Ok(None);
    };
    Ok(table.get(&key).map(|entry| {
        let tag = entry.get(TAG).and_then(TomlItem::as_str);
        match tag {
            Some(tag) => format!("{key} {tag}"),
            None => entry_text(&key, entry),
        }
    }))
}

fn manifest_name(manifest: &Path) -> String {
    let Some(name) = manifest.file_name() else {
        return MANIFEST.to_string();
    };
    let name = name.to_string_lossy();
    name.into_owned()
}

/// Whether the crates an item names can be added to a project.
pub fn check_needs(flavour: Flavour, item: &Item) -> Result<(), String> {
    for value in &item.dependencies {
        let asked = crate_need(&item.name, value)?;
        check_need(flavour, item, &asked)?;
    }
    Ok(())
}

fn needs(flavour: Flavour, items: &[&Item]) -> Result<Vec<Need>, String> {
    let mut needs: Vec<Need> = Vec::new();
    for item in items {
        for value in &item.dependencies {
            let asked = crate_need(&item.name, value)?;
            check_need(flavour, item, &asked)?;
            let known = needs.iter_mut().find(|need| need.name == asked.name);
            let Some(need) = known else {
                let items = vec![item.name.clone()];
                let is_own = asked.name == flavour.crate_name();
                let need = Need {
                    is_own,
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
        format!("`{item}` names a crate it needs in a way ndekoui cannot read: {error}")
    })
}

fn check_need(flavour: Flavour, item: &Item, need: &CrateNeed) -> Result<(), String> {
    let item_name = &item.name;
    let own = flavour.crate_name();
    let is_own = need.name == own;
    let outside = flavour.outside_crates();
    let is_outside = outside.contains(&need.name.as_str());
    // NOTE: ndekoui's own items stay on a short list. Those of another registry bring the crates they use.
    let is_from_elsewhere = item.origin.is_some();
    let is_known = is_own || is_outside || is_from_elsewhere;
    if !is_known {
        let known = [&[own], outside].concat();
        let listed = known.join(", ");
        return Err(format!(
            "`{item_name}` needs the crate {}, and this version of ndekoui adds {listed} only to a {} project",
            need.name,
            flavour.title()
        ));
    }
    let is_named = is_crate_name(&need.name);
    if !is_named {
        return Err(format!(
            "`{item_name}` needs `{}`, which is not a crate name",
            need.name
        ));
    }
    let mut version = need.version.as_str();
    if !is_own {
        version = without_exact(version);
    }
    let is_version = is_plain_version(version);
    if !is_version {
        return Err(format!(
            "`{item_name}` needs {} at `{}`, which is not a version",
            need.name, need.version
        ));
    }
    for feature in &need.features {
        let is_feature = is_feature_name(feature);
        if !is_feature {
            return Err(format!(
                "`{item_name}` needs {} with the feature `{feature}`, which is not a feature name",
                need.name
            ));
        }
    }
    Ok(())
}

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

fn without_exact(version: &str) -> &str {
    version.strip_prefix(EXACT).unwrap_or(version)
}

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

fn is_crate_name(name: &str) -> bool {
    let first = name.chars().next();
    let starts_with_letter = first.is_some_and(|character| character.is_ascii_alphabetic());
    let is_clean = name.chars().all(is_crate_character);
    starts_with_letter && is_clean
}

fn is_crate_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_separator = matches!(character, '_' | '-');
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

fn merge_need(table: &mut dyn TableLike, need: Need, older: Older) -> CrateStep {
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
            is_older: false,
        };
    };
    let mut action = CrateAction::Keep;
    let mut entry = format!("[{DEPENDENCIES}.{key}]");
    let mut is_older = false;
    if let Some(current) = table.get_mut(&key) {
        let is_same = matches_need(current, &need);
        if is_same {
            action = CrateAction::Same;
        }
        is_older = names_older(current, &need);
        if is_older && older == Older::Raise {
            set_tag(current, &need.version);
            action = CrateAction::Raise;
        }
        entry = entry_text(&key, current);
    }
    CrateStep {
        name: need.name,
        entry,
        wanted,
        action,
        is_older,
    }
}

/// Whether the entry takes ndekoui's own repository, at a tag before the one that is needed.
fn names_older(entry: &TomlItem, need: &Need) -> bool {
    let repository = entry.get(GIT).and_then(TomlItem::as_str);
    let is_own = need.is_own && repository == Some(CRATES_REPOSITORY);
    if !is_own || !has_every_feature(entry, &need.features) {
        return false;
    }
    let tag = entry.get(TAG).and_then(TomlItem::as_str);
    let version = tag.and_then(|tag| tag.strip_prefix(TAG_PREFIX));
    version.is_some_and(|version| is_before(version, &need.version))
}

fn set_tag(entry: &mut TomlItem, version: &str) {
    let Some(current) = entry.get_mut(TAG).and_then(TomlItem::as_value_mut) else {
        return;
    };
    let around = current.decor().clone();
    let mut tag = Value::from(format!("{TAG_PREFIX}{version}"));
    *tag.decor_mut() = around;
    *current = tag;
}

/// False when one of the two is not three plain numbers.
pub fn is_before(version: &str, other: &str) -> bool {
    match (numbers(version), numbers(other)) {
        (Some(version), Some(other)) => version < other,
        _ => false,
    }
}

fn numbers(version: &str) -> Option<[u64; 3]> {
    let parts: Result<Vec<u64>, _> = version.split('.').map(str::parse).collect();
    parts.ok()?.try_into().ok()
}

fn entry_value(need: &Need) -> Value {
    let has_features = !need.features.is_empty();
    let is_version_alone = !need.is_own && !has_features;
    if is_version_alone {
        return Value::from(need.version.as_str());
    }
    let mut table = InlineTable::new();
    if need.is_own {
        let tag = format!("{TAG_PREFIX}{}", need.version);
        table.insert(GIT, Value::from(CRATES_REPOSITORY));
        table.insert(TAG, Value::from(tag));
    } else {
        table.insert(VERSION, Value::from(need.version.as_str()));
    }
    if has_features {
        let names = need.features.iter().map(String::as_str);
        let features = Array::from_iter(names);
        table.insert(FEATURES, Value::Array(features));
    }
    Value::InlineTable(table)
}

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

fn matches_need(entry: &TomlItem, need: &Need) -> bool {
    if !need.is_own {
        return matches_version(entry, need);
    }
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

fn matches_version(entry: &TomlItem, need: &Need) -> bool {
    let plain = entry.as_str();
    let in_table = entry.get(VERSION).and_then(TomlItem::as_str);
    let written = plain.or(in_table).map(without_exact);
    let wanted = without_exact(&need.version);
    let is_same_version = written == Some(wanted);
    let has_features = has_every_feature(entry, &need.features);
    is_same_version && has_features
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

fn entry_text(key: &str, entry: &TomlItem) -> String {
    let Some(value) = entry.as_value() else {
        return format!("[{DEPENDENCIES}.{key}]");
    };
    let written = value.to_string();
    let trimmed = written.trim();
    format!("{key} = {trimmed}")
}

pub fn with_newline(text: &str, newline: &str) -> String {
    let is_crlf = newline == CRLF;
    if !is_crlf {
        return text.to_string();
    }
    let unified = text.replace(CRLF, LINE_FEED);
    unified.replace(LINE_FEED, CRLF)
}
