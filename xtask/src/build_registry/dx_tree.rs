use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{CrateNeed, Entry, Item, ItemFile, Outputs, PLAIN_FILE_TYPE, pretty_json};
use crate::sync_theme::{self, BASE_THEME, THEME_TYPE};

pub(super) const TREE: &str = "dist/dx";
const MANIFEST: &str = "component.json";
const MODULE_FILE: &str = "mod.rs";
const COMPONENTS_FOLDER: &str = "src/components";
const PARTS_MODULE: &str = "parts";
const CATEGORY_PARTS_PATH: &str = "super::parts::";
const OWN_PARTS_PATH: &str = "self::parts::";
const REGISTRY_ITEM_PATHS: [&str; 3] = [
    "crate::components::ui::",
    "crate::components::lib::",
    "crate::components::hooks::",
];
const DX_ITEM_PATH: &str = "crate::components::";
const CORE_TARGET_FOLDER: &str = "src/components/core/";
const CORE_ITEM_PATH: &str = "crate::components::core::";
const CORE_ITEM_PREFIX: &str = "motion_";
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const TAG_PREFIX: &str = "v";
const ROOT_NAME: &str = "ndekoui-rs";
const ROOT_DESCRIPTION: &str = "ndekoui for Rust. Its Dioxus items for dx are in dist/dx.";
const TREE_NAME: &str = "ndekoui";
const TREE_DESCRIPTION: &str = "The Dioxus items of ndekoui, as dx components adds them.";

struct CrateAsk<'a> {
    version: &'a str,
    features: BTreeSet<&'a str>,
}

type Crates<'a> = BTreeMap<&'a str, CrateAsk<'a>>;

struct PathRewrite {
    installed: String,
    dx: String,
}

struct Needs<'a> {
    components: Vec<String>,
    crates: Crates<'a>,
}

pub(super) fn outputs(items: &[Item], release: &str) -> Result<Outputs, String> {
    let tag = format!("{TAG_PREFIX}{release}");
    let mut outputs = Outputs::new();
    let mut members = Vec::new();
    let core_paths = core_rewrites(items)?;
    for item in items {
        let has_files = has_code(item);
        if !has_files {
            continue;
        }
        let module = module_name(&item.info.name)?;
        let needs = item_needs(item, items)?;
        let manifest = item_manifest(item, &module, &needs, &tag);
        let manifest_path = format!("{TREE}/{module}/{MANIFEST}");
        let manifest_bytes = pretty_json(&manifest)?;
        outputs.insert(manifest_path, manifest_bytes);
        let files = folder_files(item, &module, &core_paths)?;
        for (file_name, content) in files {
            let path = format!("{TREE}/{module}/{file_name}");
            outputs.insert(path, content.into_bytes());
        }
        members.push(module);
    }

    let tree = json!({
        "name": TREE_NAME,
        "description": TREE_DESCRIPTION,
        "members": members,
    });
    let tree_path = format!("{TREE}/{MANIFEST}");
    let tree_bytes = pretty_json(&tree)?;
    outputs.insert(tree_path, tree_bytes);

    let root = json!({
        "name": ROOT_NAME,
        "description": ROOT_DESCRIPTION,
        "members": [TREE],
    });
    let root_bytes = pretty_json(&root)?;
    outputs.insert(MANIFEST.to_string(), root_bytes);
    Ok(outputs)
}

pub(super) fn stale_files(workspace: &Path, outputs: &Outputs) -> Result<Vec<String>, String> {
    let mut stale = Vec::new();
    let mut folders = vec![TREE.to_string()];
    while let Some(relative_folder) = folders.pop() {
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
            let path = entry.path();
            if path.is_dir() {
                folders.push(relative);
                continue;
            }
            let is_known = outputs.contains_key(&relative);
            if !is_known {
                stale.push(relative);
            }
        }
    }
    stale.sort();
    Ok(stale)
}

fn module_name(item_name: &str) -> Result<String, String> {
    let module = item_name.replace('-', "_");
    let first = module.chars().next();
    let starts_with_letter = first.is_some_and(|character| character.is_ascii_lowercase());
    if !starts_with_letter {
        return Err(format!("`{item_name}` cannot name a Rust module for dx"));
    }
    Ok(module)
}

fn find_item<'a>(items: &'a [Item], name: &str) -> Result<&'a Item, String> {
    let found = items.iter().find(|item| item.info.name == name);
    found.ok_or_else(|| format!("The Dioxus registry has no item {name}"))
}

fn has_code(item: &Item) -> bool {
    for file in &item.files {
        let is_plain = file.file_type == PLAIN_FILE_TYPE;
        if !is_plain {
            return true;
        }
    }
    false
}

fn add_crates<'a>(crates: &mut Crates<'a>, needs: &'a [CrateNeed]) {
    for need in needs {
        let name = need.name.as_str();
        let empty_ask = CrateAsk {
            version: need.version.as_str(),
            features: BTreeSet::new(),
        };
        let ask = crates.entry(name).or_insert(empty_ask);
        for feature in &need.features {
            ask.features.insert(feature.as_str());
        }
    }
}

fn item_needs<'a>(item: &'a Item, items: &'a [Item]) -> Result<Needs<'a>, String> {
    let mut components = Vec::new();
    let mut crates = Crates::new();
    add_crates(&mut crates, &item.crates);
    for need in &item.info.needs {
        let needed = find_item(items, need)?;
        let has_files = has_code(needed);
        if has_files {
            let module = module_name(need)?;
            components.push(module);
            continue;
        }
        let needs_more = !needed.info.needs.is_empty();
        if needs_more {
            return Err(format!(
                "{need} has no files and needs other items, which the dx tree cannot pass on"
            ));
        }
        add_crates(&mut crates, &needed.crates);
    }
    Ok(Needs { components, crates })
}

fn component_dependency(module: &str, tag: &str) -> Value {
    json!({
        "name": module,
        "git": REPOSITORY,
        "rev": tag,
    })
}

fn cargo_dependency(name: &str, ask: &CrateAsk) -> Value {
    let version = ask.version;
    let tag = format!("{TAG_PREFIX}{version}");
    let mut dependency = Entry::new();
    dependency.insert("name".to_string(), json!(name));
    let has_features = !ask.features.is_empty();
    if has_features {
        dependency.insert("features".to_string(), json!(ask.features));
    }
    dependency.insert("default_features".to_string(), json!(true));
    dependency.insert("git".to_string(), json!(REPOSITORY));
    dependency.insert("rev".to_string(), json!(tag));
    Value::Object(dependency)
}

fn item_manifest(item: &Item, module: &str, needs: &Needs, tag: &str) -> Value {
    let mut manifest = Entry::new();
    manifest.insert("name".to_string(), json!(module));
    manifest.insert("description".to_string(), json!(item.info.description));

    let has_components = !needs.components.is_empty();
    if has_components {
        let mut dependencies = Vec::new();
        for component in &needs.components {
            let dependency = component_dependency(component, tag);
            dependencies.push(dependency);
        }
        manifest.insert("componentDependencies".to_string(), json!(dependencies));
    }

    let has_crates = !needs.crates.is_empty();
    if has_crates {
        let mut dependencies = Vec::new();
        for (name, ask) in &needs.crates {
            let dependency = cargo_dependency(name, ask);
            dependencies.push(dependency);
        }
        manifest.insert("cargoDependencies".to_string(), json!(dependencies));
    }

    manifest.insert("exclude".to_string(), json!([MANIFEST]));
    Value::Object(manifest)
}

fn core_rewrites(items: &[Item]) -> Result<Vec<PathRewrite>, String> {
    let mut rewrites = Vec::new();
    for item in items {
        for file in &item.files {
            let file_name = file.target.strip_prefix(CORE_TARGET_FOLDER);
            let file_module = file_name.and_then(|file_name| file_name.strip_suffix(".rs"));
            let Some(file_module) = file_module else {
                continue;
            };
            let module = module_name(&item.info.name)?;
            let is_own = is_own_core_module(&module, file_module);
            let mut dx = format!("{DX_ITEM_PATH}{module}::");
            if !is_own {
                dx = format!("{dx}{file_module}::");
            }
            let installed = format!("{CORE_ITEM_PATH}{file_module}::");
            rewrites.push(PathRewrite { installed, dx });
        }
    }
    Ok(rewrites)
}

fn folder_files(
    item: &Item,
    module: &str,
    core_paths: &[PathRewrite],
) -> Result<Vec<(String, String)>, String> {
    let name = &item.info.name;
    let has_several = item.files.len() > 1;
    let has_parts = item.files.iter().any(is_part_file);
    if has_parts {
        return with_parts_files(item, module, core_paths);
    }
    let is_core = item.files.iter().all(is_core_file);
    if has_several && is_core {
        return core_item_files(item, module, core_paths);
    }
    if has_several {
        return folder_item_files(item, module, core_paths);
    }
    let [file] = item.files.as_slice() else {
        return Err(format!("{name} has no file"));
    };
    let is_theme = item.info.item_type == THEME_TYPE;
    if !is_theme {
        let code = dx_paths(&file.content, core_paths, name)?;
        return Ok(vec![(MODULE_FILE.to_string(), code)]);
    }
    let path = Path::new(&file.path);
    let file_name = path.file_name();
    let stylesheet = file_name.and_then(|file_name| file_name.to_str());
    let stylesheet = stylesheet.ok_or_else(|| format!("{name}'s file has no usable name"))?;
    let module_doc = theme_module(item, module, stylesheet);
    Ok(vec![
        (MODULE_FILE.to_string(), module_doc),
        (stylesheet.to_string(), file.content.clone()),
    ])
}

fn folder_item_files(
    item: &Item,
    module: &str,
    core_paths: &[PathRewrite],
) -> Result<Vec<(String, String)>, String> {
    let name = &item.info.name;
    let mut files = Vec::new();
    let mut has_module_file = false;
    for file in &item.files {
        let target = Path::new(&file.target);
        let folder = target.parent().and_then(Path::file_name);
        let is_in_own_folder = folder.is_some_and(|folder| folder == module);
        let file_name = target.file_name().and_then(|file_name| file_name.to_str());
        let placed_name = file_name.filter(|_| is_in_own_folder);
        let Some(file_name) = placed_name else {
            return Err(format!(
                "{name} installs {} outside a folder of its own, which the dx tree has no layout for yet",
                file.target
            ));
        };
        let is_module_file = file_name == MODULE_FILE;
        if is_module_file {
            has_module_file = true;
        }
        let code = dx_paths(&file.content, core_paths, name)?;
        files.push((file_name.to_string(), code));
    }
    if !has_module_file {
        return Err(format!(
            "{name} has several files and no {MODULE_FILE} to declare them"
        ));
    }
    Ok(files)
}

fn part_file_name(target: &str) -> Option<&str> {
    let in_components = target.strip_prefix(COMPONENTS_FOLDER)?;
    let in_components = in_components.strip_prefix('/')?;
    let (_, in_category) = in_components.split_once('/')?;
    let (folder, file_name) = in_category.split_once('/')?;
    let is_parts_folder = folder == PARTS_MODULE;
    let is_file = !file_name.contains('/');
    let is_part = is_parts_folder && is_file;
    is_part.then_some(file_name)
}

fn is_own_core_module(module: &str, file_module: &str) -> bool {
    let bare_module = module.strip_prefix(CORE_ITEM_PREFIX);
    let is_bare = bare_module == Some(file_module);
    is_bare || module == file_module
}

fn is_core_file(file: &ItemFile) -> bool {
    file.target.starts_with(CORE_TARGET_FOLDER)
}

fn core_item_files(
    item: &Item,
    module: &str,
    core_paths: &[PathRewrite],
) -> Result<Vec<(String, String)>, String> {
    let name = &item.info.name;
    let mut own_code = None;
    let mut files = Vec::new();
    let mut declarations = String::new();
    for file in &item.files {
        let code = dx_paths(&file.content, core_paths, name)?;
        let file_name = file.target.strip_prefix(CORE_TARGET_FOLDER);
        let file_module = file_name.and_then(|file_name| file_name.strip_suffix(".rs"));
        let Some(file_module) = file_module else {
            return Err(format!("{name} installs {}, no core file", file.target));
        };
        let is_own = is_own_core_module(module, file_module);
        if is_own {
            own_code = Some(code);
            continue;
        }
        let declaration =
            format!("\n/// A file of this component alone.\npub mod {file_module};\n");
        declarations.push_str(&declaration);
        files.push((format!("{file_module}.rs"), code));
    }
    let own_code = own_code.ok_or_else(|| format!("{name} has no core file of its own"))?;
    files.push((MODULE_FILE.to_string(), format!("{own_code}{declarations}")));
    Ok(files)
}

fn is_part_file(file: &ItemFile) -> bool {
    let part = part_file_name(&file.target);
    part.is_some()
}

fn part_category(target: &str) -> Option<&str> {
    let in_components = target.strip_prefix(COMPONENTS_FOLDER)?;
    let in_components = in_components.strip_prefix('/')?;
    let (category, _) = in_components.split_once('/')?;
    Some(category)
}

fn with_parts_files(
    item: &Item,
    module: &str,
    core_paths: &[PathRewrite],
) -> Result<Vec<(String, String)>, String> {
    let name = &item.info.name;
    let mut files = Vec::new();
    let mut part_modules = Vec::new();
    let mut own_files = 0;
    let own_count = item.files.iter().filter(|file| !is_part_file(file)).count();
    let part_files = item.files.iter().filter(|file| is_part_file(file));
    let categories: BTreeSet<&str> = part_files
        .filter_map(|file| part_category(&file.target))
        .collect();
    for file in &item.files {
        let mut code = dx_paths(&file.content, core_paths, name)?;
        for category in &categories {
            let shared_path = format!("{DX_ITEM_PATH}{category}::{PARTS_MODULE}::");
            let own_path = format!("{DX_ITEM_PATH}{module}::{PARTS_MODULE}::");
            code = code.replace(&shared_path, &own_path);
        }
        let part = part_file_name(&file.target);
        let Some(part_file) = part else {
            let file_name = Path::new(&file.target).file_name();
            let file_name = file_name.and_then(|file_name| file_name.to_str());
            let is_side_file = own_count > 1 && file_name != Some(MODULE_FILE);
            if is_side_file {
                let file_name = file_name
                    .ok_or_else(|| format!("{name}'s {} has no usable name", file.target))?;
                files.push((file_name.to_string(), code));
                continue;
            }
            own_files += 1;
            let own_code = code.replace(CATEGORY_PARTS_PATH, OWN_PARTS_PATH);
            let module_code = format!(
                "{own_code}\n/// The parts this component shares with others of its category.\npub mod {PARTS_MODULE};\n"
            );
            files.push((MODULE_FILE.to_string(), module_code));
            continue;
        };
        let stem = part_file.strip_suffix(".rs");
        let Some(stem) = stem else {
            return Err(format!(
                "{name} has the part {} which is no Rust file",
                file.target
            ));
        };
        part_modules.push(stem.to_string());
        let path = format!("{PARTS_MODULE}/{part_file}");
        files.push((path, code));
    }
    let has_one_own_file = own_files == 1;
    if !has_one_own_file {
        return Err(format!(
            "{name} has parts and {own_files} module files of its own, where the dx tree needs one"
        ));
    }
    part_modules.sort();
    let mut parts_module = String::new();
    for part_module in &part_modules {
        let line = format!("pub mod {part_module};\n");
        parts_module.push_str(&line);
    }
    let parts_path = format!("{PARTS_MODULE}/{MODULE_FILE}");
    files.push((parts_path, parts_module));
    Ok(files)
}

fn dx_paths(content: &str, core_paths: &[PathRewrite], name: &str) -> Result<String, String> {
    let mut code = content.to_string();
    for rewrite in core_paths {
        code = code.replace(&rewrite.installed, &rewrite.dx);
    }
    let reaches_core = code.contains(CORE_ITEM_PATH);
    if reaches_core {
        return Err(format!(
            "{name} reaches a core component by a path the dx tree cannot rewrite"
        ));
    }
    for registry_path in REGISTRY_ITEM_PATHS {
        code = code.replace(registry_path, DX_ITEM_PATH);
    }
    Ok(code)
}

fn import_line(module: &str, stylesheet: &str) -> String {
    format!("@import \"./{COMPONENTS_FOLDER}/{module}/{stylesheet}\";")
}

fn theme_module(item: &Item, module: &str, stylesheet: &str) -> String {
    let title = &item.info.title;
    let import = import_line(module, stylesheet);
    let is_base = item.info.name == BASE_THEME;
    if is_base {
        return format!(
            r#"//! {title}.
//!
//! Its stylesheet, `{stylesheet}`, sits beside this file. Import it in
//! `tailwind.css` after Tailwind, and let `dark:` follow the `.dark` class:
//!
//! ```css
//! @import "tailwindcss";
//! {import}
//! @custom-variant dark (&:is(.dark *));
//! ```
"#
        );
    }
    let base_stylesheet = sync_theme::stylesheet_name(BASE_THEME);
    let base_import = import_line(BASE_THEME, &base_stylesheet);
    format!(
        r#"//! {title}.
//!
//! Its stylesheet, `{stylesheet}`, sits beside this file. Import it in
//! `tailwind.css` after the theme's own:
//!
//! ```css
//! {base_import}
//! {import}
//! ```
"#
    )
}
