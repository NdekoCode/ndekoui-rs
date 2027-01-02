use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::workspace::{self, is_unchanged};

const STARTERS: [(&str, &str); 5] = [
    ("LEPTOS", "leptos-csr"),
    ("LEPTOS_SSR", "leptos-ssr"),
    ("LEPTOS_TAURI", "leptos-tauri"),
    ("DIOXUS", "dioxus"),
    ("GPUI", "gpui"),
];
const SOURCE: &str = "starters";
const TARGET: &str = "cli/templates";
const LIST: &str = "cli/src/templates.rs";
// Cargo leaves a folder that has a Cargo.toml out of the package it publishes,
// and git reads each .gitignore it finds.
const STORED_SUFFIX: &str = ".stored";
const RENAMED: [&str; 2] = ["Cargo.toml", ".gitignore"];

pub fn run(options: &[String]) -> Result<(), String> {
    let is_check = match options {
        [] => false,
        [only] if only == "--check" => true,
        _ => return Err("sync-templates takes --check only".to_string()),
    };
    let workspace = workspace::root()?;
    let files = expected_files(&workspace)?;
    let stale = stale_files(&workspace, &files)?;
    let mut changed = Vec::new();
    for (shown, content) in &files {
        let path = workspace.join(shown);
        if !is_unchanged(&path, content) {
            changed.push(shown.clone());
        }
    }
    changed.extend(stale.iter().cloned());

    if is_check {
        if changed.is_empty() {
            println!("{TARGET}: {} files, as in {SOURCE}", files.len());
            return Ok(());
        }
        let listed = changed.join("\n");
        return Err(format!(
            "{listed}\nOut of date. Run `cargo xtask sync-templates`."
        ));
    }
    for shown in &stale {
        fs::remove_file(workspace.join(shown))
            .map_err(|error| format!("Cannot remove {shown}: {error}"))?;
    }
    for (shown, content) in &files {
        write(&workspace.join(shown), content)?;
    }
    println!("{TARGET}: {} files, {} changed", files.len(), changed.len());
    Ok(())
}

fn expected_files(workspace: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut files = BTreeMap::new();
    let mut list = String::from(
        "// Written by `cargo xtask sync-templates` from starters/. Do not edit.\n\npub type Files = &'static [(&'static str, &'static [u8])];\n",
    );
    for (constant, starter) in STARTERS {
        list.push_str(&format!(
            "\n#[rustfmt::skip]\npub const {constant}: Files = &[\n"
        ));
        for target in tracked_files(workspace, starter)? {
            let path = workspace.join(SOURCE).join(starter).join(&target);
            let content = fs::read(&path)
                .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
            let stored = stored_name(&target);
            files.insert(format!("{TARGET}/{starter}/{stored}"), content);
            list.push_str(&format!(
                "    (\"{target}\", include_bytes!(\"../templates/{starter}/{stored}\")),\n"
            ));
        }
        list.push_str("];\n");
    }
    files.insert(LIST.to_string(), list.into_bytes());
    Ok(files)
}

fn stored_name(target: &str) -> String {
    let name = target.rsplit('/').next().unwrap_or(target);
    let is_renamed = RENAMED.contains(&name);
    if is_renamed {
        return format!("{target}{STORED_SUFFIX}");
    }
    target.to_string()
}

/// The files git knows, so that a build left in a starter never goes into a template.
fn tracked_files(workspace: &Path, starter: &str) -> Result<Vec<String>, String> {
    let folder = workspace.join(SOURCE).join(starter);
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(&folder)
        .output()
        .map_err(|error| format!("Cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!("git cannot list {}", folder.display()));
    }
    let listed = String::from_utf8_lossy(&output.stdout);
    let names = listed.split('\0').filter(|name| !name.is_empty());
    Ok(names.map(str::to_string).collect())
}

fn stale_files(
    workspace: &Path,
    expected: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<String>, String> {
    let mut stale = Vec::new();
    let mut folders = vec![PathBuf::from(TARGET)];
    while let Some(folder) = folders.pop() {
        let path = workspace.join(&folder);
        if !path.is_dir() {
            continue;
        }
        let entries = fs::read_dir(&path)
            .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("Cannot read a file: {error}"))?;
            let shown = folder.join(entry.file_name());
            if entry.path().is_dir() {
                folders.push(shown);
                continue;
            }
            let shown = shown.to_string_lossy().replace('\\', "/");
            if !expected.contains_key(&shown) {
                stale.push(shown);
            }
        }
    }
    Ok(stale)
}

fn write(path: &Path, content: &[u8]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)
            .map_err(|error| format!("Cannot create {}: {error}", folder.display()))?;
    }
    fs::write(path, content).map_err(|error| format!("Cannot write {}: {error}", path.display()))
}
