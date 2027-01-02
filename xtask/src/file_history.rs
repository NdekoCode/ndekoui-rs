//! What each file of the registry was in the versions that were published.
//! `ndekoui update` reads it to tell an old copy from a file that someone changed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::workspace::{self, is_unchanged};

const OUTPUT: &str = "dist/r/rs";
/// A dot keeps it apart from the items, whose names have none.
pub const FILE_NAME: &str = "index.history.json";
const FLAVOURS: [&str; 3] = ["leptos", "dioxus", "gpui"];
/// Each merge to main is published, and the first one was this version.
const FIRST_RELEASE: &str = "v0.1.0";
const MAIN: &str = "origin/main";

type Hashes = BTreeMap<String, BTreeSet<String>>;

#[derive(Deserialize)]
struct Index {
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    files: Vec<ItemFile>,
}

#[derive(Deserialize)]
struct ItemFile {
    target: String,
    sha256: String,
}

pub fn run(options: &[String]) -> Result<(), String> {
    let is_check = match options {
        [] => false,
        [only] if only == "--check" => true,
        _ => return Err("file-history takes --check only".to_string()),
    };
    let workspace = workspace::root()?;
    let commits = published_commits(&workspace)?;
    for flavour in FLAVOURS {
        let content = history_of(&workspace, flavour, &commits)?;
        let shown = format!("{OUTPUT}/{flavour}/{FILE_NAME}");
        let path = workspace.join(&shown);
        if is_unchanged(&path, &content) {
            println!("{shown}: up to date");
            continue;
        }
        if is_check {
            return Err(format!(
                "{shown} is out of date. Run `cargo xtask file-history`."
            ));
        }
        fs::write(&path, &content).map_err(|error| format!("Cannot write {shown}: {error}"))?;
        println!("{shown}: written");
    }
    Ok(())
}

fn history_of(workspace: &Path, flavour: &str, commits: &[String]) -> Result<Vec<u8>, String> {
    let relative = format!("{OUTPUT}/{flavour}/index.json");
    let path = workspace.join(&relative);
    let current = fs::read(&path).map_err(|error| format!("Cannot read {relative}: {error}"))?;
    let current = hashes_of(&current, &relative)?;
    let mut older = Hashes::new();
    for commit in commits {
        let place = format!("{commit}:{relative}");
        // The GPUI registry came after the first version.
        let Some(index) = shown_by_git(workspace, &place)? else {
            continue;
        };
        for (target, hashes) in hashes_of(&index, &place)? {
            older.entry(target).or_default().extend(hashes);
        }
    }
    let nothing = BTreeSet::new();
    for (target, hashes) in &mut older {
        let now = current.get(target).unwrap_or(&nothing);
        hashes.retain(|hash| !now.contains(hash));
    }
    older.retain(|_, hashes| !hashes.is_empty());
    let mut text = serde_json::to_string_pretty(&older)
        .map_err(|error| format!("Cannot write {FILE_NAME} as JSON: {error}"))?;
    text.push('\n');
    Ok(text.into_bytes())
}

fn hashes_of(index: &[u8], place: &str) -> Result<Hashes, String> {
    let index: Index = serde_json::from_slice(index)
        .map_err(|error| format!("{place} is not a registry index: {error}"))?;
    let mut hashes = Hashes::new();
    for file in index.items.into_iter().flat_map(|item| item.files) {
        hashes.entry(file.target).or_default().insert(file.sha256);
    }
    Ok(hashes)
}

fn published_commits(workspace: &Path) -> Result<Vec<String>, String> {
    let range = format!("{FIRST_RELEASE}..{MAIN}");
    let arguments = ["rev-list", "--first-parent", &range, "--", OUTPUT];
    let listed = git(workspace, &arguments)?.ok_or_else(|| {
        format!("git does not know {range}. Fetch the whole history first: git fetch --tags --unshallow origin")
    })?;
    let listed = String::from_utf8_lossy(&listed);
    let mut commits = vec![FIRST_RELEASE.to_string()];
    commits.extend(listed.lines().map(str::to_string));
    Ok(commits)
}

fn shown_by_git(workspace: &Path, place: &str) -> Result<Option<Vec<u8>>, String> {
    git(workspace, &["show", place])
}

/// None when git refuses, which it does for a file that a commit does not have.
fn git(workspace: &Path, arguments: &[&str]) -> Result<Option<Vec<u8>>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(arguments)
        .output()
        .map_err(|error| format!("Cannot run git: {error}"))?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(Some(output.stdout))
}
