use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::DocumentMut;

use crate::ProjectOptions;
use crate::flavour::Flavour;

pub const MANIFEST: &str = "Cargo.toml";

pub struct Project {
    pub root: PathBuf,
    pub flavour: Flavour,
    pub manifest: PathBuf,
}

impl Project {
    pub fn open(options: &ProjectOptions) -> Result<Self, String> {
        Self::open_from(options, None)
    }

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

/// Whether the command runs in a project: a Cargo.toml here, or one above that names a framework.
pub fn is_inside(options: &ProjectOptions) -> Result<bool, String> {
    let is_named = options.manifest_path.is_some() || options.flavour.is_some();
    if is_named {
        return Ok(true);
    }
    let Some(manifest) = find_manifest(options, None)? else {
        return Ok(false);
    };
    let is_here = current_folder()?.join(MANIFEST) == manifest;
    let has_framework = !frameworks(&manifest)?.is_empty();
    Ok(is_here || has_framework)
}

pub fn chosen_flavour(options: &ProjectOptions) -> Result<Flavour, String> {
    if let Some(flavour) = options.flavour {
        return Ok(flavour);
    }
    let project = Project::open(options).map_err(|error| {
        format!(
            "{error}\nOutside a project, pass --flavour leptos, --flavour dioxus or --flavour gpui."
        )
    })?;
    Ok(project.flavour)
}

pub fn manifest_path(options: &ProjectOptions, start: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(manifest) = find_manifest(options, start)? {
        return Ok(manifest);
    }
    let shown = match start {
        Some(folder) => folder.display().to_string(),
        None => String::from("this folder"),
    };
    Err(format!(
        "No {MANIFEST} in {shown} or above it. Run the command inside a Leptos, Dioxus or GPUI project, or pass --manifest-path."
    ))
}

/// None outside a project. A Cargo.toml that cannot be read is an error.
pub fn find_manifest(
    options: &ProjectOptions,
    start: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    if let Some(path) = &options.manifest_path {
        return Ok(Some(path.clone()));
    }
    let first = match start {
        Some(folder) => folder.to_path_buf(),
        None => current_folder()?,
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
            return Ok(Some(candidate));
        }
        nearest.get_or_insert(candidate);
    }
    Ok(nearest)
}

fn current_folder() -> Result<PathBuf, String> {
    env::current_dir().map_err(|error| format!("Cannot read the current folder: {error}"))
}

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
            "{shown} depends on none of leptos, dioxus and gpui. Pass --flavour leptos, --flavour dioxus or --flavour gpui."
        )),
        (None, _) => {
            let names: Vec<&str> = found.iter().map(|flavour| flavour.name()).collect();
            let listed = names.join(" and ");
            Err(format!(
                "{shown} depends on {listed}. Pass --flavour with the one the items are for."
            ))
        }
    }
}

fn project_root(manifest: &Path) -> Result<PathBuf, String> {
    let folder = match manifest.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    fs::canonicalize(folder)
        .map_err(|error| format!("Cannot read the folder of {}: {error}", manifest.display()))
}
