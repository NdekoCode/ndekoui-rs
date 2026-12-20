//! `cargo xtask build-registry` writes the registry that `cargo ndekoui`
//! reads into `dist/r/rs/`: for each flavour, one JSON file per item and an
//! `index.json` that lists the items. It also writes the Dioxus items in the
//! layout that `dx components` reads, in `dist/dx/`
//! (`build_registry/dx_tree.rs`).
//!
//! An item takes its type, title, description, categories and item
//! dependencies from ndekoui's `registry.json`, at the commit `parity.json`
//! records for it, and its files from this repository. The theme items,
//! `theme` (`ndeko.css`) and the nine colour presets, come from
//! `registry/theme/`. The code items of each flavour are listed in
//! `registry/<flavour>/items.toml`, with the crates they need.
//!
//! With `--check`, nothing is written, and the task fails when a file
//! differs or is not part of the registry.

mod code_items;
mod dx_tree;
mod imported_needs;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::sync_theme::{self, REGISTRY, TARGET as THEME_FOLDER, THEME_TYPE};
use crate::upstream::{self, Upstream};
use crate::workspace::{self, is_unchanged};
use dx_tree::TREE;

const OUTPUT: &str = "dist/r/rs";
const INDEX: &str = "index.json";
const REGISTRY_NAME: &str = "ndekoui";
const HOMEPAGE: &str = "https://ui.ndekocode.dev";
/// How ndekoui's items name the items they need.
const UPSTREAM_ITEM_URL: &str = "https://ui.ndekocode.dev/r/";
/// Where the site serves this registry: `<RUST_ITEM_URL><flavour>/<name>.json`.
const RUST_ITEM_URL: &str = "https://ui.ndekocode.dev/r/rs/";
/// The name the index file takes in each flavour folder.
const RESERVED_NAME: &str = "index";
/// illustration-12 names the points of the dotted map as an item. They are a
/// file of the map's own item, and ndekoui has none by that name.
const POINTS_ADDRESS: &str = "motion-dotted-map-points";
const POINTS_ITEM: &str = "motion-dotted-map";
/// The kind of ndekoui's plain files, such as sample-scenes' images, which
/// both flavours ship as they are.
const PLAIN_FILE_TYPE: &str = "registry:file";
/// Where this repository keeps them, once for both flavours, at ndekoui's
/// path: `public/images/scenes/scene-01.svg` is
/// `registry/files/public/images/scenes/scene-01.svg`.
const PLAIN_FILES_FOLDER: &str = "registry/files";

type Outputs = BTreeMap<String, Vec<u8>>;
type Sources = BTreeMap<String, SourceFile>;
type Entry = Map<String, Value>;
type FlavourItems = (Flavour, Vec<Item>);

#[derive(Clone, Copy)]
enum Flavour {
    Leptos,
    Dioxus,
}

const FLAVOURS: [Flavour; 2] = [Flavour::Leptos, Flavour::Dioxus];

impl Flavour {
    fn name(self) -> &'static str {
        match self {
            Self::Leptos => "leptos",
            Self::Dioxus => "dioxus",
        }
    }

    /// The crate a project adds for the flavour's items.
    fn crate_name(self) -> &'static str {
        match self {
            Self::Leptos => "ndekoui-leptos",
            Self::Dioxus => "ndekoui-dioxus",
        }
    }

    /// Where a project keeps the theme's stylesheets: beside the Tailwind
    /// input its build tool reads, as the starters do.
    fn stylesheet_folder(self) -> &'static str {
        match self {
            Self::Leptos => "style/",
            Self::Dioxus => "",
        }
    }
}

/// What an item takes from ndekoui's `registry.json`.
#[derive(Clone)]
struct ItemInfo {
    name: String,
    item_type: String,
    title: String,
    description: String,
    categories: Vec<String>,
    needs: Vec<String>,
    /// Its place in ndekoui's `registry.json`, at the commit it follows.
    position: usize,
}

/// A file of an item, as this repository holds it.
struct SourceFile {
    path: String,
    file_name: String,
    sha256: String,
    content: String,
}

/// A file of an item: where this repository keeps it, and where a project
/// gets it.
struct ItemFile {
    path: String,
    file_type: String,
    target: String,
    sha256: String,
    content: String,
}

/// A crate an item needs in a project.
struct CrateNeed {
    name: String,
    version: String,
    features: Vec<String>,
}

/// An item of one flavour, as the registry writes it.
struct Item {
    info: ItemInfo,
    files: Vec<ItemFile>,
    crates: Vec<CrateNeed>,
}

/// ndekoui's `registry.json`, read once for each commit an item follows.
struct UpstreamRegistry {
    repository: PathBuf,
    entries: BTreeMap<String, Vec<Value>>,
}

impl UpstreamRegistry {
    fn new(repository: PathBuf) -> Self {
        Self {
            repository,
            entries: BTreeMap::new(),
        }
    }

    /// The items of ndekoui's `registry.json` at `commit`, in its order.
    fn entries(&mut self, commit: &str) -> Result<&[Value], String> {
        let is_read = self.entries.contains_key(commit);
        if !is_read {
            let entries = read_entries(&self.repository, commit)?;
            self.entries.insert(commit.to_string(), entries);
        }
        let entries = &self.entries[commit];
        Ok(entries)
    }

    /// The commits read so far, joined with commas.
    fn commits(&self) -> String {
        let mut commits = Vec::new();
        for commit in self.entries.keys() {
            commits.push(commit.as_str());
        }
        commits.join(", ")
    }
}

struct Settings {
    workspace: PathBuf,
    ndekoui: PathBuf,
    check: bool,
}

impl Settings {
    fn parse(options: &[String]) -> Result<Self, String> {
        let workspace = workspace::root()?;
        let mut ndekoui = workspace::default_ndekoui(&workspace)?;
        let mut check = false;

        let mut remaining = options.iter();
        while let Some(option) = remaining.next() {
            match option.as_str() {
                "--check" => check = true,
                "--ndekoui" => {
                    let path = remaining.next().ok_or("--ndekoui needs a path")?;
                    ndekoui = PathBuf::from(path);
                }
                _ => return Err(format!("Unknown option for build-registry: {option}")),
            }
        }

        Ok(Self {
            workspace,
            ndekoui,
            check,
        })
    }
}

pub fn run(options: &[String]) -> Result<(), String> {
    let settings = Settings::parse(options)?;
    let parity = upstream::read_parity(&settings.workspace)?;
    let theme_commit = parity["theme"]["commit"]
        .as_str()
        .ok_or("parity.json has no theme.commit")?;
    let mut ndekoui = UpstreamRegistry::new(settings.ndekoui);
    let infos = theme_infos(&mut ndekoui, theme_commit)?;
    let sources = theme_sources(&settings.workspace, &infos)?;
    let crates = code_items::workspace_crates(&settings.workspace)?;
    let inputs = code_items::Inputs {
        workspace: &settings.workspace,
        parity: &parity,
        crates: &crates,
    };
    let mut flavours = Vec::new();
    for flavour in FLAVOURS {
        let mut items = theme_items(&infos, &sources, flavour)?;
        let code = code_items::items(&inputs, &mut ndekoui, flavour)?;
        items.extend(code);
        items.sort_by(by_place);
        imported_needs::add(&mut items);
        check_needs(&items)?;
        flavours.push((flavour, items));
    }
    let mut outputs = build(&flavours)?;
    let registry_count = outputs.len();
    let release = release_of(&crates)?;
    let dioxus = dioxus_items(&flavours);
    let tree = dx_tree::outputs(dioxus, release)?;
    let tree_count = tree.len();
    outputs.extend(tree);
    let workspace = &settings.workspace;

    if settings.check {
        return check(workspace, &outputs);
    }
    let changed = write(workspace, &outputs)?;
    let counts = item_counts(&flavours);
    let commits = ndekoui.commits();
    println!("{OUTPUT}: {registry_count} files, {counts} from ndekoui {commits}");
    println!("{TREE}: {tree_count} files for dx components");
    println!("{changed} files changed");
    Ok(())
}

/// The version of this release: the Dioxus crate's, which every crate of the
/// workspace shares.
fn release_of(crates: &code_items::WorkspaceCrates) -> Result<&str, String> {
    let crate_name = Flavour::Dioxus.crate_name();
    let version = crates.get(crate_name);
    let version = version.ok_or_else(|| format!("The workspace has no crate {crate_name}"))?;
    Ok(version)
}

fn dioxus_items(flavours: &[FlavourItems]) -> &[Item] {
    for (flavour, items) in flavours {
        let is_dioxus = matches!(flavour, Flavour::Dioxus);
        if is_dioxus {
            return items;
        }
    }
    &[]
}

/// `12 leptos items and 12 dioxus items`.
fn item_counts(flavours: &[FlavourItems]) -> String {
    let mut parts = Vec::new();
    for (flavour, items) in flavours {
        let flavour_name = flavour.name();
        let count = items.len();
        let part = format!("{count} {flavour_name} items");
        parts.push(part);
    }
    parts.join(" and ")
}

fn read_entries(repository: &Path, commit: &str) -> Result<Vec<Value>, String> {
    let upstream = Upstream::at(repository.to_path_buf(), commit)?;
    let registry_bytes = upstream.read(REGISTRY)?;
    let mut registry: Value = serde_json::from_slice(&registry_bytes)
        .map_err(|error| format!("ndekoui's {REGISTRY} is not valid JSON: {error}"))?;
    let items = registry.get_mut("items").map(Value::take);
    let Some(Value::Array(entries)) = items else {
        return Err("ndekoui's registry.json has no items".to_string());
    };
    Ok(entries)
}

/// The theme items of ndekoui's `registry.json` at `commit`, in its order.
fn theme_infos(registry: &mut UpstreamRegistry, commit: &str) -> Result<Vec<ItemInfo>, String> {
    let entries = registry.entries(commit)?;
    let mut infos = Vec::new();
    for (position, entry) in entries.iter().enumerate() {
        let Some(entry) = entry.as_object() else {
            continue;
        };
        let entry_type = entry.get("type").and_then(Value::as_str);
        let is_theme = entry_type == Some(THEME_TYPE);
        if !is_theme {
            continue;
        }
        let info = item_info(entry, position)?;
        infos.push(info);
    }
    Ok(infos)
}

fn item_info(entry: &Entry, position: usize) -> Result<ItemInfo, String> {
    let name = text_field(entry, "name", "An item")?;
    check_item_name(name)?;
    let item_type = text_field(entry, "type", name)?;
    let title = text_field(entry, "title", name)?;
    let description = text_field(entry, "description", name)?;
    let categories = text_list(entry, "categories", name)?;
    let addresses = text_list(entry, "registryDependencies", name)?;

    let mut needs = Vec::new();
    for address in &addresses {
        let need = needed_name(name, address)?;
        needs.push(need);
    }

    Ok(ItemInfo {
        name: name.to_string(),
        item_type: item_type.to_string(),
        title: title.to_string(),
        description: description.to_string(),
        categories,
        needs,
        position,
    })
}

fn text_field<'a>(entry: &'a Entry, key: &str, owner: &str) -> Result<&'a str, String> {
    let value = entry.get(key).and_then(Value::as_str);
    value.ok_or_else(|| format!("{owner} has no text field `{key}` in ndekoui's registry.json"))
}

/// A list of texts, empty when ndekoui leaves the field out or sets it to
/// null.
fn text_list(entry: &Entry, key: &str, owner: &str) -> Result<Vec<String>, String> {
    let mut texts = Vec::new();
    let Some(value) = entry.get(key) else {
        return Ok(texts);
    };
    if value.is_null() {
        return Ok(texts);
    }
    let values = value
        .as_array()
        .ok_or_else(|| format!("{owner}'s `{key}` is not a list"))?;
    for value in values {
        let text = value
            .as_str()
            .ok_or_else(|| format!("{owner}'s `{key}` holds something else than text"))?;
        texts.push(text.to_string());
    }
    Ok(texts)
}

fn is_name_character(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_dash = character == '-';
    is_letter || is_digit || is_dash
}

/// An item name becomes a file name, so it keeps to lowercase letters,
/// digits and dashes, and leaves `index` to the index.
fn check_item_name(name: &str) -> Result<(), String> {
    let has_characters = !name.is_empty();
    let is_clean = name.chars().all(is_name_character);
    let is_reserved = name == RESERVED_NAME;
    let is_usable = has_characters && is_clean && !is_reserved;
    if is_usable {
        return Ok(());
    }
    Err(format!("`{name}` cannot name a registry file"))
}

/// The item an ndekoui address points to: `https://ui.ndekocode.dev/r/theme.json`
/// is `theme`.
fn needed_name(owner: &str, address: &str) -> Result<String, String> {
    let file = address.strip_prefix(UPSTREAM_ITEM_URL);
    let name = file.and_then(|file| file.strip_suffix(".json"));
    let name = name
        .ok_or_else(|| format!("{owner} needs {address}, which is not an ndekoui item address"))?;
    check_item_name(name)?;
    if name == POINTS_ADDRESS {
        return Ok(POINTS_ITEM.to_string());
    }
    Ok(name.to_string())
}

/// Every item that an item needs must be in the registry too.
fn check_needs(items: &[Item]) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for item in items {
        names.insert(item.info.name.as_str());
    }
    for item in items {
        for need in &item.info.needs {
            let is_known = names.contains(need.as_str());
            if is_known {
                continue;
            }
            let name = &item.info.name;
            return Err(format!(
                "{name} needs {need}, which the Rust registry does not hold yet"
            ));
        }
    }
    Ok(())
}

fn theme_sources(workspace: &Path, items: &[ItemInfo]) -> Result<Sources, String> {
    let mut sources = Sources::new();
    for item in items {
        let source = theme_source(workspace, &item.name)?;
        sources.insert(item.name.clone(), source);
    }
    Ok(sources)
}

fn theme_source(workspace: &Path, item_name: &str) -> Result<SourceFile, String> {
    let file_name = sync_theme::stylesheet_name(item_name);
    let path = format!("{THEME_FOLDER}/{file_name}");
    let full_path = workspace.join(&path);
    let bytes = fs::read(&full_path).map_err(|error| {
        format!("Cannot read {path}: {error}. Run `cargo xtask sync-theme` first.")
    })?;
    let sha256 = sha256_hex(&bytes);
    let content =
        String::from_utf8(bytes).map_err(|error| format!("{path} is not UTF-8 text: {error}"))?;
    Ok(SourceFile {
        path,
        file_name,
        sha256,
        content,
    })
}

/// Items in the order of ndekoui's `registry.json`, each at the commit it
/// follows.
fn by_place(first: &Item, second: &Item) -> Ordering {
    let first_place = (first.info.position, &first.info.name);
    let second_place = (second.info.position, &second.info.name);
    first_place.cmp(&second_place)
}

/// The theme items of one flavour: the same stylesheets, beside the
/// flavour's Tailwind input.
fn theme_items(
    infos: &[ItemInfo],
    sources: &Sources,
    flavour: Flavour,
) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    for info in infos {
        let name = &info.name;
        let source = sources
            .get(name)
            .ok_or_else(|| format!("{name} has no file"))?;
        let file = theme_file(info, source, flavour);
        let item = Item {
            info: info.clone(),
            files: vec![file],
            crates: Vec::new(),
        };
        items.push(item);
    }
    Ok(items)
}

fn theme_file(info: &ItemInfo, source: &SourceFile, flavour: Flavour) -> ItemFile {
    let folder = flavour.stylesheet_folder();
    let file_name = &source.file_name;
    let target = format!("{folder}{file_name}");
    ItemFile {
        path: source.path.clone(),
        file_type: info.item_type.clone(),
        target,
        sha256: source.sha256.clone(),
        content: source.content.clone(),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut pairs = Vec::new();
    for byte in digest.iter() {
        let pair = format!("{byte:02x}");
        pairs.push(pair);
    }
    pairs.concat()
}

fn build(flavours: &[FlavourItems]) -> Result<Outputs, String> {
    let mut outputs = Outputs::new();
    for (flavour, items) in flavours {
        let flavour_name = flavour.name();
        let mut entries = Vec::new();
        for item in items {
            let name = &item.info.name;
            let item_json = item_json(item, *flavour);
            let item_path = format!("{OUTPUT}/{flavour_name}/{name}.json");
            let item_bytes = pretty_json(&item_json)?;
            outputs.insert(item_path, item_bytes);
            let entry = index_entry(item, *flavour);
            entries.push(entry);
        }
        let index = json!({
            "name": REGISTRY_NAME,
            "homepage": HOMEPAGE,
            "flavour": flavour_name,
            "items": entries,
        });
        let index_path = format!("{OUTPUT}/{flavour_name}/{INDEX}");
        let index_bytes = pretty_json(&index)?;
        outputs.insert(index_path, index_bytes);
    }
    Ok(outputs)
}

/// An item's file without its content, as the index lists it.
fn file_entry(file: &ItemFile) -> Entry {
    let mut entry = Entry::new();
    entry.insert("path".to_string(), json!(file.path));
    entry.insert("type".to_string(), json!(file.file_type));
    entry.insert("target".to_string(), json!(file.target));
    entry.insert("sha256".to_string(), json!(file.sha256));
    entry
}

/// The addresses of the items an item needs, in the same flavour.
fn need_addresses(info: &ItemInfo, flavour: Flavour) -> Vec<String> {
    let flavour_name = flavour.name();
    let mut addresses = Vec::new();
    for need in &info.needs {
        let address = format!("{RUST_ITEM_URL}{flavour_name}/{need}.json");
        addresses.push(address);
    }
    addresses
}

/// The crates an item needs, as `cargo ndekoui add` writes them into a
/// project's `Cargo.toml`.
fn crate_entries(item: &Item) -> Vec<Value> {
    let mut entries = Vec::new();
    for need in &item.crates {
        let entry = json!({
            "name": need.name,
            "version": need.version,
            "features": need.features,
        });
        entries.push(entry);
    }
    entries
}

/// The item file a project installs from: its files carry their content.
fn item_json(item: &Item, flavour: Flavour) -> Value {
    let info = &item.info;
    let flavour_name = flavour.name();
    let dependencies = crate_entries(item);
    let needs = need_addresses(info, flavour);
    let mut files = Vec::new();
    for file in &item.files {
        let mut entry = file_entry(file);
        entry.insert("content".to_string(), json!(file.content));
        files.push(entry);
    }
    json!({
        "name": info.name,
        "type": info.item_type,
        "title": info.title,
        "description": info.description,
        "flavour": flavour_name,
        "dependencies": dependencies,
        "registryDependencies": needs,
        "files": files,
        "categories": info.categories,
    })
}

/// An item as the index lists it: the same fields, without the flavour,
/// which the index gives once, and without the files' content.
fn index_entry(item: &Item, flavour: Flavour) -> Value {
    let info = &item.info;
    let dependencies = crate_entries(item);
    let needs = need_addresses(info, flavour);
    let mut files = Vec::new();
    for file in &item.files {
        let entry = file_entry(file);
        files.push(entry);
    }
    json!({
        "name": info.name,
        "type": info.item_type,
        "title": info.title,
        "description": info.description,
        "dependencies": dependencies,
        "registryDependencies": needs,
        "files": files,
        "categories": info.categories,
    })
}

/// JSON with two spaces of indentation and a final newline, as ndekoui
/// writes its registry.
fn pretty_json(value: &Value) -> Result<Vec<u8>, String> {
    let mut text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("Cannot write the registry as JSON: {error}"))?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// The files that the registry no longer has, from the workspace root: the
/// `.json` files of the flavour folders, and any file of the dx tree.
fn stale_files(workspace: &Path, outputs: &Outputs) -> Result<Vec<String>, String> {
    let mut stale = Vec::new();
    for flavour in FLAVOURS {
        let flavour_name = flavour.name();
        let relative_folder = format!("{OUTPUT}/{flavour_name}");
        let folder = workspace.join(&relative_folder);
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries {
            let shown = folder.display();
            let entry = entry.map_err(|error| format!("Cannot list {shown}: {error}"))?;
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            let relative = format!("{relative_folder}/{name}");
            let is_json = name.ends_with(".json");
            let is_known = outputs.contains_key(&relative);
            if is_json && !is_known {
                stale.push(relative);
            }
        }
    }
    let tree_stale = dx_tree::stale_files(workspace, outputs)?;
    stale.extend(tree_stale);
    Ok(stale)
}

/// Writes the registry's files, each named from the workspace root.
fn write(workspace: &Path, outputs: &Outputs) -> Result<usize, String> {
    let mut changed = 0;
    for (relative, content) in outputs {
        let path = workspace.join(relative);
        if is_unchanged(&path, content) {
            continue;
        }
        let folder = path.parent().ok_or("A registry file has no folder")?;
        let shown_folder = folder.display();
        fs::create_dir_all(folder)
            .map_err(|error| format!("Cannot create {shown_folder}: {error}"))?;
        let shown = path.display();
        fs::write(&path, content).map_err(|error| format!("Cannot write {shown}: {error}"))?;
        changed += 1;
    }

    for relative in stale_files(workspace, outputs)? {
        let path = workspace.join(&relative);
        let shown = path.display();
        fs::remove_file(&path).map_err(|error| format!("Cannot remove {shown}: {error}"))?;
        changed += 1;
    }
    Ok(changed)
}

fn check(workspace: &Path, outputs: &Outputs) -> Result<(), String> {
    let mut problems = Vec::new();

    for (relative, content) in outputs {
        let path = workspace.join(relative);
        if is_unchanged(&path, content) {
            continue;
        }
        problems.push(format!(
            "{relative} is missing or differs from the registry"
        ));
    }

    for relative in stale_files(workspace, outputs)? {
        problems.push(format!("{relative} is not part of the registry"));
    }

    if problems.is_empty() {
        let count = outputs.len();
        println!("{OUTPUT} and {TREE}: {count} files match the registry");
        return Ok(());
    }
    let report = problems.join("\n");
    Err(format!(
        "{report}\nRun `cargo xtask build-registry` to write them."
    ))
}
