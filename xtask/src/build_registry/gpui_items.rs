use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::json;
use toml_edit::{DocumentMut, Item as TomlItem};

use super::code_items::{
    check_outside_crates, crate_identifier, files_name_crate, reached_parts, shared_file,
};
use super::imported_needs::{imported_modules, module_owners};
use super::{
    CrateNeed, Flavour, Item, ItemFile, PLAIN_FILE_TYPE, PLAIN_FILES_FOLDER, pretty_json,
    sha256_hex,
};

const MANIFEST: &str = "gpui/Cargo.toml";
const TWIN_FOLDER: &str = "registry/dioxus/";
const FOLDER: &str = "registry/gpui/";
const PLATFORM: &str = "gpui_platform";
const ONLY_GPUI_PICTURES: [&str; 2] = [
    "public/images/crop-placeholder.svg",
    "public/images/crop-placeholder-dark.svg",
];
const OUTSIDE_CRATES: [&str; 3] = ["gpui", "gpui-base", PLATFORM];
// NOTE: The first two are for macOS, the last two for Linux. Each does nothing elsewhere.
const PLATFORM_FEATURES: [&str; 4] = ["font-kit", "runtime_shaders", "wayland", "x11"];

/// The crates a GPUI project needs, at the versions gpui/Cargo.toml pins.
pub(super) struct Crates {
    needs: Vec<CrateNeed>,
}

impl Crates {
    pub(super) fn read(workspace: &Path) -> Result<Self, String> {
        let path = workspace.join(MANIFEST);
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("Cannot read {MANIFEST}: {error}"))?;
        let document: DocumentMut = text
            .parse()
            .map_err(|error| format!("{MANIFEST} is not valid TOML: {error}"))?;
        let settings = document.get("workspace");
        let dependencies = settings.and_then(|settings| settings.get("dependencies"));
        let mut needs = Vec::new();
        for name in OUTSIDE_CRATES {
            let entry = dependencies.and_then(|dependencies| dependencies.get(name));
            let version = entry.and_then(version_of);
            let mut features = Vec::new();
            if name == PLATFORM {
                features.extend(PLATFORM_FEATURES.map(String::from));
            }
            let need = crate_need(name, version, features)?;
            needs.push(need);
        }
        let package = settings.and_then(|settings| settings.get("package"));
        let release = package.and_then(|package| package.get("version"));
        let own_version = release.and_then(TomlItem::as_str);
        let own = crate_need(Flavour::Gpui.crate_name(), own_version, Vec::new())?;
        needs.push(own);
        Ok(Self { needs })
    }

    fn named_by(&self, files: &[ItemFile]) -> Vec<CrateNeed> {
        let mut named = Vec::new();
        for need in &self.needs {
            let identifier = crate_identifier(&need.name);
            let is_named = files_name_crate(files, &identifier);
            if is_named {
                named.push(need.clone());
            }
        }
        named
    }

    fn own(&self) -> Vec<CrateNeed> {
        let name = Flavour::Gpui.crate_name();
        let needs = self.needs.iter();
        needs.filter(|need| need.name == name).cloned().collect()
    }
}

fn version_of(entry: &TomlItem) -> Option<&str> {
    let plain = entry.as_str();
    let in_table = entry.get("version").and_then(TomlItem::as_str);
    plain.or(in_table)
}

fn crate_need(
    name: &str,
    version: Option<&str>,
    features: Vec<String>,
) -> Result<CrateNeed, String> {
    let version = version.ok_or_else(|| format!("{MANIFEST} gives {name} no version"))?;
    Ok(CrateNeed {
        name: name.to_string(),
        version: version.to_string(),
        features,
    })
}

/// The GPUI items whose files are all written, and all the files they import.
pub(super) fn items(
    workspace: &Path,
    crates: &Crates,
    twins: &[Item],
) -> Result<Vec<Item>, String> {
    let mut written = Vec::new();
    for twin in twins {
        let item = written_item(workspace, twin)?;
        written.extend(item);
    }

    // An item that is dropped takes its files with it, which others may import.
    let mut complete = Vec::new();
    let mut is_settled = false;
    while !is_settled {
        let owners = module_owners(&written);
        let mut kept = Vec::new();
        complete.clear();
        for item in &written {
            let whole = with_helpers(workspace, item.clone(), &owners)?;
            let Some(whole) = whole else {
                continue;
            };
            complete.push(whole);
            kept.push(item.clone());
        }
        is_settled = kept.len() == written.len();
        written = kept;
    }

    for item in &mut complete {
        check_outside_crates(&item.files)?;
        let has_code = !item.files.is_empty();
        if has_code {
            item.crates = crates.named_by(&item.files);
        } else {
            item.crates = crates.own();
        }
    }
    Ok(complete)
}

fn written_item(workspace: &Path, twin: &Item) -> Result<Option<Item>, String> {
    let mut files = Vec::new();
    let name = &twin.info.name;
    let has_own_file = twin.files.iter().any(|file| is_own_file(name, file));
    for twin_file in &twin.files {
        let is_plain = twin_file.file_type == PLAIN_FILE_TYPE;
        if is_plain {
            files.push(twin_file.clone());
            continue;
        }
        let file = written_file(workspace, twin_file)?;
        if let Some(file) = file {
            files.push(file);
            continue;
        }
        // GPUI's runtime does the work of some parts: only the item's own file has to be there.
        let is_part = has_own_file && !is_own_file(name, twin_file);
        if !is_part {
            return Ok(None);
        }
    }
    let parts = reached_parts(workspace, Flavour::Gpui, &twin.info.name, &files)?;
    files.extend(parts);
    let pictures = only_gpui_pictures(workspace, &files)?;
    files.extend(pictures);
    Ok(Some(Item {
        info: twin.info.clone(),
        files,
        crates: Vec::new(),
    }))
}

/// The web items draw these pictures in the page, so no item of theirs brings them.
fn only_gpui_pictures(workspace: &Path, files: &[ItemFile]) -> Result<Vec<ItemFile>, String> {
    let mut pictures = Vec::new();
    for target in ONLY_GPUI_PICTURES {
        let name = target.trim_start_matches("public/");
        let is_named = files.iter().any(|file| file.content.contains(name));
        if !is_named {
            continue;
        }
        let path = format!("{PLAIN_FILES_FOLDER}/{target}");
        let content = fs::read_to_string(workspace.join(&path))
            .map_err(|error| format!("Cannot read {path} as text: {error}"))?;
        pictures.push(ItemFile {
            sha256: sha256_hex(content.as_bytes()),
            path,
            file_type: PLAIN_FILE_TYPE.to_string(),
            target: target.to_string(),
            content,
        });
    }
    Ok(pictures)
}

/// `heroes_13/mod.rs` for `heroes-13`, `answer_01.rs` for `answer-01`.
fn is_own_file(name: &str, file: &ItemFile) -> bool {
    let module = name.replace('-', "_");
    let as_file = format!("/{module}.rs");
    let as_folder = format!("/{module}/mod.rs");
    file.path.ends_with(&as_file) || file.path.ends_with(&as_folder)
}

fn written_file(workspace: &Path, twin: &ItemFile) -> Result<Option<ItemFile>, String> {
    let path = twin.path.replacen(TWIN_FOLDER, FOLDER, 1);
    let full_path = workspace.join(&path);
    let is_written = full_path.is_file();
    if !is_written {
        return Ok(None);
    }
    let content = fs::read_to_string(&full_path)
        .map_err(|error| format!("Cannot read {path} as text: {error}"))?;
    let sha256 = sha256_hex(content.as_bytes());
    Ok(Some(ItemFile {
        path,
        file_type: twin.file_type.clone(),
        target: twin.target.clone(),
        sha256,
        content,
    }))
}

/// Adds the shared files that no item brings, such as the ones only GPUI has.
fn with_helpers(
    workspace: &Path,
    mut item: Item,
    owners: &BTreeMap<String, String>,
) -> Result<Option<Item>, String> {
    loop {
        let mut helpers = imported_modules(&item);
        helpers.retain(|module| !owners.contains_key(module));
        if helpers.is_empty() {
            return Ok(Some(item));
        }
        for module in helpers {
            let file = shared_file(workspace, Flavour::Gpui, &item.info.name, &module)?;
            let Some(file) = file else {
                return Ok(None);
            };
            item.files.push(file);
        }
    }
}

/// The theme needs them all: its call goes in the file that starts the app.
pub(super) fn give_every_crate(themes: &mut [Item], crates: &Crates) {
    for theme in themes {
        theme.crates = crates.needs.clone();
    }
}

pub(super) fn keep_known_needs(items: &mut [Item]) {
    let mut names = BTreeSet::new();
    for item in items.iter() {
        names.insert(item.info.name.clone());
    }
    for item in items {
        item.info.needs.retain(|need| names.contains(need));
    }
}

pub(super) fn missing(twins: &[Item], items: &[Item]) -> Vec<String> {
    let mut written = BTreeSet::new();
    for item in items {
        written.insert(item.info.name.as_str());
    }
    let mut missing = Vec::new();
    for twin in twins {
        let name = twin.info.name.as_str();
        let is_written = written.contains(name);
        if !is_written {
            missing.push(name.to_string());
        }
    }
    missing.sort();
    missing
}

pub(super) fn missing_json(names: &[String]) -> Result<Vec<u8>, String> {
    let list = json!({
        "flavour": Flavour::Gpui.name(),
        "items": names,
    });
    pretty_json(&list)
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::super::ItemInfo;
    use super::*;

    const GPUI_MANIFEST: &str = "[workspace.package]
version = \"0.2.0\"

[workspace.dependencies]
gpui = \"=0.3.0\"
gpui-base = \"=1.2.0\"
gpui_platform = { version = \"=0.3.0\", default-features = false }
";
    const BUTTON: &str = "use gpui_base::Button;\nuse ndekoui_gpui::prelude::*;\n";
    const DIALOG: &str =
        "use crate::components::ui::button::Button;\nuse crate::components::ui::wash::Wash;\n";
    const WASH: &str = "use gpui::div;\n";
    const SHEET: &str = "use crate::components::ui::tabs::Tabs;\n";

    fn write_file(workspace: &Path, path: &str, content: &str) {
        let full_path = workspace.join(path);
        let folder = full_path.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        fs::write(&full_path, content).unwrap();
    }

    fn twin(name: &str, needs: &[&str]) -> Item {
        let file = ItemFile {
            path: format!("registry/dioxus/ui/{name}.rs"),
            file_type: "registry:ui".to_string(),
            target: format!("src/components/ui/{name}.rs"),
            sha256: String::new(),
            content: String::new(),
        };
        let info = ItemInfo {
            name: name.to_string(),
            item_type: "registry:ui".to_string(),
            title: String::new(),
            description: String::new(),
            categories: Vec::new(),
            needs: needs.iter().map(ToString::to_string).collect(),
            position: 0,
        };
        Item {
            info,
            files: vec![file],
            crates: Vec::new(),
        }
    }

    fn crate_names(item: &Item) -> Vec<&str> {
        item.crates.iter().map(|need| need.name.as_str()).collect()
    }

    #[test]
    fn lists_the_items_gpui_misses_and_ships_the_files_only_gpui_has() {
        let process = std::process::id();
        let folder_name = format!("xtask-gpui-items-{process}");
        let workspace = env::temp_dir().join(folder_name);
        write_file(&workspace, "gpui/Cargo.toml", GPUI_MANIFEST);
        write_file(&workspace, "registry/gpui/ui/button.rs", BUTTON);
        write_file(&workspace, "registry/gpui/ui/dialog.rs", DIALOG);
        write_file(&workspace, "registry/gpui/ui/wash.rs", WASH);
        write_file(&workspace, "registry/gpui/ui/sheet.rs", SHEET);
        let twins = [
            twin("button", &[]),
            twin("dialog", &["button", "tabs"]),
            twin("sheet", &[]),
            twin("tabs", &[]),
        ];

        let crates = Crates::read(&workspace).unwrap();
        let result = items(&workspace, &crates, &twins);
        fs::remove_dir_all(&workspace).unwrap();
        let mut items = result.unwrap();
        keep_known_needs(&mut items);

        assert_eq!(missing(&twins, &items), ["sheet", "tabs"]);
        let [button, dialog] = items.as_slice() else {
            panic!("expected two items, got {}", items.len());
        };
        assert_eq!(crate_names(button), ["gpui-base", "ndekoui-gpui"]);
        assert_eq!(crate_names(dialog), ["gpui"]);
        assert_eq!(dialog.info.needs, ["button"]);
        let targets: Vec<&str> = dialog
            .files
            .iter()
            .map(|file| file.target.as_str())
            .collect();
        let expected_targets = ["src/components/ui/dialog.rs", "src/components/ui/wash.rs"];
        assert_eq!(targets, expected_targets);
        let platform = &crates.needs[2];
        assert_eq!(platform.version, "=0.3.0");
        assert_eq!(platform.features, PLATFORM_FEATURES);
    }
}
