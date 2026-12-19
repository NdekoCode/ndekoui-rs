//! `cargo xtask sync-theme` writes `registry/theme/` from ndekoui's theme, at
//! the commit `parity.json` follows:
//!
//! - `ndeko.css` is ndekoui's `registry/ndeko/styles/ndeko.css`, with Rust's
//!   oranges in place of its indigo (`rust_colours.rs`). ndekoui builds its
//!   `theme` registry item from that same file.
//! - each colour preset of ndekoui's `registry.json` (`theme-indigo` and the
//!   others) becomes `<name>.css`, with its light and dark variables in
//!   ndekoui's order.
//!
//! Each starter also carries a copy of `ndeko.css` beside the Tailwind input
//! its build tool reads, so it builds on its own and a project made from it
//! has the theme.
//!
//! With `--check`, nothing is written, and the task fails when a file differs.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::rust_colours::with_rust_oranges;
use crate::upstream::Upstream;
use crate::workspace::{self, is_unchanged};

const STYLESHEET: &str = "registry/ndeko/styles/ndeko.css";
pub const REGISTRY: &str = "registry.json";
pub const THEME_TYPE: &str = "registry:theme";
pub const BASE_THEME: &str = "theme";
const PRESET_MODES: [(&str, &str); 2] = [("light", ":root"), ("dark", ".dark")];
pub const TARGET: &str = "registry/theme";
const BASE_STYLESHEET: &str = "ndeko.css";
/// Each starter, and where its copy of `ndeko.css` sits inside it.
const STARTERS: [(&str, &str); 4] = [
    ("starters/leptos-csr", "style/ndeko.css"),
    ("starters/leptos-ssr", "style/ndeko.css"),
    ("starters/leptos-tauri", "style/ndeko.css"),
    ("starters/dioxus", "ndeko.css"),
];

type Files = BTreeMap<String, Vec<u8>>;
type Item = Map<String, Value>;

/// The copy of `ndeko.css` that a starter carries.
struct StarterCopy<'a> {
    starter_name: &'static str,
    starter: PathBuf,
    shown: String,
    path: PathBuf,
    content: &'a [u8],
}

struct Settings {
    workspace: PathBuf,
    ndekoui: PathBuf,
    check: bool,
}

impl Settings {
    fn parse(options: &[String]) -> Result<Self, String> {
        let workspace = workspace::root()?;
        let mut ndekoui = workspace::default_ndekoui(&workspace)?;
        let mut check = false;

        let mut remaining = options.iter();
        while let Some(option) = remaining.next() {
            match option.as_str() {
                "--check" => check = true,
                "--ndekoui" => {
                    let path = remaining.next().ok_or("--ndekoui needs a path")?;
                    ndekoui = PathBuf::from(path);
                }
                _ => return Err(format!("Unknown option for sync-theme: {option}")),
            }
        }

        Ok(Self {
            workspace,
            ndekoui,
            check,
        })
    }
}

pub fn run(options: &[String]) -> Result<(), String> {
    let settings = Settings::parse(options)?;
    let upstream = Upstream::from_parity(&settings.workspace, settings.ndekoui)?;
    let files = theme_files(&upstream)?;
    let target = settings.workspace.join(TARGET);
    let copies = starter_copies(&settings.workspace, &files)?;

    if settings.check {
        return check(&target, &files, &copies);
    }
    let changed = write(&target, &files)?;
    let copied = write_copies(&copies)?;
    let count = files.len();
    let copy_count = copy_count_text(copies.len());
    let commit = upstream.commit();
    println!("{TARGET}: {count} files from ndekoui {commit}, {changed} changed");
    println!("starters: {copy_count} of {BASE_STYLESHEET}, {copied} changed");
    Ok(())
}

fn copy_count_text(count: usize) -> String {
    if count == 1 {
        return "1 copy".to_string();
    }
    format!("{count} copies")
}

/// The file of `registry/theme/` that holds a theme item: `ndeko.css` for
/// `theme`, `<name>.css` for a colour preset.
pub fn stylesheet_name(item_name: &str) -> String {
    let is_base = item_name == BASE_THEME;
    if is_base {
        return BASE_STYLESHEET.to_string();
    }
    format!("{item_name}.css")
}

fn theme_files(upstream: &Upstream) -> Result<Files, String> {
    let mut files = Files::new();
    let stylesheet_bytes = upstream.read(STYLESHEET)?;
    let upstream_stylesheet = String::from_utf8(stylesheet_bytes)
        .map_err(|error| format!("ndekoui's {STYLESHEET} is not text: {error}"))?;
    let stylesheet = with_rust_oranges(&upstream_stylesheet)?;
    let base_name = stylesheet_name(BASE_THEME);
    files.insert(base_name, stylesheet.into_bytes());

    let registry_bytes = upstream.read(REGISTRY)?;
    let registry: Value = serde_json::from_slice(&registry_bytes)
        .map_err(|error| format!("ndekoui's {REGISTRY} is not valid JSON: {error}"))?;
    let items = registry["items"]
        .as_array()
        .ok_or("ndekoui's registry.json has no items")?;

    for item in items {
        let Some(item) = item.as_object() else {
            continue;
        };
        let is_preset = is_colour_preset(item);
        if !is_preset {
            continue;
        }
        let name = text_field(item, "name")?;
        let css = render_preset(name, item)?;
        let file_name = stylesheet_name(name);
        files.insert(file_name, css.into_bytes());
    }
    Ok(files)
}

fn is_colour_preset(item: &Item) -> bool {
    let item_type = item.get("type").and_then(Value::as_str);
    let item_name = item.get("name").and_then(Value::as_str);
    let is_theme = item_type == Some(THEME_TYPE);
    let is_base = item_name == Some(BASE_THEME);
    is_theme && !is_base
}

fn text_field<'a>(item: &'a Item, key: &str) -> Result<&'a str, String> {
    let value = item.get(key).and_then(Value::as_str);
    value.ok_or_else(|| format!("A theme item has no text field `{key}`"))
}

/// A preset only sets light and dark variables today. Anything else would be
/// lost here, so it stops the task instead.
fn check_preset_shape(name: &str, item: &Item) -> Result<(), String> {
    let css_vars = item.get("cssVars").and_then(Value::as_object);
    let modes = css_vars.ok_or_else(|| format!("{name} has no cssVars"))?;
    for mode in modes.keys() {
        let is_known = PRESET_MODES.iter().any(|(known, _)| known == mode);
        if !is_known {
            return Err(format!(
                "{name} sets cssVars.{mode}, which sync-theme does not write yet"
            ));
        }
    }
    let has_rules = item.contains_key("css");
    if has_rules {
        return Err(format!(
            "{name} sets css rules, which sync-theme does not write yet"
        ));
    }
    Ok(())
}

fn render_preset(name: &str, item: &Item) -> Result<String, String> {
    check_preset_shape(name, item)?;
    let title = comment_text(item, "title")?;
    let description = comment_text(item, "description")?;
    let summary = format!(" * {title}. {description}");
    let header_lines = [
        "/*",
        summary.as_str(),
        " * Import it after ndeko.css.",
        " * Generated by `cargo xtask sync-theme` from ndekoui's registry.json.",
        " */",
    ];
    let header = header_lines.join("\n");

    let mut blocks = Vec::new();
    for (mode, selector) in PRESET_MODES {
        let variables = mode_variables(name, item, mode)?;
        let block = css_block(selector, variables)?;
        blocks.push(block);
    }
    let body = blocks.join("\n");
    Ok(format!("{header}\n\n{body}"))
}

fn comment_text<'a>(item: &'a Item, key: &str) -> Result<&'a str, String> {
    let text = text_field(item, key)?;
    let closes_comment = text.contains("*/");
    if closes_comment {
        return Err(format!("A theme {key} contains `*/`: {text}"));
    }
    Ok(text)
}

fn mode_variables<'a>(name: &str, item: &'a Item, mode: &str) -> Result<&'a Item, String> {
    let css_vars = item.get("cssVars").and_then(Value::as_object);
    let block = css_vars.and_then(|vars| vars.get(mode));
    let variables = block.and_then(Value::as_object);
    variables.ok_or_else(|| format!("{name} has no cssVars.{mode}"))
}

fn css_block(selector: &str, variables: &Item) -> Result<String, String> {
    let mut declarations = String::new();
    for (name, value) in variables {
        let declaration = css_declaration(name, value)?;
        declarations.push_str(&declaration);
    }
    Ok(format!("{selector} {{\n{declarations}}}\n"))
}

fn css_declaration(name: &str, value: &Value) -> Result<String, String> {
    let text = value
        .as_str()
        .ok_or_else(|| format!("--{name} is not a string"))?;
    let has_clean_name = is_token_name(name);
    if !has_clean_name {
        return Err(format!("`{name}` is not a token name"));
    }
    let ends_early = text.contains([';', '{', '}']);
    if ends_early {
        return Err(format!("The value of --{name} would end the rule: {text}"));
    }
    Ok(format!("  --{name}: {text};\n"))
}

fn is_token_character(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_dash = character == '-';
    is_letter || is_digit || is_dash
}

fn is_token_name(name: &str) -> bool {
    let has_characters = !name.is_empty();
    let is_clean = name.chars().all(is_token_character);
    has_characters && is_clean
}

/// The names of the `.css` files in the target that ndekoui's theme no longer has.
fn stale_files(target: &Path, files: &Files) -> Result<Vec<String>, String> {
    let mut stale = Vec::new();
    let Ok(entries) = fs::read_dir(target) else {
        return Ok(stale);
    };
    for entry in entries {
        let shown = target.display();
        let entry = entry.map_err(|error| format!("Cannot list {shown}: {error}"))?;
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        let is_css = name.ends_with(".css");
        let is_known = files.contains_key(name.as_ref());
        if is_css && !is_known {
            stale.push(name.into_owned());
        }
    }
    Ok(stale)
}

fn write(target: &Path, files: &Files) -> Result<usize, String> {
    let shown = target.display();
    fs::create_dir_all(target).map_err(|error| format!("Cannot create {shown}: {error}"))?;
    let mut changed = 0;

    for (name, content) in files {
        let path = target.join(name);
        if is_unchanged(&path, content) {
            continue;
        }
        let shown = path.display();
        fs::write(&path, content).map_err(|error| format!("Cannot write {shown}: {error}"))?;
        changed += 1;
    }

    for name in stale_files(target, files)? {
        let path = target.join(&name);
        let shown = path.display();
        fs::remove_file(&path).map_err(|error| format!("Cannot remove {shown}: {error}"))?;
        changed += 1;
    }
    Ok(changed)
}

fn starter_copies<'a>(workspace: &Path, files: &'a Files) -> Result<Vec<StarterCopy<'a>>, String> {
    let content = files
        .get(BASE_STYLESHEET)
        .ok_or("ndekoui's theme has no ndeko.css")?;
    let mut copies = Vec::new();
    for (starter, stylesheet) in STARTERS {
        let shown = format!("{starter}/{stylesheet}");
        let path = workspace.join(&shown);
        copies.push(StarterCopy {
            starter_name: starter,
            starter: workspace.join(starter),
            shown,
            path,
            content,
        });
    }
    Ok(copies)
}

/// Writes the starters' copies. A starter folder must exist already, so a
/// typo in `STARTERS` never creates a starter of its own.
fn write_copies(copies: &[StarterCopy]) -> Result<usize, String> {
    let mut changed = 0;
    for copy in copies {
        if is_unchanged(&copy.path, copy.content) {
            continue;
        }
        let has_starter = copy.starter.is_dir();
        if !has_starter {
            let name = copy.starter_name;
            return Err(format!(
                "{name} does not exist. Add the starter first, or remove it from STARTERS."
            ));
        }
        let folder = copy.path.parent().ok_or("A starter copy has no folder")?;
        let shown_folder = folder.display();
        fs::create_dir_all(folder)
            .map_err(|error| format!("Cannot create {shown_folder}: {error}"))?;
        let shown = copy.path.display();
        fs::write(&copy.path, copy.content)
            .map_err(|error| format!("Cannot write {shown}: {error}"))?;
        changed += 1;
    }
    Ok(changed)
}

fn check(target: &Path, files: &Files, copies: &[StarterCopy]) -> Result<(), String> {
    let mut problems = Vec::new();

    for (name, content) in files {
        let path = target.join(name);
        if is_unchanged(&path, content) {
            continue;
        }
        problems.push(format!("{TARGET}/{name} is missing or out of date"));
    }

    for name in stale_files(target, files)? {
        problems.push(format!("{TARGET}/{name} is not part of ndekoui's theme"));
    }

    for copy in copies {
        if is_unchanged(&copy.path, copy.content) {
            continue;
        }
        let shown = &copy.shown;
        problems.push(format!("{shown} is missing or out of date"));
    }

    if problems.is_empty() {
        let count = files.len();
        let copy_count = copy_count_text(copies.len());
        println!("{TARGET}: {count} files up to date with ndekoui");
        println!("starters: {copy_count} of {BASE_STYLESHEET} up to date");
        return Ok(());
    }
    let report = problems.join("\n");
    Err(format!(
        "{report}\nRun `cargo xtask sync-theme` to write them."
    ))
}
