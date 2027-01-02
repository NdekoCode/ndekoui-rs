use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use toml_edit::{DocumentMut, Item as TomlItem};

use crate::create::{self, Template};
use crate::flavour::Flavour;
use crate::install::{self, TargetProblem};
use crate::launcher;
use crate::project::Project;
use crate::registry::{Item, ItemFile};
use crate::writes::Writes;

pub const DX_SETTINGS: &str = "Dioxus.toml";
const DX_INPUT: &str = "tailwind.css";
pub const TRUNK_SETTINGS: &str = "Trunk.toml";
pub const TRUNK_PAGE: &str = "index.html";
const TAILWIND_IMPORT: &str = "@import \"tailwindcss\";";
const DARK_VARIANT: &str = "@custom-variant dark (&:is(.dark *));";
const BASE_THEME: &str = "ndeko.css";
const STARTER_INPUT: &str = "style/main.css";
const BASE_STYLES: &str = "the fonts and the base styles";
pub const THEME_TYPE: &str = "registry:theme";
const PRESET_PREFIX: &str = "theme-";
const STYLESHEET_EXTENSION: &str = ".css";

pub struct Input {
    pub target: String,
    pub named_by: String,
}

pub struct Wiring {
    pub path: PathBuf,
    pub content: String,
    pub added: Vec<String>,
    pub presets: Vec<String>,
    pub is_new: bool,
}

impl Wiring {
    pub fn adds_dark_variant(&self) -> bool {
        self.added.iter().any(|line| line == DARK_VARIANT)
    }
}

impl Input {
    fn folder(&self) -> &Path {
        let path = Path::new(&self.target);
        let Some(folder) = path.parent() else {
            return Path::new("");
        };
        folder
    }
}

pub fn find(project: &Project, given: Option<&str>) -> Result<Input, String> {
    if let Some(path) = given {
        let target = plain_target(path);
        let named_by = "--tailwind-input".to_string();
        return Ok(Input { target, named_by });
    }
    match project.flavour {
        Flavour::Leptos => {
            let named = leptos_input(project)?;
            named.ok_or_else(no_leptos_input)
        }
        Flavour::Dioxus => dioxus_input(project),
        Flavour::Gpui => Err(
            "A GPUI project has no Tailwind input: its themes are in the ndekoui-gpui crate."
                .to_string(),
        ),
    }
}

pub fn place_beside(input: &Input, item: &mut Item) {
    let folder = input.folder();
    for file in &mut item.files {
        let is_theme = is_theme_file(file);
        if !is_theme {
            continue;
        }
        let problem = install::target_problem(&file.target);
        if problem.is_some() {
            continue;
        }
        let target = Path::new(&file.target);
        let Some(name) = target.file_name() else {
            continue;
        };
        let placed = folder.join(name);
        let shown = placed.to_string_lossy();
        file.target = plain_target(&shown);
    }
}

pub fn file_names(items: &[Item]) -> Vec<String> {
    let mut names = Vec::new();
    for item in items {
        for file in &item.files {
            let is_theme = is_theme_file(file);
            if !is_theme {
                continue;
            }
            let target = Path::new(&file.target);
            let Some(name) = target.file_name() else {
                continue;
            };
            let name = name.to_string_lossy();
            names.push(name.into_owned());
        }
    }
    names
}

pub fn wire(root: &Path, input: &Input, theme_files: &[String]) -> Result<Wiring, String> {
    check_input(input, theme_files)?;
    install::check_inside(root, &input.target)?;
    let path = root.join(&input.target);
    let (text, is_new) = match fs::read_to_string(&path) {
        Ok(text) => (text, false),
        Err(error) if error.kind() == ErrorKind::NotFound => (String::new(), true),
        Err(error) => return Err(format!("Cannot read {}: {error}", input.target)),
    };
    let (content, added) = with_theme_lines(&text, theme_files, &input.target)?;
    let presets = imported_presets(&content);
    Ok(Wiring {
        path,
        content,
        added,
        presets,
        is_new,
    })
}

pub fn apply(wiring: &Wiring, writes: &mut Writes) -> Result<(), String> {
    let has_lines = !wiring.added.is_empty();
    if !has_lines {
        return Ok(());
    }
    let shown = wiring.path.display().to_string();
    writes.write(&wiring.path, &shown, &wiring.content)
}

fn no_leptos_input() -> String {
    format!(
        "No Tailwind input: neither cargo-leptos nor Trunk names one. Run `{} init` to add it, or pass --tailwind-input with its path from the project folder.",
        launcher::command_line()
    )
}

/// None when the build tool names no Tailwind input.
pub fn leptos_input(project: &Project) -> Result<Option<Input>, String> {
    let keys = ["package", "metadata", "leptos", "tailwind-input-file"];
    let named = setting(&project.manifest, &keys)?;
    if let Some(path) = named {
        let target = plain_target(&path);
        let named_by = "`tailwind-input-file` in Cargo.toml".to_string();
        return Ok(Some(Input { target, named_by }));
    }
    trunk_input(project)
}

/// The page Trunk fills, from the project folder.
pub fn trunk_page(project: &Project) -> Result<String, String> {
    let settings = project.root.join(TRUNK_SETTINGS);
    let named = setting(&settings, &["build", "target"])?;
    let page = named.unwrap_or_else(|| TRUNK_PAGE.to_string());
    Ok(plain_target(&page))
}

fn trunk_input(project: &Project) -> Result<Option<Input>, String> {
    let page_path = trunk_page(project)?;
    let page = project.root.join(&page_path);
    let html = match fs::read_to_string(&page) {
        Ok(html) => html,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Cannot read {}: {error}", page.display())),
    };
    let Some(href) = tailwind_link(&html) else {
        return Ok(None);
    };
    let page_target = plain_target(&page_path);
    let page_folder = Path::new(&page_target).parent();
    let folder = page_folder.unwrap_or(Path::new(""));
    let linked = folder.join(&href);
    let shown = linked.to_string_lossy();
    let target = plain_target(&shown);
    let named_by = format!("the Tailwind link of {page_target}");
    Ok(Some(Input { target, named_by }))
}

fn tailwind_link(html: &str) -> Option<String> {
    let visible = without_comments(html);
    let mut pieces = visible.split("<link");
    pieces.next();
    for piece in pieces {
        let Some(end) = piece.find('>') else {
            continue;
        };
        let tag = &piece[..end];
        let attributes: String = tag.chars().map(as_space).collect();
        let is_trunk = attributes.contains(" data-trunk");
        let rel = attribute(&attributes, "rel");
        let is_tailwind = rel.as_deref() == Some("tailwind-css");
        let is_tailwind_link = is_trunk && is_tailwind;
        if is_tailwind_link {
            return attribute(&attributes, "href");
        }
    }
    None
}

fn without_comments(html: &str) -> String {
    let mut visible = String::new();
    let mut rest = html;
    while let Some(start) = rest.find("<!--") {
        let before = &rest[..start];
        visible.push_str(before);
        let comment = &rest[start..];
        let Some(end) = comment.find("-->") else {
            return visible;
        };
        let after = end + "-->".len();
        rest = &comment[after..];
    }
    visible.push_str(rest);
    visible
}

fn attribute(attributes: &str, name: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let opening = format!(" {name}={quote}");
        let Some(start) = attributes.find(&opening) else {
            continue;
        };
        let value_start = start + opening.len();
        let rest = &attributes[value_start..];
        let Some(length) = rest.find(quote) else {
            continue;
        };
        let value = &rest[..length];
        return Some(value.to_string());
    }
    None
}

fn as_space(character: char) -> char {
    if character.is_whitespace() {
        return ' ';
    }
    character
}

pub fn dioxus_input(project: &Project) -> Result<Input, String> {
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

pub fn setting(file: &Path, keys: &[&str]) -> Result<Option<String>, String> {
    let shown = file.display();
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Cannot read {shown}: {error}")),
    };
    let document: DocumentMut = text
        .parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))?;
    let Some(item) = item_at(&document, keys) else {
        return Ok(None);
    };
    let Some(value) = item.as_str() else {
        let path = keys.join(".");
        return Err(format!("`{path}` in {shown} is not a string"));
    };
    Ok(Some(value.to_string()))
}

pub fn item_at<'a>(document: &'a DocumentMut, keys: &[&str]) -> Option<&'a TomlItem> {
    let mut item = document.as_item();
    for key in keys {
        item = item.get(key)?;
    }
    Some(item)
}

fn check_input(input: &Input, theme_files: &[String]) -> Result<(), String> {
    let target = &input.target;
    let named_by = &input.named_by;
    if let Some(problem) = install::target_problem(target) {
        let message = match problem {
            TargetProblem::NotInside => format!(
                "The Tailwind input `{target}`, named by {named_by}, is not a path inside the project, and ndekoui writes inside the project only"
            ),
            TargetProblem::Hidden => format!(
                "The Tailwind input `{target}`, named by {named_by}, is in a hidden file or folder, and ndekoui writes in none"
            ),
            TargetProblem::Empty => format!("{named_by} names no Tailwind input"),
        };
        return Err(message);
    }
    let path = Path::new(target);
    let name = path.file_name();
    let is_theme_file = theme_files.iter().any(|file| name == Some(file.as_ref()));
    if is_theme_file {
        return Err(format!(
            "The Tailwind input `{target}`, named by {named_by}, is a file of the theme itself"
        ));
    }
    Ok(())
}

fn with_theme_lines(
    text: &str,
    theme_files: &[String],
    target: &str,
) -> Result<(String, Vec<String>), String> {
    let newline = newline_of(text);
    let is_blank = text.trim().is_empty();
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut added = Vec::new();
    let base_theme = BASE_THEME.to_string();
    let takes_base = is_blank && theme_files.contains(&base_theme);
    if takes_base {
        let starter = create::template_text(Template::Leptos, STARTER_INPUT, "app");
        let starter = starter.ok_or("The template has no Tailwind input")?;
        lines = starter.lines().map(str::to_string).collect();
        added.push(TAILWIND_IMPORT.to_string());
        added.push(format!("@import \"./{BASE_THEME}\";"));
        added.push(DARK_VARIANT.to_string());
        added.push(BASE_STYLES.to_string());
    } else if is_blank {
        lines.clear();
        lines.push(TAILWIND_IMPORT.to_string());
        added.push(TAILWIND_IMPORT.to_string());
    }

    let tailwind_line = lines.iter().position(|line| is_tailwind_import(line));
    let Some(mut after) = tailwind_line else {
        return Err(format!(
            "{target} does not import Tailwind 4 with `{TAILWIND_IMPORT}`, so ndekoui leaves it as it is. Add that line at its top, or pass --tailwind-input with the right file."
        ));
    };
    for file in theme_files {
        let found = lines.iter().position(|line| imports(line, file));
        if let Some(index) = found {
            after = after.max(index);
            continue;
        }
        let is_preset = is_preset_file(file);
        if is_preset {
            let last_theme_import = lines
                .iter()
                .rposition(|line| imports_theme_file(line, theme_files));
            if let Some(index) = last_theme_import {
                after = after.max(index);
            }
        }
        let line = format!("@import \"./{file}\";");
        after += 1;
        lines.insert(after, line.clone());
        added.push(line);
    }

    let has_dark_variant = lines.iter().any(|line| is_dark_variant(line));
    if !has_dark_variant {
        let last_import = lines.iter().rposition(|line| is_import(line));
        let below = last_import.unwrap_or(after);
        let mut at = below + 1;
        lines.insert(at, String::new());
        at += 1;
        lines.insert(at, DARK_VARIANT.to_string());
        at += 1;
        let next_line = lines.get(at);
        let is_followed_by_text = next_line.is_some_and(|line| !line.trim().is_empty());
        if is_followed_by_text {
            lines.insert(at, String::new());
        }
        added.push(DARK_VARIANT.to_string());
    }

    let mut content = lines.join(newline);
    let had_last_newline = text.ends_with('\n');
    let ends_with_newline = had_last_newline || is_blank;
    if ends_with_newline {
        content.push_str(newline);
    }
    Ok((content, added))
}

pub fn newline_of(text: &str) -> &'static str {
    let uses_crlf = text.contains("\r\n");
    if uses_crlf {
        return "\r\n";
    }
    "\n"
}

fn is_tailwind_import(line: &str) -> bool {
    let trimmed = line.trim_start();
    let is_double_quoted = trimmed.starts_with("@import \"tailwindcss\"");
    let is_single_quoted = trimmed.starts_with("@import 'tailwindcss'");
    is_double_quoted || is_single_quoted
}

pub fn imports_tailwind(text: &str) -> bool {
    text.lines().any(is_tailwind_import)
}

fn is_import(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("@import")
}

fn imports(line: &str, file: &str) -> bool {
    if !is_import(line) {
        return false;
    }
    for before in ['/', '"', '\''] {
        let pattern = format!("{before}{file}");
        let names_file = line.contains(&pattern);
        if names_file {
            return true;
        }
    }
    false
}

fn imports_theme_file(line: &str, theme_files: &[String]) -> bool {
    let imports_listed_file = theme_files.iter().any(|file| imports(line, file));
    let name = imported_name(line);
    let imports_preset = name.is_some_and(is_preset_file);
    imports_listed_file || imports_preset
}

fn imported_name(line: &str) -> Option<&str> {
    let is_an_import = is_import(line);
    if !is_an_import {
        return None;
    }
    let start = line.find(['"', '\''])?;
    let quoted = &line[start..];
    let quote = quoted.chars().next()?;
    let rest = &quoted[1..];
    let length = rest.find(quote)?;
    let path = &rest[..length];
    path.rsplit('/').next()
}

fn imported_presets(text: &str) -> Vec<String> {
    let mut presets: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(name) = imported_name(line) else {
            continue;
        };
        let is_preset = is_preset_file(name);
        if is_preset {
            presets.retain(|known| known != name);
            presets.push(name.to_string());
        }
    }
    presets
}

pub fn is_theme_file(file: &ItemFile) -> bool {
    file.file_type == THEME_TYPE
}

pub fn is_preset_file(name: &str) -> bool {
    let has_prefix = name.starts_with(PRESET_PREFIX);
    let is_stylesheet = name.ends_with(STYLESHEET_EXTENSION);
    has_prefix && is_stylesheet
}

fn is_dark_variant(line: &str) -> bool {
    let mut words = line.split_whitespace();
    let first = words.next();
    let second = words.next();
    let is_custom_variant = first == Some("@custom-variant");
    let names_dark = second.is_some_and(is_dark_name);
    is_custom_variant && names_dark
}

fn is_dark_name(word: &str) -> bool {
    let is_alone = word == "dark";
    let opens_selector = word.starts_with("dark(");
    is_alone || opens_selector
}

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
