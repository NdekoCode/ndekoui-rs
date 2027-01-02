use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item as TomlItem};

use crate::ProjectOptions;
use crate::flavour::Flavour;

pub const MANIFEST: &str = "Cargo.toml";
const DEPENDENCIES: &str = "dependencies";
const WORKSPACE: &str = "workspace";
const PACKAGE: &str = "package";
/// The items are checked in these editions of Rust, and the older ones read some of their code otherwise.
const EDITIONS: [&str; 2] = ["2021", "2024"];
/// The edition of a Cargo.toml that names none.
const FIRST_EDITION: &str = "2015";

pub struct Project {
    pub root: PathBuf,
    pub flavour: Flavour,
    pub manifest: PathBuf,
}

impl Project {
    pub fn open(options: &ProjectOptions) -> Result<Self, String> {
        Self::open_from(options, None)
    }

    /// Why the items do not compile in the project as its Cargo.toml is.
    pub fn problem(&self) -> Result<Option<String>, String> {
        let framework = self.version_problem()?;
        if framework.is_some() {
            return Ok(framework);
        }
        self.edition_problem()
    }

    fn edition_problem(&self) -> Result<Option<String>, String> {
        let document = read(&self.manifest)?;
        let Some(package) = document.get(PACKAGE) else {
            return Ok(None);
        };
        let Some(entry) = package.get("edition") else {
            return Ok(self.edition_message(FIRST_EDITION));
        };
        let is_inherited = entry.get(WORKSPACE).is_some();
        if !is_inherited {
            return Ok(entry
                .as_str()
                .and_then(|edition| self.edition_message(edition)));
        }
        let Some(workspace) = self.workspace()? else {
            return Ok(None);
        };
        let shared = workspace.get(PACKAGE);
        let edition = shared.and_then(|table| table.get("edition")?.as_str());
        Ok(edition.and_then(|edition| self.edition_message(edition)))
    }

    fn edition_message(&self, edition: &str) -> Option<String> {
        if EDITIONS.contains(&edition) {
            return None;
        }
        let shown = self.manifest.display();
        Some(format!(
            "{shown} is in the {edition} edition of Rust, and ndekoui's items need 2021 or 2024. Run `cargo fix --edition`, then raise the edition in Cargo.toml, one step at a time up to 2021."
        ))
    }

    fn version_problem(&self) -> Result<Option<String>, String> {
        let name = self.flavour.name();
        let wanted = self.flavour.version();
        let shown = self.manifest.display();
        let Some(asked) = self.framework_version()? else {
            return Ok(None);
        };
        let oldest = self.flavour.oldest_version();
        if is_held_before(&asked, oldest) {
            return Ok(Some(format!(
                "{shown} holds {name} at {asked}, and ndekoui's items need {name} {oldest} or later. Change it to {wanted}, which takes the latest {wanted} version."
            )));
        }
        if accepts(&asked, wanted) {
            return Ok(None);
        }
        Ok(Some(format!(
            "{shown} asks for {name} {asked}, and ndekoui's items are written for {name} {wanted}. They do not compile with another version: change it to {wanted}, or start from `ndekoui init my-app`."
        )))
    }

    /// None when the version is not a plain number: a path, a repository or a crate of a workspace that is not found.
    pub fn framework_version(&self) -> Result<Option<String>, String> {
        let document = read(&self.manifest)?;
        let Some(entry) = dependency(&document, DEPENDENCIES, self.flavour.name()) else {
            return Ok(None);
        };
        let is_inherited = entry.get(WORKSPACE).is_some();
        if !is_inherited {
            return Ok(version_of(&entry));
        }
        let Some(workspace) = self.workspace()? else {
            return Ok(None);
        };
        let shared = workspace.get(DEPENDENCIES);
        let entry = shared.and_then(|table| table.get(self.flavour.name()));
        Ok(entry.and_then(version_of))
    }

    /// The `[workspace]` table that the project inherits from.
    fn workspace(&self) -> Result<Option<TomlItem>, String> {
        for folder in self.root.ancestors() {
            let path = folder.join(MANIFEST);
            if !path.is_file() {
                continue;
            }
            let document = read(&path)?;
            if let Some(workspace) = document.get(WORKSPACE) {
                return Ok(Some(workspace.clone()));
            }
        }
        Ok(None)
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
    let document = read(manifest)?;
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

fn read(manifest: &Path) -> Result<DocumentMut, String> {
    let shown = manifest.display();
    let text =
        fs::read_to_string(manifest).map_err(|error| format!("Cannot read {shown}: {error}"))?;
    text.parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))
}

fn dependency(document: &DocumentMut, section: &str, name: &str) -> Option<TomlItem> {
    let table = document.get(section)?.as_table_like()?;
    for (key, entry) in table.iter() {
        let renamed = entry.get("package").and_then(|value| value.as_str());
        let is_it = renamed.unwrap_or(key) == name;
        if is_it {
            return Some(entry.clone());
        }
    }
    None
}

fn version_of(entry: &TomlItem) -> Option<String> {
    let alone = entry.as_str();
    let in_table = entry.get("version").and_then(|value| value.as_str());
    alone.or(in_table).map(str::to_string)
}

/// Whether `asked` is one exact version, such as `=0.8.10`, of the same series as `oldest` and before it.
fn is_held_before(asked: &str, oldest: &str) -> bool {
    let Some(exact) = asked.trim().strip_prefix('=') else {
        return false;
    };
    let held = exact.trim().rsplit_once('.');
    let first = oldest.rsplit_once('.');
    let (Some((series, patch)), Some((first_series, first_patch))) = (held, first) else {
        return false;
    };
    let patch: Option<u32> = patch.parse().ok();
    let first_patch: Option<u32> = first_patch.parse().ok();
    let is_same_series = series == first_series;
    is_same_series && patch < first_patch
}

/// Whether a requirement such as `^0.8.2` can give a version of `wanted`, such as `0.8`.
fn accepts(asked: &str, wanted: &str) -> bool {
    let plain = asked.trim().trim_start_matches(['=', '^', '~', ' ']);
    let is_range = plain.contains([',', '*', '<', '>']);
    if is_range {
        return true;
    }
    let is_early = plain.contains('-');
    let pairs = plain.split('.').zip(wanted.split('.'));
    let is_same = pairs.into_iter().all(|(asked, wanted)| asked == wanted);
    is_same && !is_early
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
