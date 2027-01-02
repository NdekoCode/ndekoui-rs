use std::env;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Component, Path, PathBuf};

use clap::ValueEnum;
use toml_edit::DocumentMut;

use crate::counted;
use crate::launcher;
use crate::modules;
use crate::project::MANIFEST;
use crate::templates::{self, Files};
use crate::writes;

const IGNORED_FILES: &str = ".gitignore";
const README: &str = "README.md";
const CURRENT_FOLDER: &str = ".";
const DEFAULT_NAME: &str = "my-app";
const WORKSPACE: &str = "workspace";
const OWN_WORKSPACE: &str =
    "\n# A project of its own, apart from the workspace of the folders above.\n[workspace]\n";
const WORKSPACE_TABLE: &str = "\n[workspace]";
const IDENTIFIER_PREFIX: &str = "com.example.";
// NOTE: cargo refuses these names, or warns that they hide a crate of Rust.
const RESERVED: [&str; 11] = [
    "test",
    "core",
    "std",
    "alloc",
    "proc_macro",
    "proc-macro",
    "build",
    "deps",
    "examples",
    "incremental",
    "main",
];

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Template {
    Leptos,
    LeptosSsr,
    LeptosTauri,
    Dioxus,
    Gpui,
}

impl Template {
    const ALL: [Template; 5] = [
        Template::Leptos,
        Template::LeptosSsr,
        Template::LeptosTauri,
        Template::Dioxus,
        Template::Gpui,
    ];

    fn files(self) -> Files {
        match self {
            Template::Leptos => templates::LEPTOS,
            Template::LeptosSsr => templates::LEPTOS_SSR,
            Template::LeptosTauri => templates::LEPTOS_TAURI,
            Template::Dioxus => templates::DIOXUS,
            Template::Gpui => templates::GPUI,
        }
    }

    fn starter_name(self) -> &'static str {
        match self {
            Template::Leptos => "leptos-csr",
            Template::LeptosSsr => "leptos-ssr",
            Template::LeptosTauri => "leptos-tauri",
            Template::Dioxus => "dioxus-app",
            Template::Gpui => "gpui-app",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Template::Leptos => "Leptos",
            Template::LeptosSsr => "Leptos with a server",
            Template::LeptosTauri => "Leptos in a desktop window",
            Template::Dioxus => "Dioxus",
            Template::Gpui => "GPUI",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Template::Leptos => "runs in the browser, built by Trunk",
            Template::LeptosSsr => "rendered by Axum, built by cargo-leptos",
            Template::LeptosTauri => "a Tauri app, built by Trunk",
            Template::Dioxus => "web, desktop and mobile, built by dx",
            Template::Gpui => "native desktop, drawn by the graphics card",
        }
    }

    fn tools(self) -> &'static [&'static str] {
        match self {
            Template::Leptos => &[
                "rustup target add wasm32-unknown-unknown",
                "cargo install --locked trunk",
            ],
            Template::LeptosSsr => &[
                "rustup target add wasm32-unknown-unknown",
                "cargo install --locked cargo-leptos",
            ],
            Template::LeptosTauri => &[
                "rustup target add wasm32-unknown-unknown",
                "cargo install --locked trunk tauri-cli",
            ],
            Template::Dioxus => &[
                "rustup target add wasm32-unknown-unknown",
                "cargo install --locked dioxus-cli",
            ],
            Template::Gpui => &[],
        }
    }

    fn start(self) -> &'static str {
        match self {
            Template::Leptos => "trunk serve --open",
            Template::LeptosSsr => "cargo leptos watch",
            Template::LeptosTauri => "cargo tauri dev",
            Template::Dioxus => "dx serve",
            Template::Gpui => "cargo run",
        }
    }
}

struct NewFile {
    target: String,
    content: Vec<u8>,
    action: NewAction,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NewAction {
    Create,
    Extend,
    Keep,
}

impl NewAction {
    fn label(self) -> &'static str {
        match self {
            NewAction::Create => "create",
            NewAction::Extend => "add to",
            NewAction::Keep => "keep",
        }
    }
}

pub fn run(
    folder: Option<&str>,
    template: Option<Template>,
    is_dry_run: bool,
) -> Result<(), String> {
    let (folder, template) = choices(folder, template)?;
    let root = absolute(&folder)?;
    let name = package_name(&root)?;
    let is_project = root.join(MANIFEST).exists();
    if is_project {
        return Err(format!(
            "{} has a {MANIFEST} already. Run `{} init` inside it, with no name, to set that project up.",
            root.display(),
            launcher::command_line()
        ));
    }
    let workspace = workspace_above(&root)?;
    let files = plan(&root, &name, template, workspace.is_some())?;

    let title = template.title();
    let place = root.display();
    if is_dry_run {
        println!(
            "Plan for {name}, a new project in {place} ({title}), nothing written (--dry-run):"
        );
    } else {
        println!("Creating {name} in {place} ({title}):");
    }
    for file in &files {
        println!("  {:<7}  {}", file.action.label(), file.target);
    }
    if let Some(workspace) = &workspace {
        println!(
            "The folder is under the workspace of {}, and the project stays apart from it: its {MANIFEST} has a `[workspace]` of its own.",
            workspace.display()
        );
    }
    if is_dry_run {
        return Ok(());
    }

    writes::all_or_nothing(|writes| {
        for file in &files {
            if file.action == NewAction::Keep {
                continue;
            }
            writes.write(&root.join(&file.target), &file.target, &file.content)?;
        }
        Ok(())
    })?;
    let written = files
        .iter()
        .filter(|file| file.action != NewAction::Keep)
        .count();
    println!("{} written.", counted(written, "file", "files"));
    print_next(&folder, template);
    Ok(())
}

fn print_next(folder: &str, template: Template) {
    let tools = template.tools();
    if !tools.is_empty() {
        println!("\nOnce per machine:");
        for line in tools {
            println!("  {line}");
        }
    }
    println!("\nThen:");
    let is_here = folder == CURRENT_FOLDER;
    if !is_here {
        println!("  cd {}", quoted(folder));
    }
    println!("  {} add button", launcher::command_line());
    println!("  {}", template.start());
}

fn quoted(folder: &str) -> String {
    if folder.contains(' ') {
        return format!("\"{folder}\"");
    }
    folder.to_string()
}

fn choices(folder: Option<&str>, template: Option<Template>) -> Result<(String, Template), String> {
    if let (Some(folder), Some(template)) = (folder, template) {
        return Ok((folder.to_string(), template));
    }
    let is_terminal = io::stdin().is_terminal() && io::stdout().is_terminal();
    if !is_terminal {
        let command = launcher::command_line();
        let names: Vec<String> = Template::ALL
            .iter()
            .map(|template| option_name(*template))
            .collect();
        return Err(format!(
            "A new project needs a name and a template, and there is no terminal to ask for them. Run `{command} init <name> --template <template>`, with `.` as the name for this folder. The templates are {}.",
            names.join(", ")
        ));
    }
    let folder = match folder {
        Some(folder) => folder.to_string(),
        None => ask_folder()?,
    };
    let template = match template {
        Some(template) => template,
        None => ask_template()?,
    };
    Ok((folder, template))
}

fn option_name(template: Template) -> String {
    let value = template.to_possible_value();
    value
        .map(|value| value.get_name().to_string())
        .unwrap_or_default()
}

fn ask_folder() -> Result<String, String> {
    loop {
        let answer = ask(&format!(
            "Name of the project, or . for this folder [{DEFAULT_NAME}]: "
        ))?;
        let mut folder = answer;
        if folder.is_empty() {
            folder = DEFAULT_NAME.to_string();
        }
        let checked = absolute(&folder).and_then(|root| package_name(&root));
        match checked {
            Ok(_) => return Ok(folder),
            Err(problem) => println!("{problem}"),
        }
    }
}

fn ask_template() -> Result<Template, String> {
    println!("Framework:");
    for (index, template) in Template::ALL.iter().enumerate() {
        println!(
            "  {}  {:<27} {}",
            index + 1,
            template.title(),
            template.description()
        );
    }
    let count = Template::ALL.len();
    loop {
        let answer = ask(&format!("Number, 1 to {count} [1]: "))?;
        if answer.is_empty() {
            return Ok(Template::Leptos);
        }
        let number: usize = answer.parse().unwrap_or(0);
        let index = number.checked_sub(1);
        let chosen = index.and_then(|index| Template::ALL.get(index));
        if let Some(template) = chosen {
            return Ok(*template);
        }
        let named = Template::from_str(&answer, true);
        if let Ok(template) = named {
            return Ok(template);
        }
        println!("Type a number from 1 to {count}.");
    }
}

fn ask(question: &str) -> Result<String, String> {
    print!("{question}");
    io::stdout()
        .flush()
        .map_err(|error| format!("Cannot write the question: {error}"))?;
    let mut answer = String::new();
    let length = io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|error| format!("Cannot read the answer: {error}"))?;
    if length == 0 {
        println!();
        return Err("Stopped before the end of the questions. Nothing was written.".to_string());
    }
    Ok(answer.trim().to_string())
}

/// The folder may not exist yet, so its path is settled without reading it.
fn absolute(folder: &str) -> Result<PathBuf, String> {
    let here =
        env::current_dir().map_err(|error| format!("Cannot read the current folder: {error}"))?;
    let mut root = PathBuf::new();
    for component in here.join(folder).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                root.pop();
            }
            _ => root.push(component),
        }
    }
    if root.is_file() {
        return Err(format!(
            "{} is a file. Give the name of a folder.",
            root.display()
        ));
    }
    Ok(root)
}

fn package_name(root: &Path) -> Result<String, String> {
    let folder = root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    let folder = folder.unwrap_or_default();
    let mut name = String::new();
    for character in folder.to_lowercase().chars() {
        let is_kept = character.is_ascii_alphanumeric() || character == '_';
        if is_kept {
            name.push(character);
            continue;
        }
        let is_repeated = name.is_empty() || name.ends_with('-');
        if !is_repeated {
            name.push('-');
        }
    }
    let name = name.trim_end_matches('-').to_string();
    let starts_with_letter = name.starts_with(|character: char| character.is_ascii_lowercase());
    if !starts_with_letter {
        return Err(format!(
            "`{folder}` cannot name a Rust package: the name starts with a letter from a to z."
        ));
    }
    let is_framework = Template::ALL
        .iter()
        .any(|template| has_dependency(*template, &name));
    let is_of_rust = RESERVED.contains(&name.as_str()) || modules::is_keyword(&name);
    let is_reserved = is_of_rust || is_framework;
    if is_reserved {
        return Err(format!(
            "`{name}` is a name that Rust, or a crate of the project, already uses. Take another one, such as {name}-app."
        ));
    }
    Ok(name)
}

fn has_dependency(template: Template, name: &str) -> bool {
    let manifest = template
        .files()
        .iter()
        .find(|(target, _)| *target == MANIFEST);
    let Some((_, content)) = manifest else {
        return false;
    };
    let text = String::from_utf8_lossy(content);
    let Ok(document) = text.parse::<DocumentMut>() else {
        return false;
    };
    let dependencies = document
        .get("dependencies")
        .and_then(|item| item.as_table_like());
    dependencies.is_some_and(|table| table.contains_key(name))
}

fn workspace_above(root: &Path) -> Result<Option<PathBuf>, String> {
    for folder in root.ancestors().skip(1) {
        let manifest = folder.join(MANIFEST);
        if !manifest.is_file() {
            continue;
        }
        let shown = manifest.display();
        let text = fs::read_to_string(&manifest)
            .map_err(|error| format!("Cannot read {shown}: {error}"))?;
        let document: DocumentMut = text
            .parse()
            .map_err(|error| format!("{shown} is not valid TOML: {error}"))?;
        if document.contains_key(WORKSPACE) {
            return Ok(Some(folder.to_path_buf()));
        }
    }
    Ok(None)
}

fn plan(
    root: &Path,
    name: &str,
    template: Template,
    is_in_workspace: bool,
) -> Result<Vec<NewFile>, String> {
    let mut files = Vec::new();
    let mut taken = Vec::new();
    for (target, original) in template.files() {
        let mut content = renamed(original, template.starter_name(), name);
        let is_manifest = *target == MANIFEST;
        let has_workspace = String::from_utf8_lossy(&content).contains(WORKSPACE_TABLE);
        let needs_workspace = is_in_workspace && is_manifest && !has_workspace;
        if needs_workspace {
            content.extend_from_slice(OWN_WORKSPACE.as_bytes());
        }
        let path = root.join(target);
        let is_there = path.symlink_metadata().is_ok();
        let mut action = NewAction::Create;
        if is_there {
            match *target {
                README => action = NewAction::Keep,
                IGNORED_FILES => {
                    let merged = with_missing_lines(&path, &content)?;
                    action = NewAction::Keep;
                    if let Some(merged) = merged {
                        action = NewAction::Extend;
                        content = merged;
                    }
                }
                _ => taken.push(target.to_string()),
            }
        }
        files.push(NewFile {
            target: target.to_string(),
            content,
            action,
        });
    }
    if taken.is_empty() {
        return Ok(files);
    }
    Err(format!(
        "{} already has {}. A new project writes over nothing: take another name, or move these files.",
        root.display(),
        taken.join(", ")
    ))
}

fn with_missing_lines(path: &Path, wanted: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let shown = path.display();
    let mut text =
        fs::read_to_string(path).map_err(|error| format!("Cannot read {shown}: {error}"))?;
    let known: Vec<String> = text.lines().map(|line| line.trim().to_string()).collect();
    let wanted = String::from_utf8_lossy(wanted).into_owned();
    let mut is_changed = false;
    for line in wanted.lines() {
        let is_known = known.iter().any(|known| known == line);
        if is_known {
            continue;
        }
        let is_line_open = !text.is_empty() && !text.ends_with('\n');
        if is_line_open {
            text.push('\n');
        }
        text.push_str(line);
        text.push('\n');
        is_changed = true;
    }
    Ok(is_changed.then(|| text.into_bytes()))
}

/// A file of a template as text, with the name of the project in it.
pub fn template_text(template: Template, target: &str, name: &str) -> Option<String> {
    let mut files = template.files().iter();
    let (_, original) = files.find(|(known, _)| *known == target)?;
    let content = renamed(original, template.starter_name(), name);
    String::from_utf8(content).ok()
}

/// A picture is not text, and stays as it is.
fn renamed(original: &[u8], starter: &str, name: &str) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(original) else {
        return original.to_vec();
    };
    let module = starter.replace('-', "_");
    let own_module = name.replace('-', "_");
    // The module goes first: its new name has no dash, so the second pass leaves it alone.
    let text = text.replace(&module, &own_module);
    let text = text.replace(starter, name);
    // An application identifier takes letters, digits, dashes and dots only.
    let identifier = format!("{IDENTIFIER_PREFIX}{name}");
    let plain_identifier = identifier.replace('_', "-");
    let text = text.replace(&identifier, &plain_identifier);
    text.into_bytes()
}
