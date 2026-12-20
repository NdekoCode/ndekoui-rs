//! The project a command works on: its folder and the framework its
//! `Cargo.toml` depends on.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::DocumentMut;

use crate::ProjectOptions;
use crate::flavour::Flavour;

pub const MANIFEST: &str = "Cargo.toml";

pub struct Project {
    /// The folder of the project's `Cargo.toml`, with every link resolved.
    pub root: PathBuf,
    pub flavour: Flavour,
    /// The project's `Cargo.toml`, as found or given.
    pub manifest: PathBuf,
}

impl Project {
    pub fn open(options: &ProjectOptions) -> Result<Self, String> {
        Self::open_from(options, None)
    }

    /// The project, with the search for `Cargo.toml` starting in `start`, or
    /// in the current folder when `start` is `None`. `--manifest-path` skips
    /// the search.
    pub fn open_from(options: &ProjectOptions, start: Option<&Path>) -> Result<Self, String> {
        let manifest = manifest_path(options, start)?;
        let frameworks = frameworks(&manifest)?;
        let flavour = settle_flavour(options.flavour, &frameworks, &manifest)?;
        let root = project_root(&manifest)?;
        Ok(Self {
            root,
            flavour,
            manifest,
        })
    }
}

/// The flavour to show: the one asked for, or else the project's.
pub fn chosen_flavour(options: &ProjectOptions) -> Result<Flavour, String> {
    if let Some(flavour) = options.flavour {
        return Ok(flavour);
    }
    let project = Project::open(options).map_err(|error| {
        format!("{error}\nOutside a project, pass --flavour leptos or --flavour dioxus.")
    })?;
    Ok(project.flavour)
}

/// The nearest `Cargo.toml` that depends on a framework, or else the nearest
/// one. A Tauri app's `src-tauri` depends on none: its interface is the
/// project above it.
fn manifest_path(options: &ProjectOptions, start: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(path) = &options.manifest_path {
        return Ok(path.clone());
    }
    let (first, shown) = match start {
        Some(folder) => (folder.to_path_buf(), folder.display().to_string()),
        None => (current_folder()?, String::from("this folder")),
    };
    let mut nearest = None;
    for folder in first.ancestors() {
        let candidate = folder.join(MANIFEST);
        if !candidate.is_file() {
            continue;
        }
        let is_settled = options.flavour.is_some();
        let has_framework = !frameworks(&candidate)?.is_empty();
        if is_settled || has_framework {
            return Ok(candidate);
        }
        nearest.get_or_insert(candidate);
    }
    if let Some(manifest) = nearest {
        return Ok(manifest);
    }
    Err(format!(
        "No {MANIFEST} in {shown} or above it. Run the command inside a Leptos or Dioxus project, or pass --manifest-path."
    ))
}

fn current_folder() -> Result<PathBuf, String> {
    env::current_dir().map_err(|error| format!("Cannot read the current folder: {error}"))
}

/// The flavours whose framework the manifest's `[dependencies]` name.
fn frameworks(manifest: &Path) -> Result<Vec<Flavour>, String> {
    let shown = manifest.display();
    let text =
        fs::read_to_string(manifest).map_err(|error| format!("Cannot read {shown}: {error}"))?;
    let document: DocumentMut = text
        .parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))?;
    let crates = dependency_crates(&document);
    let mut found = Vec::new();
    for flavour in Flavour::ALL {
        let is_used = crates.iter().any(|name| name == flavour.name());
        if is_used {
            found.push(flavour);
        }
    }
    Ok(found)
}

/// The crate behind each entry of `[dependencies]`: its key, or its `package`
/// when the entry renames the crate.
fn dependency_crates(document: &DocumentMut) -> Vec<String> {
    let mut crates = Vec::new();
    let Some(section) = document.get("dependencies") else {
        return crates;
    };
    let Some(table) = section.as_table_like() else {
        return crates;
    };
    for (key, entry) in table.iter() {
        let package = entry.get("package");
        let renamed = package.and_then(|value| value.as_str());
        let name = renamed.unwrap_or(key);
        crates.push(name.to_string());
    }
    crates
}

/// The project's flavour is the framework its manifest depends on. `--flavour`
/// decides when the manifest names neither framework or both, and must agree
/// with it otherwise.
fn settle_flavour(
    asked: Option<Flavour>,
    found: &[Flavour],
    manifest: &Path,
) -> Result<Flavour, String> {
    let shown = manifest.display();
    match (asked, found) {
        (None, [only]) => Ok(*only),
        (Some(flavour), [only]) if flavour == *only => Ok(flavour),
        (Some(flavour), [only]) => Err(format!(
            "{shown} depends on {}, so the project takes {} items, not {} ones",
            only.name(),
            only.title(),
            flavour.title()
        )),
        (Some(flavour), _) => Ok(flavour),
        (None, []) => Err(format!(
            "{shown} depends on neither leptos nor dioxus. Pass --flavour leptos or --flavour dioxus."
        )),
        (None, _) => Err(format!(
            "{shown} depends on both leptos and dioxus. Pass --flavour leptos or --flavour dioxus."
        )),
    }
}

/// The folder that holds the manifest, with every link resolved, so that each
/// target can be checked against it.
fn project_root(manifest: &Path) -> Result<PathBuf, String> {
    let folder = match manifest.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    fs::canonicalize(folder)
        .map_err(|error| format!("Cannot read the folder of {}: {error}", manifest.display()))
}
