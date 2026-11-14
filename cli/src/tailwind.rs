//! The project's Tailwind input: the CSS file its build tool hands to
//! Tailwind. The theme files land beside it, and it imports them.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path};

use toml_edit::DocumentMut;

use crate::flavour::Flavour;
use crate::project::Project;
use crate::registry::Item;

/// dx's settings, beside `Cargo.toml`.
const DX_SETTINGS: &str = "Dioxus.toml";
/// The input dx reads when its settings name none.
const DX_INPUT: &str = "tailwind.css";

pub struct Input {
    /// The input's path from the project folder, with `/` between names.
    pub target: String,
    /// What names it, for the messages.
    pub named_by: String,
}

impl Input {
    /// The input's folder, from the project folder: empty at its root.
    fn folder(&self) -> &Path {
        let path = Path::new(&self.target);
        let Some(folder) = path.parent() else {
            return Path::new("");
        };
        folder
    }
}

/// The input `--tailwind-input` names, or else the one the project's build
/// tool reads.
pub fn find(project: &Project, given: Option<&str>) -> Result<Input, String> {
    if let Some(path) = given {
        let target = plain_target(path);
        let named_by = "--tailwind-input".to_string();
        return Ok(Input { target, named_by });
    }
    match project.flavour {
        Flavour::Leptos => Err(
            "Pass --tailwind-input with the path of the project's Tailwind input, from the project folder.".to_string(),
        ),
        Flavour::Dioxus => dioxus_input(project),
    }
}

/// Moves the files of a theme item beside the input. The registry places
/// them beside the input each build tool reads by default.
pub fn place_beside(input: &Input, item: &mut Item) {
    let folder = input.folder();
    for file in &mut item.files {
        let target = Path::new(&file.target);
        let Some(name) = target.file_name() else {
            continue;
        };
        let placed = folder.join(name);
        let shown = placed.to_string_lossy();
        file.target = plain_target(&shown);
    }
}

/// dx reads the input that `tailwind_input` names under `[application]` in
/// `Dioxus.toml`, and `tailwind.css` beside `Cargo.toml` otherwise.
fn dioxus_input(project: &Project) -> Result<Input, String> {
    let settings = project.root.join(DX_SETTINGS);
    let named = setting(&settings, &["application", "tailwind_input"])?;
    if let Some(path) = named {
        let target = plain_target(&path);
        let named_by = format!("`tailwind_input` in {DX_SETTINGS}");
        return Ok(Input { target, named_by });
    }
    let target = DX_INPUT.to_string();
    let named_by = "dx's default".to_string();
    Ok(Input { target, named_by })
}

/// The string at `keys` in a TOML file, or `None` when the file or the key
/// is missing.
fn setting(file: &Path, keys: &[&str]) -> Result<Option<String>, String> {
    let shown = file.display();
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Cannot read {shown}: {error}")),
    };
    let document: DocumentMut = text
        .parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))?;
    let mut item = document.as_item();
    for key in keys {
        let Some(next) = item.get(key) else {
            return Ok(None);
        };
        item = next;
    }
    let Some(value) = item.as_str() else {
        let path = keys.join(".");
        return Err(format!("`{path}` in {shown} is not a string"));
    };
    Ok(Some(value.to_string()))
}

/// A path from the project folder without its `./` parts, with `/` between
/// names. A path from the root stays as it is, for the checks to refuse.
fn plain_target(path: &str) -> String {
    let is_from_root = Path::new(path).has_root();
    if is_from_root {
        return path.to_string();
    }
    let mut names = Vec::new();
    for component in Path::new(path).components() {
        let is_current = component == Component::CurDir;
        if is_current {
            continue;
        }
        let name = component.as_os_str().to_string_lossy();
        names.push(name.into_owned());
    }
    names.join("/")
}
