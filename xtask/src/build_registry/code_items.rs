//! The code items of each flavour. `registry/<flavour>/items.toml` lists
//! them, with the crates each one needs in a project. An item takes its
//! fields from ndekoui's `registry.json` at the commit `parity.json` records
//! for it, and its files from this repository, at the places ndekoui's files
//! give.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use toml_edit::{DocumentMut, Item as TomlItem, TableLike};

use super::{
    CrateNeed, Entry, Flavour, Item, ItemFile, PLAIN_FILE_TYPE, PLAIN_FILES_FOLDER,
    UpstreamRegistry, is_name_character, item_info, sha256_hex,
};

const MANIFEST: &str = "items.toml";
/// The files of ndekoui's items whose code ships in the crates, so no item
/// installs them: the tags a motion item can take, and two hooks.
const FILES_IN_CRATES: [&str; 3] = [
    "components/core/motion-elements.ts",
    "hooks/useClickOutside.tsx",
    "hooks/usePreventScroll.tsx",
];
/// `match.ts` in ndekoui, whose name no Rust module can take.
const MATCH_STEM: &str = "match";
const MATCH_MODULE: &str = "matching";
/// The crates a project does not depend on by itself. An item reaches them
/// through its framework or its flavour's crate, as in `leptos::web_sys`:
/// a path that starts with one does not compile in a project.
const OUTSIDE_CRATES: [&str; 6] = [
    "js_sys",
    "serde",
    "serde_json",
    "wasm_bindgen",
    "wasm_bindgen_futures",
    "web_sys",
];
const CRATES_KEY: &str = "crates";
const FILES_KEY: &str = "files";
/// The places of the kinds of files the items have so far. The other kinds
/// get theirs with their first items.
static PLACES: [Place; 7] = [
    Place {
        file_type: "registry:ui",
        upstream_folder: "registry/ndeko/ui/",
        folder: "ui",
        target_folder: "src/components/ui",
        nesting: Nesting::Flat,
    },
    Place {
        file_type: "registry:lib",
        upstream_folder: "registry/ndeko/lib/",
        folder: "lib",
        target_folder: "src/components/lib",
        nesting: Nesting::Flat,
    },
    Place {
        file_type: "registry:hook",
        upstream_folder: "registry/ndeko/hooks/",
        folder: "hooks",
        target_folder: "src/components/hooks",
        nesting: Nesting::Flat,
    },
    Place {
        file_type: "registry:component",
        upstream_folder: "components/core/",
        folder: "core",
        target_folder: "src/components/core",
        nesting: Nesting::Flat,
    },
    Place {
        file_type: "registry:component",
        upstream_folder: "registry/ndeko/components/",
        folder: "components",
        target_folder: "src/components",
        nesting: Nesting::Category,
    },
    Place {
        file_type: "registry:component",
        upstream_folder: "registry/ndeko/blocks/",
        folder: "blocks",
        target_folder: "src/components/blocks",
        nesting: Nesting::ItemFolder,
    },
    Place {
        file_type: "registry:component",
        upstream_folder: "registry/ndeko/templates/",
        folder: "templates",
        target_folder: "src/components/templates",
        nesting: Nesting::ItemFolder,
    },
];
/// The file that draws an item kept in a folder of its own, which is the
/// folder's module: `index.tsx` is `mod.rs`.
const INDEX_STEM: &str = "index";
const FOLDER_MODULE: &str = "mod";
/// The folder of a category's shared parts in ndekoui, and its module.
const PARTS_FOLDER: &str = "_parts";
const PARTS_MODULE: &str = "parts";
/// How a component's own file reaches a part of its category, and how a
/// part reaches another.
const ITEM_PART_PATH: &str = "parts::";
const SIBLING_PART_PATH: &str = "super::";
/// How any file reaches a component's category by its whole path.
const COMPONENTS_PATH: &str = "crate::components::";
const GAP: &str = "gap";
const STATES: [&str; 3] = ["todo", "done", GAP];

/// The crates of this workspace, by name, with their versions.
pub(super) type WorkspaceCrates = BTreeMap<String, String>;

type Rows = serde_json::Map<String, Value>;

/// What the code items of every flavour are read against.
pub(super) struct Inputs<'a> {
    pub(super) workspace: &'a Path,
    pub(super) parity: &'a Value,
    pub(super) crates: &'a WorkspaceCrates,
}

/// Where the files of one kind and one folder sit: in ndekoui, in this
/// repository under `registry/<flavour>/`, and in a project. ndekoui keeps
/// some kinds in more than one folder, such as its `registry:component`
/// files.
struct Place {
    /// The kind, as ndekoui's `registry.json` names it.
    file_type: &'static str,
    upstream_folder: &'static str,
    folder: &'static str,
    target_folder: &'static str,
    nesting: Nesting,
}

/// How ndekoui nests the files of a place.
#[derive(Clone, Copy)]
enum Nesting {
    /// Each file at the place's root: `alert-dialog.tsx`.
    Flat,
    /// Each file in a folder of its category, which it keeps here and in a
    /// project: `button/button-01.tsx`. The parts that some of them share
    /// sit in the category's `_parts` folder, which is its `parts` module:
    /// `notification/_parts/collapse.ts`.
    Category,
    /// Each item in a folder of its own, inside its category's folder:
    /// `features/features-02/index.tsx`. Here the file keeps both folders;
    /// in a project it keeps the item's folder only, as ndekoui installs
    /// it.
    ItemFolder,
}

/// The module path of a file, from its place here and in a project:
/// `features/features_02/mod` and `features_02/mod`.
struct ModulePaths {
    registry: String,
    project: String,
}

/// An entry of a flavour's `items.toml`.
struct Listing {
    name: String,
    crates: Vec<String>,
    /// False for `files = []`: the item's code lives in its crates.
    has_files: bool,
}

/// What `parity.json` records for an item in one flavour.
struct Row<'a> {
    commit: &'a str,
    state: &'a str,
}

/// The code items of `flavour`, in the order of its `items.toml`.
pub(super) fn items(
    inputs: &Inputs,
    registry: &mut UpstreamRegistry,
    flavour: Flavour,
) -> Result<Vec<Item>, String> {
    let manifest = manifest_path(flavour);
    let listings = read_listings(inputs.workspace, &manifest)?;
    let rows = parity_rows(inputs.parity)?;
    check_listed(rows, &listings, flavour)?;

    let mut items = Vec::new();
    for listing in &listings {
        let item = item(inputs, registry, flavour, listing, rows)?;
        items.push(item);
    }
    Ok(items)
}

/// The crates of this workspace and their versions, as `cargo metadata`
/// gives them.
pub(super) fn workspace_crates(workspace: &Path) -> Result<WorkspaceCrates, String> {
    let cargo = env::var_os("CARGO");
    let program = cargo.unwrap_or_else(|| OsString::from("cargo"));
    let manifest = workspace.join("Cargo.toml");
    let mut command = Command::new(program);
    command.args([
        "metadata",
        "--no-deps",
        "--offline",
        "--format-version",
        "1",
    ]);
    command.arg("--manifest-path");
    command.arg(&manifest);
    let output = command
        .output()
        .map_err(|error| format!("Cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr.trim();
        return Err(format!("cargo metadata failed: {reason}"));
    }

    let metadata: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cargo metadata did not print JSON: {error}"))?;
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or("cargo metadata lists no packages")?;
    let mut crates = WorkspaceCrates::new();
    for package in packages {
        let name = package
            .get("name")
            .and_then(Value::as_str)
            .ok_or("cargo metadata lists a package without a name")?;
        let version = package
            .get("version")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("cargo metadata gives {name} no version"))?;
        crates.insert(name.to_string(), version.to_string());
    }
    Ok(crates)
}

fn manifest_path(flavour: Flavour) -> String {
    let flavour_name = flavour.name();
    format!("registry/{flavour_name}/{MANIFEST}")
}

fn read_listings(workspace: &Path, manifest: &str) -> Result<Vec<Listing>, String> {
    let path = workspace.join(manifest);
    let text =
        fs::read_to_string(&path).map_err(|error| format!("Cannot read {manifest}: {error}"))?;
    let document: DocumentMut = text
        .parse()
        .map_err(|error| format!("{manifest} is not valid TOML: {error}"))?;

    let mut listings = Vec::new();
    for (name, value) in document.iter() {
        let table = value
            .as_table_like()
            .ok_or_else(|| format!("{manifest}: `{name}` is not a table"))?;
        let listing = listing(manifest, name, table)?;
        listings.push(listing);
    }
    Ok(listings)
}

fn listing(manifest: &str, name: &str, table: &dyn TableLike) -> Result<Listing, String> {
    for (key, _) in table.iter() {
        let is_crates = key == CRATES_KEY;
        let is_files = key == FILES_KEY;
        let is_known = is_crates || is_files;
        if !is_known {
            return Err(format!("{manifest}: `{name}` has an unknown key `{key}`"));
        }
    }
    let crates_value = table
        .get(CRATES_KEY)
        .ok_or_else(|| format!("{manifest}: `{name}` has no `{CRATES_KEY}`"))?;
    let crates = texts(manifest, name, CRATES_KEY, crates_value)?;
    check_unique(manifest, name, &crates)?;
    let has_files = has_files(manifest, name, table)?;
    Ok(Listing {
        name: name.to_string(),
        crates,
        has_files,
    })
}

/// True unless the listing says `files = []`.
fn has_files(manifest: &str, name: &str, table: &dyn TableLike) -> Result<bool, String> {
    let Some(files_value) = table.get(FILES_KEY) else {
        return Ok(true);
    };
    let files = texts(manifest, name, FILES_KEY, files_value)?;
    if files.is_empty() {
        return Ok(false);
    }
    Err(format!(
        "{manifest}: `{name}.{FILES_KEY}` can only be `[]`, for an item whose code lives in its crates. Otherwise the item's files are ndekoui's."
    ))
}

fn texts(manifest: &str, name: &str, key: &str, value: &TomlItem) -> Result<Vec<String>, String> {
    let array = value
        .as_array()
        .ok_or_else(|| format!("{manifest}: `{name}.{key}` is not a list"))?;
    let mut texts = Vec::new();
    for element in array.iter() {
        let text = element
            .as_str()
            .ok_or_else(|| format!("{manifest}: `{name}.{key}` holds something else than text"))?;
        texts.push(text.to_string());
    }
    Ok(texts)
}

fn check_unique(manifest: &str, name: &str, crates: &[String]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for crate_name in crates {
        let is_new = seen.insert(crate_name.as_str());
        if !is_new {
            return Err(format!(
                "{manifest} gives `{name}` the crate {crate_name} twice"
            ));
        }
    }
    Ok(())
}

fn parity_rows(parity: &Value) -> Result<&Rows, String> {
    let rows = parity.get("items").and_then(Value::as_object);
    rows.ok_or_else(|| "parity.json has no items".to_string())
}

/// What `parity.json` records for `name` in `flavour`.
fn row<'a>(rows: &'a Rows, name: &str, flavour: Flavour) -> Result<Row<'a>, String> {
    let flavour_name = flavour.name();
    let record = rows
        .get(name)
        .ok_or_else(|| format!("parity.json's items have no row for `{name}`"))?;
    let commit = record
        .get("commit")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("parity.json's `{name}` row has no commit"))?;
    let state = record
        .get(flavour_name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("parity.json's `{name}` row has no {flavour_name} state"))?;
    let is_known = STATES.contains(&state);
    if !is_known {
        return Err(format!(
            "parity.json gives `{name}` the {flavour_name} state `{state}`, which is not todo, done or gap"
        ));
    }
    Ok(Row { commit, state })
}

/// A flavour's `items.toml` lists every item of `parity.json` that is not a
/// gap in the flavour, and nothing else.
fn check_listed(rows: &Rows, listings: &[Listing], flavour: Flavour) -> Result<(), String> {
    let flavour_name = flavour.name();
    let manifest = manifest_path(flavour);
    let mut listed = BTreeSet::new();
    for listing in listings {
        let name = listing.name.as_str();
        let has_row = rows.contains_key(name);
        if !has_row {
            return Err(format!(
                "{manifest} lists `{name}`, which has no row in parity.json's items"
            ));
        }
        listed.insert(name);
    }

    for name in rows.keys() {
        let row = row(rows, name, flavour)?;
        let is_gap = row.state == GAP;
        let is_listed = listed.contains(name.as_str());
        let is_listed_gap = is_gap && is_listed;
        if is_listed_gap {
            return Err(format!(
                "{manifest} lists `{name}`, which parity.json records as a gap in {flavour_name}"
            ));
        }
        let is_missing = !is_gap && !is_listed;
        if is_missing {
            return Err(format!(
                "parity.json has `{name}` in {flavour_name}, but {manifest} does not list it"
            ));
        }
    }
    Ok(())
}

fn item(
    inputs: &Inputs,
    registry: &mut UpstreamRegistry,
    flavour: Flavour,
    listing: &Listing,
    rows: &Rows,
) -> Result<Item, String> {
    let name = &listing.name;
    let row = row(rows, name, flavour)?;
    let (position, entry) = upstream_entry(registry, row.commit, name)?;
    let info = item_info(entry, position)?;
    let files = files(inputs.workspace, flavour, listing, entry)?;
    let crates = crate_needs(inputs.crates, flavour, listing)?;
    check_names(inputs.crates, flavour, listing, &files)?;
    check_outside_crates(&files)?;
    Ok(Item {
        info,
        files,
        crates,
    })
}

/// The item called `name` in ndekoui's `registry.json` at `commit`, with its
/// place there.
fn upstream_entry<'a>(
    registry: &'a mut UpstreamRegistry,
    commit: &str,
    name: &str,
) -> Result<(usize, &'a Entry), String> {
    let entries = registry.entries(commit)?;
    for (position, entry) in entries.iter().enumerate() {
        let Some(entry) = entry.as_object() else {
            continue;
        };
        let entry_name = entry.get("name").and_then(Value::as_str);
        let is_named = entry_name == Some(name);
        if is_named {
            return Ok((position, entry));
        }
    }
    Err(format!(
        "`{name}` is not in ndekoui's registry.json at {commit}"
    ))
}

/// The item's files: ndekoui's that no crate holds, at their places in this
/// repository, then
/// the parts of a component's category that they reach and ndekoui does
/// not list, or none when its listing says `files = []`.
fn files(
    workspace: &Path,
    flavour: Flavour,
    listing: &Listing,
    entry: &Entry,
) -> Result<Vec<ItemFile>, String> {
    let mut files = Vec::new();
    if !listing.has_files {
        return Ok(files);
    }
    let name = &listing.name;
    let upstream_files = entry
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("`{name}` has no files in ndekoui's registry.json"))?;
    for upstream_file in upstream_files {
        let upstream_path = upstream_file.get("path").and_then(Value::as_str);
        let is_in_crates = upstream_path.is_some_and(|path| FILES_IN_CRATES.contains(&path));
        if is_in_crates {
            continue;
        }
        let file = mirrored_file(workspace, flavour, name, upstream_file)?;
        files.push(file);
    }
    let parts = reached_parts(workspace, flavour, name, &files)?;
    files.extend(parts);
    Ok(files)
}

/// The parts of its category that a component's files reach and ndekoui
/// does not list, sorted by name: the modules its own file reaches through
/// `parts::`, and the siblings a part reaches through `super::`, followed
/// until none is new. A reached name without a part file is some other
/// module, and is left out.
fn reached_parts(
    workspace: &Path,
    flavour: Flavour,
    owner: &str,
    files: &[ItemFile],
) -> Result<Vec<ItemFile>, String> {
    let place = PLACES
        .iter()
        .find(|place| matches!(place.nesting, Nesting::Category));
    let place = place.ok_or("build-registry has no place for the components")?;
    let mut known = BTreeSet::new();
    let mut pending = Vec::new();
    for file in files {
        queue_shared_parts(&mut pending, &file.content);
        let Some((category, module)) = component_modules(flavour, place, &file.path) else {
            continue;
        };
        let part = part_name(module);
        let Some(part) = part else {
            let reached = reached_modules(&file.content, ITEM_PART_PATH);
            queue_parts(&mut pending, category, reached);
            continue;
        };
        let part_module = part_module_path(category, part);
        known.insert(part_module);
        let reached = reached_modules(&file.content, SIBLING_PART_PATH);
        queue_parts(&mut pending, category, reached);
    }

    let mut parts = BTreeMap::new();
    while let Some((category, part)) = pending.pop() {
        let part_module = part_module_path(&category, &part);
        let is_new = known.insert(part_module.clone());
        if !is_new {
            continue;
        }
        let modules = same_paths(part_module.clone());
        let path = registry_path(flavour, place, &modules);
        let full_path = workspace.join(&path);
        let has_file = full_path.is_file();
        if !has_file {
            continue;
        }
        let file = placed_file(workspace, owner, place, &modules, path)?;
        let reached = reached_modules(&file.content, SIBLING_PART_PATH);
        queue_parts(&mut pending, &category, reached);
        queue_shared_parts(&mut pending, &file.content);
        parts.insert(part_module, file);
    }
    let parts = parts.into_values().collect();
    Ok(parts)
}

/// The module path of a file of the components in this repository, split
/// after its category: `slider` and `slider_08` for
/// `registry/leptos/components/slider/slider_08.rs`, and `slider` and
/// `parts/sliding_figure` for a part of the category.
fn component_modules<'a>(
    flavour: Flavour,
    place: &Place,
    path: &'a str,
) -> Option<(&'a str, &'a str)> {
    let flavour_name = flavour.name();
    let folder = place.folder;
    let prefix = format!("registry/{flavour_name}/{folder}/");
    let module = path.strip_prefix(&prefix)?;
    let module = module.strip_suffix(".rs")?;
    module.split_once('/')
}

/// The part that a module path in a category names: `sliding_figure` for
/// `parts/sliding_figure`, and none for `slider_08`.
fn part_name(module: &str) -> Option<&str> {
    let rest = module.strip_prefix(PARTS_MODULE)?;
    rest.strip_prefix('/')
}

/// Queues the parts that `text` reaches by their whole path, in any
/// category: a template may draw with a part of the backgrounds, through
/// `crate::components::background::parts::loops`.
fn queue_shared_parts(pending: &mut Vec<(String, String)>, text: &str) {
    for (start, _) in text.match_indices(COMPONENTS_PATH) {
        let after = &text[start + COMPONENTS_PATH.len()..];
        let Some((category, rest)) = after.split_once("::") else {
            continue;
        };
        let is_category = category.chars().all(is_identifier_character);
        let reaches_parts = rest.starts_with(ITEM_PART_PATH);
        let is_shared_part = is_category && reaches_parts;
        if !is_shared_part {
            continue;
        }
        let end = rest.find(';').unwrap_or(rest.len());
        let reached = reached_modules(&rest[..end], ITEM_PART_PATH);
        queue_parts(pending, category, reached);
    }
}

fn queue_parts(pending: &mut Vec<(String, String)>, category: &str, parts: Vec<String>) {
    for part in parts {
        let entry = (category.to_string(), part);
        pending.push(entry);
    }
}

/// The modules that `text` reaches through `path`: `sliding_figure` for
/// `parts::sliding_figure::SlidingFigure`, and `a` and `b` for
/// `parts::{a, b::C}`. A path that continues a word, such as
/// `event_parts::`, is another one.
fn reached_modules(text: &str, path: &str) -> Vec<String> {
    let mut modules = Vec::new();
    for (start, _) in text.match_indices(path) {
        let before = text[..start].chars().next_back();
        let continues_a_word = before.is_some_and(is_identifier_character);
        if continues_a_word {
            continue;
        }
        let end = start + path.len();
        let after = &text[end..];
        let group = after.strip_prefix('{');
        let Some(group) = group else {
            push_leading_name(&mut modules, after);
            continue;
        };
        for member in group_members(group) {
            push_leading_name(&mut modules, member);
        }
    }
    modules
}

/// The members of a `{...}` group, from the text after its `{` up to the
/// `}` that closes it: `a` and ` b::{C, D}` for `a, b::{C, D}};`.
fn group_members(group: &str) -> Vec<&str> {
    let mut members = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (index, character) in group.char_indices() {
        let is_top = depth == 0;
        match character {
            '{' => depth += 1,
            '}' if is_top => {
                members.push(&group[start..index]);
                return members;
            }
            '}' => depth -= 1,
            ',' if is_top => {
                members.push(&group[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    members
}

/// Adds the name that `text` starts with, after its spaces, if any.
fn push_leading_name(names: &mut Vec<String>, text: &str) {
    let text = text.trim_start();
    let end = text.find(|character| !is_identifier_character(character));
    let length = end.unwrap_or(text.len());
    let has_name = length > 0;
    if !has_name {
        return;
    }
    let name = text[..length].to_string();
    names.push(name);
}

/// The Rust file of one of ndekoui's files: `registry/ndeko/ui/alert-dialog.tsx`
/// is `registry/<flavour>/ui/alert_dialog.rs`, installed at
/// `src/components/ui/alert_dialog.rs`, `registry/ndeko/lib/recipes.ts`
/// is `registry/<flavour>/lib/recipes.rs`, installed at
/// `src/components/lib/recipes.rs`, `registry/ndeko/hooks/use-timeouts.ts`
/// is `registry/<flavour>/hooks/use_timeouts.rs`, installed at
/// `src/components/hooks/use_timeouts.rs`, `components/core/word-roll.tsx` is
/// `registry/<flavour>/core/word_roll.rs`, installed at
/// `src/components/core/word_roll.rs`,
/// `registry/ndeko/components/button/button-01.tsx` is
/// `registry/<flavour>/components/button/button_01.rs`, installed at
/// `src/components/button/button_01.rs`,
/// `registry/ndeko/components/notification/_parts/collapse.ts` is
/// `registry/<flavour>/components/notification/parts/collapse.rs`, installed
/// at `src/components/notification/parts/collapse.rs`, and
/// `registry/ndeko/blocks/features/features-02/index.tsx` is
/// `registry/<flavour>/blocks/features/features_02/mod.rs`, installed at
/// `src/components/blocks/features_02/mod.rs`, beside its `data.rs`. A
/// plain file is kept once for both flavours:
/// `public/images/scenes/scene-01.svg` is
/// `registry/files/public/images/scenes/scene-01.svg`, installed at
/// ndekoui's target.
fn mirrored_file(
    workspace: &Path,
    flavour: Flavour,
    owner: &str,
    upstream_file: &Value,
) -> Result<ItemFile, String> {
    let upstream_path = upstream_file
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("A file of `{owner}` has no path in ndekoui's registry.json"))?;
    let file_type = upstream_file
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{upstream_path} has no type in ndekoui's registry.json"))?;
    let is_plain = file_type == PLAIN_FILE_TYPE;
    if is_plain {
        return plain_file(workspace, owner, upstream_path, upstream_file);
    }
    let (place, modules) = place_of(upstream_path, file_type)?;
    let path = registry_path(flavour, place, &modules);
    placed_file(workspace, owner, place, &modules, path)
}

/// Where this repository keeps a file of `place`, from its module paths.
fn registry_path(flavour: Flavour, place: &Place, modules: &ModulePaths) -> String {
    let flavour_name = flavour.name();
    let folder = place.folder;
    let registry_module = &modules.registry;
    format!("registry/{flavour_name}/{folder}/{registry_module}.rs")
}

/// The file of `place` that this repository keeps at `path`, with where a
/// project gets it.
fn placed_file(
    workspace: &Path,
    owner: &str,
    place: &Place,
    modules: &ModulePaths,
    path: String,
) -> Result<ItemFile, String> {
    let target_folder = place.target_folder;
    let project_module = &modules.project;
    let target = format!("{target_folder}/{project_module}.rs");
    let full_path = workspace.join(&path);
    let bytes = fs::read(&full_path).map_err(|error| format!("`{owner}` needs {path}: {error}"))?;
    let sha256 = sha256_hex(&bytes);
    let content =
        String::from_utf8(bytes).map_err(|error| format!("{path} is not UTF-8 text: {error}"))?;
    Ok(ItemFile {
        path,
        file_type: place.file_type.to_string(),
        target,
        sha256,
        content,
    })
}

/// One of ndekoui's plain files, the same in both flavours: kept at its
/// path under `registry/files/`, installed at ndekoui's own target.
fn plain_file(
    workspace: &Path,
    owner: &str,
    upstream_path: &str,
    upstream_file: &Value,
) -> Result<ItemFile, String> {
    let target = upstream_file
        .get("target")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{upstream_path} has no target in ndekoui's registry.json"))?;
    let path = format!("{PLAIN_FILES_FOLDER}/{upstream_path}");
    let full_path = workspace.join(&path);
    let bytes = fs::read(&full_path).map_err(|error| format!("`{owner}` needs {path}: {error}"))?;
    let sha256 = sha256_hex(&bytes);
    let content =
        String::from_utf8(bytes).map_err(|error| format!("{path} is not UTF-8 text: {error}"))?;
    Ok(ItemFile {
        path,
        file_type: PLAIN_FILE_TYPE.to_string(),
        target: target.to_string(),
        sha256,
        content,
    })
}

/// The place of one of ndekoui's files, by its kind and its folder, and its
/// module paths: its file name in snake_case, after the folders its place
/// keeps.
fn place_of(upstream_path: &str, file_type: &str) -> Result<(&'static Place, ModulePaths), String> {
    let place = PLACES
        .iter()
        .find(|place| holds(place, upstream_path, file_type));
    let file_name = place.and_then(|place| upstream_path.strip_prefix(place.upstream_folder));
    let placed_file = place.zip(file_name);
    let module = placed_file.and_then(|(place, file_name)| module_paths(place, file_name));
    match (place, module) {
        (Some(place), Some(module)) => Ok((place, module)),
        _ => {
            let placed = placed_kinds();
            Err(format!(
                "{upstream_path} ({file_type}) has no place in the Rust registry yet: build-registry places {placed} so far"
            ))
        }
    }
}

/// Whether `place` holds ndekoui's file at `upstream_path`, of the kind
/// `file_type`.
fn holds(place: &Place, upstream_path: &str, file_type: &str) -> bool {
    let is_kind = place.file_type == file_type;
    let is_in_folder = upstream_path.starts_with(place.upstream_folder);
    is_kind && is_in_folder
}

/// The kinds of files build-registry places, in words: "the registry:ui
/// files of registry/ndeko/ui/ and ...".
fn placed_kinds() -> String {
    let mut kinds = Vec::new();
    for place in &PLACES {
        let file_type = place.file_type;
        let upstream_folder = place.upstream_folder;
        let kind = format!("the {file_type} files of {upstream_folder}");
        kinds.push(kind);
    }
    kinds.join(" and ")
}

/// The module paths of a file under its place: `alert_dialog` for
/// `alert-dialog.tsx`, `button/button_01` for `button/button-01.tsx` and
/// `notification/parts/collapse` for `notification/_parts/collapse.ts` in a
/// place kept by category, and `features/features_02/mod` here but
/// `features_02/mod` in a project for `features/features-02/index.tsx` in
/// a place kept by item folder.
fn module_paths(place: &Place, file_name: &str) -> Option<ModulePaths> {
    match place.nesting {
        Nesting::Flat => {
            let stem = script_stem(file_name)?;
            let module = module_name(stem)?;
            Some(same_paths(module))
        }
        Nesting::Category => {
            let (category, file_name) = file_name.split_once('/')?;
            let category_module = module_name(category)?;
            let part_name = file_name.strip_prefix(PARTS_FOLDER);
            let part_name = part_name.and_then(|rest| rest.strip_prefix('/'));
            let Some(part_name) = part_name else {
                let stem = script_stem(file_name)?;
                let file_module = module_name(stem)?;
                let module = format!("{category_module}/{file_module}");
                return Some(same_paths(module));
            };
            let stem = script_stem(part_name)?;
            let part_module = module_name(stem)?;
            let module = part_module_path(&category_module, &part_module);
            Some(same_paths(module))
        }
        Nesting::ItemFolder => {
            let (category, in_category) = file_name.split_once('/')?;
            let (folder, file_name) = in_category.split_once('/')?;
            let category_module = module_name(category)?;
            let folder_module = module_name(folder)?;
            let stem = script_stem(file_name)?;
            let file_module = item_file_module(stem)?;
            let project = format!("{folder_module}/{file_module}");
            let registry = format!("{category_module}/{project}");
            Some(ModulePaths { registry, project })
        }
    }
}

/// The module path of a part of a category: `notification/parts/collapse`.
fn part_module_path(category_module: &str, part_module: &str) -> String {
    format!("{category_module}/{PARTS_MODULE}/{part_module}")
}

/// The same module path here and in a project.
fn same_paths(module: String) -> ModulePaths {
    let project = module.clone();
    ModulePaths {
        registry: module,
        project,
    }
}

/// The module of a file in an item's folder: `mod` for its `index`, which
/// is the folder's own module, else its name in snake_case.
fn item_file_module(stem: &str) -> Option<String> {
    let is_index = stem == INDEX_STEM;
    if is_index {
        return Some(FOLDER_MODULE.to_string());
    }
    module_name(stem)
}

/// `button` for `button.tsx` or `button.ts`.
fn script_stem(file_name: &str) -> Option<&str> {
    let tsx_stem = file_name.strip_suffix(".tsx");
    if tsx_stem.is_some() {
        return tsx_stem;
    }
    file_name.strip_suffix(".ts")
}

/// A file name in snake_case, when it makes a module name: a lowercase
/// letter, then lowercase letters, digits and dashes.
fn module_name(stem: &str) -> Option<String> {
    let mut characters = stem.chars();
    let first = characters.next()?;
    let starts_with_letter = first.is_ascii_lowercase();
    let rest_is_clean = characters.all(is_name_character);
    let is_usable = starts_with_letter && rest_is_clean;
    if !is_usable {
        return None;
    }
    let is_match_file = stem == MATCH_STEM;
    if is_match_file {
        return Some(MATCH_MODULE.to_string());
    }
    let module = stem.replace('-', "_");
    Some(module)
}

fn crate_needs(
    crates: &WorkspaceCrates,
    flavour: Flavour,
    listing: &Listing,
) -> Result<Vec<CrateNeed>, String> {
    let flavour_name = flavour.name();
    let own = flavour.crate_name();
    let manifest = manifest_path(flavour);
    let name = &listing.name;
    let mut needs = Vec::new();
    for crate_name in &listing.crates {
        let is_own = crate_name == own;
        if !is_own {
            return Err(format!(
                "{manifest} gives `{name}` the crate {crate_name}, but a {flavour_name} item needs {own} only, so far"
            ));
        }
        let version = crates
            .get(crate_name)
            .ok_or_else(|| format!("{crate_name} is not a crate of this workspace"))?;
        let need = CrateNeed {
            name: crate_name.clone(),
            version: version.clone(),
            features: Vec::new(),
        };
        needs.push(need);
    }
    Ok(needs)
}

/// An item's files reach this workspace's crates through the flavour crate
/// only, and its listing gives each crate they name, and only those.
fn check_names(
    crates: &WorkspaceCrates,
    flavour: Flavour,
    listing: &Listing,
    files: &[ItemFile],
) -> Result<(), String> {
    let own = flavour.crate_name();
    let manifest = manifest_path(flavour);
    let name = &listing.name;
    for crate_name in crates.keys() {
        let identifier = crate_identifier(crate_name);
        for file in files {
            let names_it = names_crate(&file.content, &identifier);
            if !names_it {
                continue;
            }
            let path = &file.path;
            let is_own = crate_name == own;
            if !is_own {
                return Err(format!(
                    "{path} names `{identifier}`, but an item reaches this workspace through {own} only"
                ));
            }
            let is_listed = listing.crates.contains(crate_name);
            if !is_listed {
                return Err(format!(
                    "{path} names `{identifier}`, but {manifest} does not give `{name}` the crate {crate_name}"
                ));
            }
        }
    }

    if !listing.has_files {
        return Ok(());
    }
    for crate_name in &listing.crates {
        let identifier = crate_identifier(crate_name);
        let is_named = files_name_crate(files, &identifier);
        if !is_named {
            return Err(format!(
                "{manifest} gives `{name}` the crate {crate_name}, which none of its files names"
            ));
        }
    }
    Ok(())
}

/// Refuses an import that starts with a crate the project may not have.
fn check_outside_crates(files: &[ItemFile]) -> Result<(), String> {
    for file in files {
        for line in file.content.lines() {
            let imported = import_root(line);
            let Some(root) = imported else {
                continue;
            };
            let is_outside = OUTSIDE_CRATES.contains(&root);
            if is_outside {
                let path = &file.path;
                return Err(format!(
                    "{path} imports `{root}`, which a project may not have: import it through the framework or the flavour's crate"
                ));
            }
        }
    }
    Ok(())
}

/// `web_sys` for `use web_sys::Element;`.
fn import_root(line: &str) -> Option<&str> {
    let statement = line.trim_start();
    let private = statement.strip_prefix("pub ").unwrap_or(statement);
    let path = private.strip_prefix("use ")?;
    path.split([':', ';']).next()
}

/// `ndekoui_leptos` for `ndekoui-leptos`.
fn crate_identifier(crate_name: &str) -> String {
    crate_name.replace('-', "_")
}

fn files_name_crate(files: &[ItemFile], identifier: &str) -> bool {
    for file in files {
        let names_it = names_crate(&file.content, identifier);
        if names_it {
            return true;
        }
    }
    false
}

/// Whether `text` holds a path that starts with the crate `identifier`,
/// such as `ndekoui_leptos::cn`.
fn names_crate(text: &str, identifier: &str) -> bool {
    let needle = format!("{identifier}::");
    for (start, _) in text.match_indices(&needle) {
        let before = text[..start].chars().next_back();
        let continues_a_word = before.is_some_and(is_identifier_character);
        if !continues_a_word {
            return true;
        }
    }
    false
}

fn is_identifier_character(character: char) -> bool {
    let is_alphanumeric = character.is_alphanumeric();
    let is_underscore = character == '_';
    is_alphanumeric || is_underscore
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const COMPONENTS: &str = "registry/leptos/components/slider";
    /// The item reaches `listed`, which ndekoui lists too, `rust_only`,
    /// which it does not, and `missing`, which has no file.
    const ITEM: &str = "use super::parts::{listed, rust_only::RustOnly};
use super::parts::missing::Missing;
";
    const LISTED: &str = "pub struct Listed;\n";
    /// `rust_only` reaches its sibling `axis`, and `listed` again.
    const RUST_ONLY: &str = "use super::axis::Axis;\nuse super::listed::Listed;\n";
    const AXIS: &str = "pub struct Axis;\n";
    /// A plain file, which no flavour rewrites.
    const SCENE: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>\n";

    /// Writes `content` at `path` in the slider's folder of `workspace`.
    fn write_file(workspace: &Path, path: &str, content: &str) {
        let full_path = workspace.join(COMPONENTS).join(path);
        let folder = full_path.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        fs::write(&full_path, content).unwrap();
    }

    #[test]
    fn ships_the_rust_parts_an_item_reaches() {
        let process = std::process::id();
        let folder_name = format!("xtask-reached-parts-{process}");
        let workspace = env::temp_dir().join(folder_name);
        write_file(&workspace, "slider_08.rs", ITEM);
        write_file(&workspace, "parts/listed.rs", LISTED);
        write_file(&workspace, "parts/rust_only.rs", RUST_ONLY);
        write_file(&workspace, "parts/axis.rs", AXIS);
        let listing = Listing {
            name: "slider-08".to_string(),
            crates: Vec::new(),
            has_files: true,
        };
        let entry = json!({
            "files": [
                {
                    "path": "registry/ndeko/components/slider/slider-08.tsx",
                    "type": "registry:component",
                },
                {
                    "path": "registry/ndeko/components/slider/_parts/listed.ts",
                    "type": "registry:component",
                },
            ],
        });
        let entry = entry.as_object().unwrap();

        let result = files(&workspace, Flavour::Leptos, &listing, entry);
        fs::remove_dir_all(&workspace).unwrap();
        let files = result.unwrap();

        let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
        let expected_paths = [
            format!("{COMPONENTS}/slider_08.rs"),
            format!("{COMPONENTS}/parts/listed.rs"),
            format!("{COMPONENTS}/parts/axis.rs"),
            format!("{COMPONENTS}/parts/rust_only.rs"),
        ];
        assert_eq!(paths, expected_paths);
        let rust_only = &files[3];
        assert_eq!(rust_only.target, "src/components/slider/parts/rust_only.rs");
        assert_eq!(rust_only.file_type, "registry:component");
        assert_eq!(rust_only.content, RUST_ONLY);
    }

    #[test]
    fn ships_a_plain_file_from_its_shared_copy() {
        let process = std::process::id();
        let folder_name = format!("xtask-plain-files-{process}");
        let workspace = env::temp_dir().join(folder_name);
        let path = "registry/files/public/images/scenes/scene-01.svg";
        let full_path = workspace.join(path);
        let folder = full_path.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        fs::write(&full_path, SCENE).unwrap();
        let listing = Listing {
            name: "sample-scenes".to_string(),
            crates: Vec::new(),
            has_files: true,
        };
        let entry = json!({
            "files": [
                {
                    "path": "public/images/scenes/scene-01.svg",
                    "type": "registry:file",
                    "target": "public/images/scenes/scene-01.svg",
                },
            ],
        });
        let entry = entry.as_object().unwrap();

        let result = files(&workspace, Flavour::Dioxus, &listing, entry);
        fs::remove_dir_all(&workspace).unwrap();
        let files = result.unwrap();

        let [scene] = files.as_slice() else {
            panic!("expected one file, got {}", files.len());
        };
        assert_eq!(scene.path, path);
        assert_eq!(scene.target, "public/images/scenes/scene-01.svg");
        assert_eq!(scene.file_type, "registry:file");
        assert_eq!(scene.content, SCENE);
        let expected_sha256 = sha256_hex(SCENE.as_bytes());
        assert_eq!(scene.sha256, expected_sha256);
    }
}
