//! What `init` adds to a project whose build tool does not run Tailwind yet.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item as TomlItem, Table, value};

use crate::crates;
use crate::create::{self, Template};
use crate::install;
use crate::project::{MANIFEST, Project};
use crate::tailwind::{self, Input, TRUNK_PAGE, TRUNK_SETTINGS};
use crate::writes::Writes;

const CARGO_LEPTOS_KEYS: [&str; 3] = ["package", "metadata", "leptos"];
const CARGO_LEPTOS_WORKSPACE_KEYS: [&str; 3] = ["workspace", "metadata", "leptos"];
const TRUNK_KEYS: [&str; 3] = ["package", "metadata", "trunk"];
const INPUT_KEY: &str = "tailwind-input-file";
const BROWSER_FEATURE: &str = "csr";
const BINARY_ROOT: &str = "src/main.rs";
const HEAD_END: &str = "</head>";
/// The inputs a project may have, the one to create first.
const INPUTS: [&str; 7] = [
    "style/main.css",
    "style/tailwind.css",
    "style/input.css",
    "styles/main.css",
    "styles/tailwind.css",
    "input.css",
    "tailwind.css",
];
const DX_STYLESHEET: &str = "assets/tailwind.css";
const DX_OUTPUT_KEYS: [&str; 2] = ["application", "tailwind_output"];
const RUST_EXTENSION: &str = "rs";

pub struct Edit {
    pub target: String,
    pub added: Vec<String>,
    pub is_new: bool,
    path: PathBuf,
    content: String,
}

pub struct Connection {
    pub input: Input,
    pub edits: Vec<Edit>,
    /// A line the app needs and does not have. Only its author knows where it goes.
    pub missing_call: Option<String>,
}

pub fn plan_leptos(project: &Project) -> Result<Connection, String> {
    let named = tailwind::leptos_input(project)?;
    if let Some(input) = named {
        return Ok(connected(input));
    }
    let manifest = read_toml(&project.manifest)?;
    let has_cargo_leptos = tailwind::item_at(&manifest, &CARGO_LEPTOS_KEYS).is_some();
    if has_cargo_leptos {
        return connect_cargo_leptos(project, manifest);
    }
    if let Some(folder) = cargo_leptos_workspace(project)? {
        return Err(format!(
            "cargo-leptos reads its settings from {}, where the workspace is. Add `{INPUT_KEY}` there, then pass the same file with --tailwind-input, as a path from this project's folder.",
            folder.join(MANIFEST).display()
        ));
    }
    let has_settings = project.root.join(TRUNK_SETTINGS).is_file();
    let has_page = project.root.join(tailwind::trunk_page(project)?).is_file();
    let has_program = project.root.join(BINARY_ROOT).is_file();
    let runs_in_browser = has_program && has_leptos_feature(&manifest, BROWSER_FEATURE);
    let is_trunk = has_settings || has_page || runs_in_browser;
    if is_trunk {
        return connect_trunk(project, &manifest);
    }
    Err(format!(
        "Nothing here says how the app is built, so {} cannot connect Tailwind. For an app in the browser, turn on the `{BROWSER_FEATURE}` feature of leptos and run init again. For a server, add cargo-leptos's settings under `[package.metadata.leptos]`. In a library, pass --tailwind-input with the path of the stylesheet.",
        env!("CARGO_PKG_NAME")
    ))
}

pub fn plan_dioxus(project: &Project) -> Result<Connection, String> {
    let input = tailwind::dioxus_input(project)?;
    let settings = project.root.join(tailwind::DX_SETTINGS);
    let named = tailwind::setting(&settings, &DX_OUTPUT_KEYS)?;
    let output = named.unwrap_or_else(|| DX_STYLESHEET.to_string());
    let output = output
        .trim_start_matches("./")
        .trim_start_matches('/')
        .to_string();
    let mut connection = connected(input);

    // `asset!` fails on a file that is not there, and dx writes this one during the build only.
    install::check_inside(&project.root, &output)?;
    let path = project.root.join(&output);
    if !path.exists() {
        connection.edits.push(Edit {
            target: output.clone(),
            added: vec!["empty, until dx writes the styles in it".to_string()],
            is_new: true,
            path,
            content: String::new(),
        });
    }
    let file = output.rsplit('/').next().unwrap_or(&output);
    let is_loaded = is_named_in_code(&project.root.join("src"), file)?;
    if !is_loaded {
        connection.missing_call = Some(format!(
            "document::Stylesheet {{ href: asset!(\"/{output}\") }}"
        ));
    }
    Ok(connection)
}

pub fn apply(connection: &Connection, writes: &mut Writes) -> Result<(), String> {
    for edit in &connection.edits {
        writes.write(&edit.path, &edit.target, &edit.content)?;
    }
    Ok(())
}

pub fn connected(input: Input) -> Connection {
    Connection {
        input,
        edits: Vec::new(),
        missing_call: None,
    }
}

fn connect_cargo_leptos(
    project: &Project,
    mut manifest: DocumentMut,
) -> Result<Connection, String> {
    let target = free_input(&project.root, Path::new(""))?;
    let mut table: &mut TomlItem = manifest.as_item_mut();
    for key in CARGO_LEPTOS_KEYS {
        table = &mut table[key];
    }
    table[INPUT_KEY] = value(&target);
    let input = Input {
        target: target.clone(),
        named_by: format!("`{INPUT_KEY}` in {MANIFEST}"),
    };
    let mut connection = connected(input);
    connection.edits.push(Edit {
        target: MANIFEST.to_string(),
        added: vec![format!("{INPUT_KEY} = \"{target}\"")],
        is_new: false,
        path: project.manifest.clone(),
        content: written(&manifest, &project.manifest)?,
    });
    Ok(connection)
}

fn connect_trunk(project: &Project, manifest: &DocumentMut) -> Result<Connection, String> {
    let page = tailwind::trunk_page(project)?;
    install::check_inside(&project.root, &page)?;
    let page_path = project.root.join(&page);
    let folder = Path::new(&page).parent().unwrap_or(Path::new(""));
    let html = read_text(&page_path)?;
    let mut edits = Vec::new();

    let href = match &html {
        Some(_) => free_input(&project.root, folder)?,
        None => INPUTS[0].to_string(),
    };
    let link = format!("<link data-trunk rel=\"tailwind-css\" href=\"{href}\" />");
    let is_new = html.is_none();
    let content = match html {
        Some(html) => with_link(&html, &link, &page)?,
        None => new_page(project, manifest)?,
    };
    edits.push(Edit {
        target: page.clone(),
        added: vec![link],
        is_new,
        path: page_path,
        content,
    });
    if let Some(edit) = pinned_tailwind(project, manifest)? {
        edits.push(edit);
    }

    let target = folder.join(&href).to_string_lossy().replace('\\', "/");
    let input = Input {
        target,
        named_by: format!("the Tailwind link of {page}"),
    };
    Ok(Connection {
        input,
        edits,
        missing_call: None,
    })
}

/// The stylesheet to name: one that imports Tailwind already, or a name that is free.
fn free_input(root: &Path, folder: &Path) -> Result<String, String> {
    let mut free = None;
    for name in INPUTS {
        let path = root.join(folder).join(name);
        let Some(text) = read_text(&path)? else {
            free.get_or_insert(name);
            continue;
        };
        if tailwind::imports_tailwind(&text) {
            return Ok(name.to_string());
        }
    }
    let name = free.ok_or("Every usual name of a Tailwind input is taken by another stylesheet. Pass --tailwind-input with the right one.")?;
    Ok(name.to_string())
}

fn with_link(html: &str, link: &str, page: &str) -> Result<String, String> {
    let lower = html.to_ascii_lowercase();
    let Some(end) = lower.find(HEAD_END) else {
        return Err(format!(
            "{page} has no `{HEAD_END}`, so ndekoui cannot tell where the stylesheet goes. Add `{link}` to its head, and run init again."
        ));
    };
    let newline = tailwind::newline_of(html);
    let line_start = html[..end].rfind('\n').map_or(0, |index| index + 1);
    let before = &html[line_start..end];
    let is_alone = before.trim().is_empty();
    let mut content = String::new();
    if is_alone {
        content.push_str(&html[..line_start]);
        content.push_str(before);
        content.push_str("  ");
        content.push_str(link);
        content.push_str(newline);
        content.push_str(&html[line_start..]);
        return Ok(content);
    }
    content.push_str(&html[..end]);
    content.push_str(link);
    content.push_str(&html[end..]);
    Ok(content)
}

fn new_page(project: &Project, manifest: &DocumentMut) -> Result<String, String> {
    let named = tailwind::item_at(manifest, &["package", "name"]);
    let name = named.and_then(|item| item.as_str()).unwrap_or("app");
    create::template_text(Template::Leptos, TRUNK_PAGE, name)
        .ok_or_else(|| format!("No page to give to {}", project.root.display()))
}

/// Trunk runs the version of Tailwind it was released with, unless the project names one.
fn pinned_tailwind(project: &Project, manifest: &DocumentMut) -> Result<Option<Edit>, String> {
    let settings_path = project.root.join(TRUNK_SETTINGS);
    let has_file = settings_path.is_file();
    let is_in_manifest = tailwind::item_at(manifest, &TRUNK_KEYS).is_some();
    // Trunk stops at the first settings it finds, and its own file comes before Cargo.toml.
    let uses_manifest = is_in_manifest && !has_file;
    let mut target = TRUNK_SETTINGS;
    let mut path = settings_path;
    let mut keys = Vec::new();
    if uses_manifest {
        target = MANIFEST;
        path = project.manifest.clone();
        keys.extend(TRUNK_KEYS);
    }
    keys.push("tools");

    let mut document = DocumentMut::new();
    if has_file || uses_manifest {
        document = read_toml(&path)?;
    }
    let mut table: &mut TomlItem = document.as_item_mut();
    for key in &keys {
        let is_missing = table.get(key).is_none();
        if is_missing {
            table[key] = TomlItem::Table(Table::new());
        }
        table = &mut table[key];
    }
    let has_version = table.get("tailwindcss").is_some();
    if has_version {
        return Ok(None);
    }
    let version = tailwind_version()?;
    table["tailwindcss"] = value(&version);
    Ok(Some(Edit {
        target: target.to_string(),
        added: vec![format!(
            "tailwindcss = \"{version}\", under [{}]",
            keys.join(".")
        )],
        is_new: !has_file && !uses_manifest,
        content: written(&document, &path)?,
        path,
    }))
}

/// The version the Trunk template names, so that both follow the same one.
fn tailwind_version() -> Result<String, String> {
    let text = create::template_text(Template::Leptos, TRUNK_SETTINGS, "app").unwrap_or_default();
    let document: DocumentMut = text
        .parse()
        .map_err(|error| format!("The template's {TRUNK_SETTINGS} is not valid: {error}"))?;
    let named = tailwind::item_at(&document, &["tools", "tailwindcss"]);
    let version = named.and_then(|item| item.as_str());
    let version = version.ok_or("The template names no version of Tailwind")?;
    Ok(version.to_string())
}

fn cargo_leptos_workspace(project: &Project) -> Result<Option<PathBuf>, String> {
    for folder in project.root.ancestors() {
        let path = folder.join(MANIFEST);
        if !path.is_file() {
            continue;
        }
        let document = read_toml(&path)?;
        let has_settings = tailwind::item_at(&document, &CARGO_LEPTOS_WORKSPACE_KEYS).is_some();
        if has_settings {
            return Ok(Some(folder.to_path_buf()));
        }
    }
    Ok(None)
}

fn has_leptos_feature(manifest: &DocumentMut, feature: &str) -> bool {
    let listed = tailwind::item_at(manifest, &["dependencies", "leptos", "features"]);
    let on_crate = listed
        .and_then(|item| item.as_array())
        .is_some_and(|features| features.iter().any(|value| value.as_str() == Some(feature)));
    let forwarded = format!("leptos/{feature}");
    let own = manifest
        .get("features")
        .and_then(|item| item.as_table_like());
    let on_project = own.is_some_and(|table| {
        table
            .iter()
            .filter_map(|(_, item)| item.as_array())
            .any(|values| {
                values
                    .iter()
                    .any(|value| value.as_str() == Some(&forwarded))
            })
    });
    on_crate || on_project
}

fn is_named_in_code(folder: &Path, file: &str) -> Result<bool, String> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("Cannot read {}: {error}", folder.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("Cannot read {}: {error}", folder.display()))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
        if kind.is_dir() {
            if is_named_in_code(&path, file)? {
                return Ok(true);
            }
            continue;
        }
        let is_rust = path
            .extension()
            .is_some_and(|value| value == RUST_EXTENSION);
        if !is_rust {
            continue;
        }
        let text = read_text(&path)?.unwrap_or_default();
        if text.contains(file) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn read_text(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read {}: {error}", path.display())),
    }
}

fn read_toml(path: &Path) -> Result<DocumentMut, String> {
    let shown = path.display();
    let text = fs::read_to_string(path).map_err(|error| format!("Cannot read {shown}: {error}"))?;
    text.parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))
}

/// The document as text, with the line endings the file has now.
fn written(document: &DocumentMut, path: &Path) -> Result<String, String> {
    let before = read_text(path)?.unwrap_or_default();
    let newline = tailwind::newline_of(&before);
    Ok(crates::with_newline(&document.to_string(), newline))
}
