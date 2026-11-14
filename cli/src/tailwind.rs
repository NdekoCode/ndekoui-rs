//! The project's Tailwind input: the CSS file its build tool hands to
//! Tailwind. The theme files land beside it, and it imports them.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use toml_edit::DocumentMut;

use crate::flavour::Flavour;
use crate::install::{self, TargetProblem};
use crate::project::Project;
use crate::registry::{Item, ItemFile};

/// dx's settings, beside `Cargo.toml`.
const DX_SETTINGS: &str = "Dioxus.toml";
/// The input dx reads when its settings name none.
const DX_INPUT: &str = "tailwind.css";
/// Trunk's settings, beside `Cargo.toml`.
const TRUNK_SETTINGS: &str = "Trunk.toml";
/// The page Trunk builds when its settings name none.
const TRUNK_PAGE: &str = "index.html";
/// Tailwind 4's own import, which a Tailwind input starts with.
const TAILWIND_IMPORT: &str = "@import \"tailwindcss\";";
/// Makes `dark:` follow the `dark` class, as the theme's dark colours do.
const DARK_VARIANT: &str = "@custom-variant dark (&:is(.dark *));";
/// The type the registry gives the theme's files, presets included.
const THEME_FILE_TYPE: &str = "registry:theme";
/// The registry names the file of each colour preset `theme-<name>.css`.
const PRESET_PREFIX: &str = "theme-";
const STYLESHEET_EXTENSION: &str = ".css";

pub struct Input {
    /// The input's path from the project folder, with `/` between names.
    pub target: String,
    /// What names it, for the messages.
    pub named_by: String,
}

/// The input as `init` or `add` leaves it.
pub struct Wiring {
    pub path: PathBuf,
    pub content: String,
    /// The lines added, in the order the input holds them.
    pub added: Vec<String>,
    /// The file names of the colour presets the input imports, each once, in
    /// the order of its last import.
    pub presets: Vec<String>,
    pub is_new: bool,
}

impl Wiring {
    pub fn adds_dark_variant(&self) -> bool {
        self.added.iter().any(|line| line == DARK_VARIANT)
    }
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
        Flavour::Leptos => leptos_input(project),
        Flavour::Dioxus => dioxus_input(project),
    }
}

/// Moves the theme's files of an item beside the input. The registry places
/// them beside the input each build tool reads by default. A target the
/// registry gives wrong stays as it is, for the plan to refuse it: keeping
/// only its file name would hide what the registry tried.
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

/// The file names of the theme's files of the items, in the order the input
/// imports them.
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

/// The input with the lines it lacks: Tailwind's import when the input is
/// new or empty, an import of each theme file, and the `dark` variant. The
/// input passes the same checks as a file of an item.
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

/// Writes the input when it gains lines.
pub fn apply(wiring: &Wiring) -> Result<(), String> {
    let has_lines = !wiring.added.is_empty();
    if !has_lines {
        return Ok(());
    }
    let shown = wiring.path.display();
    if let Some(folder) = wiring.path.parent() {
        fs::create_dir_all(folder)
            .map_err(|error| format!("Cannot create the folder of {shown}: {error}"))?;
    }
    fs::write(&wiring.path, &wiring.content)
        .map_err(|error| format!("Cannot write {shown}: {error}"))
}

/// cargo-leptos reads the input that `tailwind-input-file` names under
/// `[package.metadata.leptos]` in `Cargo.toml`, and Trunk the one its page
/// links to.
fn leptos_input(project: &Project) -> Result<Input, String> {
    let keys = ["package", "metadata", "leptos", "tailwind-input-file"];
    let named = setting(&project.manifest, &keys)?;
    if let Some(path) = named {
        let target = plain_target(&path);
        let named_by = "`tailwind-input-file` in Cargo.toml".to_string();
        return Ok(Input { target, named_by });
    }
    let linked = trunk_input(project)?;
    if let Some(input) = linked {
        return Ok(input);
    }
    Err("Neither cargo-leptos nor Trunk names a Tailwind input: Cargo.toml has no `tailwind-input-file` under `[package.metadata.leptos]`, and Trunk's page has no `<link data-trunk rel=\"tailwind-css\" href=\"...\">`. Name one, or pass --tailwind-input with its path from the project folder.".to_string())
}

/// Trunk builds the page that `target` names under `[build]` in `Trunk.toml`,
/// or else `index.html`, and runs Tailwind on the file of its
/// `<link data-trunk rel="tailwind-css">`, from the page's folder.
fn trunk_input(project: &Project) -> Result<Option<Input>, String> {
    let settings = project.root.join(TRUNK_SETTINGS);
    let named = setting(&settings, &["build", "target"])?;
    let page_path = named.unwrap_or_else(|| TRUNK_PAGE.to_string());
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

/// The `href` of the first `<link>` with `data-trunk` and `rel="tailwind-css"`,
/// outside comments.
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

/// The HTML without its `<!-- -->` comments, so a link set aside in one is
/// not read.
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

/// The value of an attribute in single or double quotes. `attributes` has
/// a space before each attribute.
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

/// Spaces, tabs and line breaks all become spaces, for a tag written over
/// several lines.
fn as_space(character: char) -> char {
    if character.is_whitespace() {
        return ' ';
    }
    character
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

/// The input is written like a file of an item, and is none of the theme's
/// own files.
fn check_input(input: &Input, theme_files: &[String]) -> Result<(), String> {
    let target = &input.target;
    let named_by = &input.named_by;
    if let Some(problem) = install::target_problem(target) {
        let message = match problem {
            TargetProblem::NotInside => format!(
                "The Tailwind input `{target}`, named by {named_by}, is not a path inside the project, and cargo ndekoui writes inside the project only"
            ),
            TargetProblem::Hidden => format!(
                "The Tailwind input `{target}`, named by {named_by}, is in a hidden file or folder, and cargo ndekoui writes in none"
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

/// The text with the lines it lacks, and those lines. A new or empty input
/// gets Tailwind's import first. Each theme import goes after Tailwind's, in
/// the theme's order. A preset goes after every theme file the input already
/// imports, presets included, so that its colours win. The `dark` variant
/// goes after the last import.
fn with_theme_lines(
    text: &str,
    theme_files: &[String],
    target: &str,
) -> Result<(String, Vec<String>), String> {
    let newline = newline_of(text);
    let is_blank = text.trim().is_empty();
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut added = Vec::new();
    if is_blank {
        lines.clear();
        lines.push(TAILWIND_IMPORT.to_string());
        added.push(TAILWIND_IMPORT.to_string());
    }

    let tailwind_line = lines.iter().position(|line| is_tailwind_import(line));
    let Some(mut after) = tailwind_line else {
        return Err(format!(
            "{target} does not import Tailwind 4 with `{TAILWIND_IMPORT}`, so cargo ndekoui leaves it as it is. Add that line at its top, or pass --tailwind-input with the right file."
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

/// `\r\n` when the text already uses it, `\n` otherwise.
pub fn newline_of(text: &str) -> &'static str {
    let uses_crlf = text.contains("\r\n");
    if uses_crlf {
        return "\r\n";
    }
    "\n"
}

/// Tailwind 4's import, with or without options such as `source(none)`.
fn is_tailwind_import(line: &str) -> bool {
    let trimmed = line.trim_start();
    let is_double_quoted = trimmed.starts_with("@import \"tailwindcss\"");
    let is_single_quoted = trimmed.starts_with("@import 'tailwindcss'");
    is_double_quoted || is_single_quoted
}

fn is_import(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("@import")
}

/// An import of `file`, by its name alone or with a folder before it.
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

/// An import of one of the theme files, or of any colour preset: a preset
/// the input imported earlier counts too.
fn imports_theme_file(line: &str, theme_files: &[String]) -> bool {
    let imports_listed_file = theme_files.iter().any(|file| imports(line, file));
    let name = imported_name(line);
    let imports_preset = name.is_some_and(is_preset_file);
    imports_listed_file || imports_preset
}

/// The name of the file an `@import` names in quotes, without its folder:
/// `theme-sand.css` for `@import "./styles/theme-sand.css";`.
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

/// The file names of the colour presets the text imports, each once, in the
/// order of its last import: the last import of a preset decides what it
/// overrides.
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

/// A stylesheet of the theme, which lands beside the input and is imported
/// by it.
pub fn is_theme_file(file: &ItemFile) -> bool {
    file.file_type == THEME_FILE_TYPE
}

pub fn is_preset_file(name: &str) -> bool {
    let has_prefix = name.starts_with(PRESET_PREFIX);
    let is_stylesheet = name.ends_with(STYLESHEET_EXTENSION);
    has_prefix && is_stylesheet
}

/// A `@custom-variant dark ...` line, whatever its selector: the project's
/// own choice stays.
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
