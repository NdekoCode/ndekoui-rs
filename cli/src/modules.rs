//! The `mod` lines that make an item's Rust files part of the crate.
//! `src/components/ui/button.rs` needs `pub mod button;` in
//! `src/components/ui/mod.rs`, `pub mod ui;` in `src/components/mod.rs`, and
//! `mod components;` in `src/main.rs`, or `pub mod components;` in
//! `src/lib.rs` when the crate has one. A module file the project lacks is
//! created as `mod.rs`, and one it has, in either layout, gains its line.
//! An item kept in a folder of its own brings that folder's `mod.rs`, which
//! declares the item's other files itself: `src/components/blocks/features_02/mod.rs`
//! needs `pub mod features_02;` in `src/components/blocks/mod.rs`, and its
//! `data.rs` needs nothing more.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::install::{self, Step};
use crate::tailwind;

/// The folder of the crate's code, from the project folder.
const CODE_FOLDER: &str = "src";
const LIBRARY_ROOT: &str = "src/lib.rs";
const BINARY_ROOT: &str = "src/main.rs";
const MODULE_FILE: &str = "mod.rs";
/// The stem of a folder's own module file.
const MODULE_STEM: &str = "mod";
const RUST_EXTENSION: &str = "rs";
const PUBLIC: &str = "pub ";
const PRIVATE: &str = "";
const MODULE_KEYWORD: &str = "mod ";
const USE_KEYWORD: &str = "use ";
const RESTRICTED_PUBLIC: &str = "pub(";
const INNER_DOC: &str = "//!";
const INNER_ATTRIBUTE: &str = "#![";
const OUTER_ATTRIBUTE: &str = "#[";
const LINE_COMMENT: &str = "//";
const LINE_FEED: &str = "\n";

/// Rust's keywords, strict and reserved, which no module can be named.
const KEYWORDS: [&str; 51] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// A file that gains `mod` lines.
pub struct ModuleFile {
    /// From the project folder, with `/` between names.
    pub target: String,
    pub path: PathBuf,
    pub content: String,
    /// The lines added, in the order the file holds them.
    pub added: Vec<String>,
    pub is_new: bool,
}

/// The files that gain `mod` lines, and whether the items brought Rust files
/// at all.
pub struct ModulePlan {
    pub files: Vec<ModuleFile>,
    pub has_rust_files: bool,
}

/// How a line declares a module.
#[derive(PartialEq, Eq)]
enum Declaration {
    /// `mod name;`, with the module in a file of its own.
    File,
    /// `mod name { ... }`, with the module written inline.
    Inline,
}

/// The modules one file must declare, in the order they come.
struct Parent {
    target: String,
    is_crate_root: bool,
    names: Vec<String>,
}

/// A Rust file of an item, which lands under `src/` and becomes a module.
pub fn is_rust_target(target: &str) -> bool {
    let path = Path::new(target);
    let mut components = path.components();
    let first = components.next();
    let starts_in_code = first.is_some_and(|part| part.as_os_str() == CODE_FOLDER);
    let extension = path.extension();
    let is_rust = extension.is_some_and(|value| value == RUST_EXTENSION);
    starts_in_code && is_rust
}

/// The `mod` lines the Rust files of the plan need. `root` is the project
/// folder with its links resolved. Nothing is written here.
pub fn plan(root: &Path, steps: &[Step]) -> Result<ModulePlan, String> {
    let mut parents: Vec<Parent> = Vec::new();
    let mut has_rust_files = false;
    let mut crate_root: Option<(String, &str)> = None;
    for step in steps {
        let is_rust = is_rust_target(&step.target);
        if !is_rust {
            continue;
        }
        has_rust_files = true;
        if crate_root.is_none() {
            let found = find_crate_root(root, &step.item)?;
            crate_root = Some(found);
        }
        let Some((root_target, _)) = &crate_root else {
            continue;
        };
        let names = module_names(&step.item, &step.target)?;
        let chain = Chain {
            root_target,
            names: &names,
            steps,
        };
        declare_chain(root, &chain, &mut parents)?;
    }

    let mut files = Vec::new();
    let root_visibility = crate_root.map(|(_, visibility)| visibility);
    let visibility_at_root = root_visibility.unwrap_or(PRIVATE);
    for parent in parents {
        install::check_inside(root, &parent.target)?;
        let mut visibility = PUBLIC;
        if parent.is_crate_root {
            visibility = visibility_at_root;
        }
        let file = module_file(root, &parent, visibility)?;
        let has_lines = !file.added.is_empty();
        if has_lines {
            files.push(file);
        }
    }
    Ok(ModulePlan {
        files,
        has_rust_files,
    })
}

/// Writes the files that gain lines.
pub fn apply(plan: &ModulePlan) -> Result<(), String> {
    for file in &plan.files {
        if let Some(folder) = file.path.parent() {
            fs::create_dir_all(folder)
                .map_err(|error| format!("Cannot create the folder of {}: {error}", file.target))?;
        }
        fs::write(&file.path, &file.content)
            .map_err(|error| format!("Cannot write {}: {error}", file.target))?;
    }
    Ok(())
}

/// `src/lib.rs` when the crate has a library, whose modules other crates
/// may use, and `src/main.rs` otherwise.
fn find_crate_root(root: &Path, item: &str) -> Result<(String, &'static str), String> {
    let library = root.join(LIBRARY_ROOT);
    let has_library = library.is_file();
    if has_library {
        return Ok((LIBRARY_ROOT.to_string(), PUBLIC));
    }
    let binary = root.join(BINARY_ROOT);
    let has_binary = binary.is_file();
    if has_binary {
        return Ok((BINARY_ROOT.to_string(), PRIVATE));
    }
    Err(format!(
        "`{item}` brings Rust files, and the project has neither {LIBRARY_ROOT} nor {BINARY_ROOT} to declare them in"
    ))
}

/// The modules from `src/` down to the file: `components`, `ui` and
/// `button` for `src/components/ui/button.rs`, and `components`, `blocks`
/// and `features_02` for `src/components/blocks/features_02/mod.rs`, the
/// folder's own module.
fn module_names(item: &str, target: &str) -> Result<Vec<String>, String> {
    let path = Path::new(target);
    let mut names = Vec::new();
    let mut components = path.components();
    components.next();
    for component in components {
        let part = component.as_os_str();
        let text = part.to_string_lossy();
        names.push(text.into_owned());
    }
    let Some(file_name) = names.pop() else {
        return Err(format!(
            "`{item}` would write `{target}`, which is no Rust file"
        ));
    };
    let stem = Path::new(&file_name).file_stem();
    let Some(stem) = stem else {
        return Err(format!(
            "`{item}` would write `{target}`, which is no Rust file"
        ));
    };
    let module = stem.to_string_lossy();
    let is_folder_module = module == MODULE_STEM;
    if !is_folder_module {
        names.push(module.into_owned());
    }
    let is_crate_folder = names.is_empty();
    if is_crate_folder {
        return Err(format!(
            "`{item}` would write `{target}`, which no module of the crate can be"
        ));
    }
    for name in &names {
        let is_usable = is_module_name(name);
        if !is_usable {
            return Err(format!(
                "`{item}` would write `{target}`, and `{name}` cannot name a Rust module: a module name uses lowercase letters, digits and `_`, and is no keyword"
            ));
        }
    }
    let is_main = names == ["main"];
    let is_library = names == ["lib"];
    let is_crate_root = is_main || is_library;
    if is_crate_root {
        return Err(format!(
            "`{item}` would write `{target}`, the root of the crate itself"
        ));
    }
    Ok(names)
}

fn is_module_name(name: &str) -> bool {
    let mut characters = name.chars();
    let first = characters.next();
    let starts_well = first.is_some_and(|character| {
        let is_letter = character.is_ascii_lowercase();
        let is_underscore = character == '_';
        is_letter || is_underscore
    });
    let rest_is_clean = characters.all(is_module_character);
    let is_keyword = KEYWORDS.contains(&name);
    let is_placeholder = name == "_";
    let is_free = !is_keyword && !is_placeholder;
    starts_well && rest_is_clean && is_free
}

fn is_module_character(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_underscore = character == '_';
    is_letter || is_digit || is_underscore
}

/// The modules from the crate root down to one Rust file of an item.
struct Chain<'a> {
    root_target: &'a str,
    names: &'a [String],
    /// Every file of the plan, which counts as there already.
    steps: &'a [Step],
}

/// Records each module of the chain in the file of its parent: the crate
/// root for the first, then the module file of the one before. A module
/// file an item of the plan writes declares the rest of the chain itself,
/// as an item's `mod.rs` declares its other files.
fn declare_chain(root: &Path, chain: &Chain, parents: &mut Vec<Parent>) -> Result<(), String> {
    let mut parent_target = chain.root_target.to_string();
    let mut is_crate_root = true;
    let mut folder = PathBuf::from(CODE_FOLDER);
    let count = chain.names.len();
    for (index, name) in chain.names.iter().enumerate() {
        let writer = chain.steps.iter().find(|step| step.target == parent_target);
        if let Some(step) = writer {
            return check_declared(step, name);
        }
        record(parents, &parent_target, is_crate_root, name);
        let is_last = index + 1 == count;
        if is_last {
            break;
        }
        folder.push(name);
        parent_target = module_file_target(root, &folder, chain.steps)?;
        is_crate_root = false;
    }
    Ok(())
}

/// The module file an item writes must declare the module that sits under
/// it in a file of its own.
fn check_declared(step: &Step, name: &str) -> Result<(), String> {
    let lines: Vec<String> = step.content.lines().map(str::to_string).collect();
    let declared = declaration_of(&lines, name);
    let is_declared = declared == Some(Declaration::File);
    if is_declared {
        return Ok(());
    }
    Err(format!(
        "`{}` writes `{}` without `mod {name};`, which its file `{name}` needs",
        step.item, step.target
    ))
}

fn record(parents: &mut Vec<Parent>, target: &str, is_crate_root: bool, name: &str) {
    let known = parents.iter_mut().find(|parent| parent.target == target);
    let Some(parent) = known else {
        let names = vec![name.to_string()];
        let parent = Parent {
            target: target.to_string(),
            is_crate_root,
            names,
        };
        parents.push(parent);
        return;
    };
    let is_listed = parent.names.iter().any(|known| known == name);
    if !is_listed {
        let name = name.to_string();
        parent.names.push(name);
    }
}

/// The file of the module at `folder`: `src/components.rs` when the project
/// has it or an item writes it, else `src/components/mod.rs`, which is
/// created when missing.
fn module_file_target(root: &Path, folder: &Path, steps: &[Step]) -> Result<String, String> {
    let sibling = folder.with_extension(RUST_EXTENSION);
    let inside = folder.join(MODULE_FILE);
    let sibling_target = slashed(&sibling);
    let inside_target = slashed(&inside);
    let has_sibling = is_there(root, &sibling_target, steps);
    let has_inside = is_there(root, &inside_target, steps);
    let has_both = has_sibling && has_inside;
    if has_both {
        return Err(format!(
            "The project has both {sibling_target} and {inside_target}, and Rust takes one file per module"
        ));
    }
    if has_sibling {
        return Ok(sibling_target);
    }
    Ok(inside_target)
}

/// Whether the project has the file, or an item of the plan writes it.
fn is_there(root: &Path, target: &str, steps: &[Step]) -> bool {
    let path = root.join(target);
    let is_on_disk = path.is_file();
    let is_planned = steps.iter().any(|step| step.target == target);
    is_on_disk || is_planned
}

/// A path with `/` between names, as the messages show targets.
fn slashed(path: &Path) -> String {
    let mut names = Vec::new();
    for component in path.components() {
        let part = component.as_os_str();
        let text = part.to_string_lossy();
        names.push(text.into_owned());
    }
    names.join("/")
}

/// The file with a line for each module it lacks.
fn module_file(root: &Path, parent: &Parent, visibility: &str) -> Result<ModuleFile, String> {
    let path = root.join(&parent.target);
    let (text, is_new) = match fs::read_to_string(&path) {
        Ok(text) => (text, false),
        Err(error) if error.kind() == ErrorKind::NotFound => (String::new(), true),
        Err(error) => return Err(format!("Cannot read {}: {error}", parent.target)),
    };
    let missing_root = is_new && parent.is_crate_root;
    if missing_root {
        return Err(format!("Cannot read {}: it is missing", parent.target));
    }
    let newline = tailwind::newline_of(&text);
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut added = Vec::new();
    for name in &parent.names {
        let declared = declaration_of(&lines, name);
        if declared == Some(Declaration::File) {
            continue;
        }
        if declared == Some(Declaration::Inline) {
            return Err(format!(
                "{} writes the module `{name}` inline, and the item's files need it in a file of its own",
                parent.target
            ));
        }
        let line = format!("{visibility}{MODULE_KEYWORD}{name};");
        insert_declaration(&mut lines, &line, name);
        added.push(line);
    }
    let added = in_file_order(&lines, &added);
    let mut content = lines.join(newline);
    let has_text = !lines.is_empty();
    let had_last_newline = text.ends_with(LINE_FEED);
    let was_empty = text.is_empty();
    let ends_with_newline = had_last_newline || was_empty;
    let adds_newline = has_text && ends_with_newline;
    if adds_newline {
        content.push_str(newline);
    }
    Ok(ModuleFile {
        target: parent.target.clone(),
        path,
        content,
        added,
        is_new,
    })
}

/// The added lines, in the order the file holds them.
fn in_file_order(lines: &[String], added: &[String]) -> Vec<String> {
    let mut ordered = Vec::new();
    for line in lines {
        let is_added = added.contains(line);
        if is_added {
            ordered.push(line.clone());
        }
    }
    ordered
}

/// How the file declares the module, when it does, at its top level.
fn declaration_of(lines: &[String], name: &str) -> Option<Declaration> {
    for line in lines {
        let Some((declared, kind)) = declared_module(line) else {
            continue;
        };
        let is_wanted = declared == name;
        if is_wanted {
            return Some(kind);
        }
    }
    None
}

/// The module a top-level line declares: `components` for
/// `pub mod components;`.
fn declared_module(line: &str) -> Option<(&str, Declaration)> {
    let is_indented = line.starts_with(char::is_whitespace);
    if is_indented {
        return None;
    }
    let after_visibility = without_visibility(line);
    let after_keyword = after_visibility.strip_prefix(MODULE_KEYWORD)?;
    let rest = after_keyword.trim_start();
    let end = rest.find(|character: char| !is_identifier_character(character));
    let length = end.unwrap_or(rest.len());
    let name = &rest[..length];
    let has_name = !name.is_empty();
    if !has_name {
        return None;
    }
    let after_name = rest[length..].trim_start();
    let ends_here = after_name.starts_with(';');
    if ends_here {
        return Some((name, Declaration::File));
    }
    let opens_block = after_name.starts_with('{');
    let opens_later = after_name.is_empty();
    let is_inline = opens_block || opens_later;
    if is_inline {
        return Some((name, Declaration::Inline));
    }
    None
}

fn is_identifier_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_underscore = character == '_';
    is_alphanumeric || is_underscore
}

/// The line after `pub `, `pub(crate) ` and the like.
fn without_visibility(line: &str) -> &str {
    let is_restricted = line.starts_with(RESTRICTED_PUBLIC);
    if is_restricted {
        let Some(end) = line.find(')') else {
            return line;
        };
        let rest = &line[end + 1..];
        return rest.trim_start();
    }
    let Some(rest) = line.strip_prefix(PUBLIC) else {
        return line;
    };
    rest.trim_start()
}

/// Puts the line among the file's first `mod` lines, in alphabetical order
/// when they keep it, or before its first `use` line, or after its opening
/// comments and attributes.
fn insert_declaration(lines: &mut Vec<String>, line: &str, name: &str) {
    let group = first_module_group(lines);
    if let Some((start, end)) = group {
        let mut at = place_in_group(lines, start, end, name);
        let opens_group = at == start;
        if opens_group {
            at = above_attributes(lines, start);
        }
        lines.insert(at, line.to_string());
        return;
    }
    let first_use = lines.iter().position(|line| is_use_line(line));
    if let Some(index) = first_use {
        let at = above_attributes(lines, index);
        lines.insert(at, String::new());
        lines.insert(at, line.to_string());
        return;
    }
    let at = after_header(lines);
    let is_at_end = at == lines.len();
    if is_at_end {
        let last = lines.last();
        let follows_text = last.is_some_and(|text| !text.trim().is_empty());
        if follows_text {
            lines.push(String::new());
        }
        lines.push(line.to_string());
        return;
    }
    lines.insert(at, String::new());
    lines.insert(at, line.to_string());
}

/// The first and last index of the first run of `mod name;` lines that no
/// attribute sits on: a run under `#[cfg(test)]` is no place for a module
/// of the app.
fn first_module_group(lines: &[String]) -> Option<(usize, usize)> {
    let mut index = 0;
    while index < lines.len() {
        let opens_run = is_file_module_line(&lines[index]);
        if !opens_run {
            index += 1;
            continue;
        }
        let start = index;
        while index + 1 < lines.len() {
            let next = &lines[index + 1];
            let continues_run = is_file_module_line(next);
            if !continues_run {
                break;
            }
            index += 1;
        }
        let end = index;
        let is_gated = has_attribute_above(lines, start);
        if !is_gated {
            return Some((start, end));
        }
        index += 1;
    }
    None
}

fn has_attribute_above(lines: &[String], index: usize) -> bool {
    let is_first_line = index == 0;
    if is_first_line {
        return false;
    }
    let before = &lines[index - 1];
    before.starts_with(OUTER_ATTRIBUTE)
}

fn is_file_module_line(line: &str) -> bool {
    let declared = declared_module(line);
    declared.is_some_and(|(_, kind)| kind == Declaration::File)
}

/// Before the first line of the group whose module comes later in the
/// alphabet, when the group is in order, and after the group otherwise.
fn place_in_group(lines: &[String], start: usize, end: usize, name: &str) -> usize {
    let mut names = Vec::new();
    for line in &lines[start..=end] {
        let declared = declared_module(line);
        let module = declared.map(|(module, _)| module);
        names.push(module.unwrap_or_default());
    }
    let is_sorted = names.is_sorted();
    if !is_sorted {
        return end + 1;
    }
    let later = names.iter().position(|module| *module > name);
    let Some(offset) = later else {
        return end + 1;
    };
    start + offset
}

/// A `use` line at the top level, with or without `pub`.
fn is_use_line(line: &str) -> bool {
    let after_visibility = without_visibility(line);
    after_visibility.starts_with(USE_KEYWORD)
}

/// The index above the attributes, doc comments and comments that sit right
/// on top of a line, so that they stay with it.
fn above_attributes(lines: &[String], index: usize) -> usize {
    let mut at = index;
    while at > 0 {
        let before = &lines[at - 1];
        let is_attribute = before.starts_with(OUTER_ATTRIBUTE);
        let is_comment = before.starts_with(LINE_COMMENT);
        let is_inner_doc = before.starts_with(INNER_DOC);
        let belongs_above = is_attribute || is_comment;
        let stays_with_line = belongs_above && !is_inner_doc;
        if !stays_with_line {
            break;
        }
        at -= 1;
    }
    at
}

/// The index after the file's inner doc comments and attributes, and the
/// blank lines that follow them.
fn after_header(lines: &[String]) -> usize {
    let mut at = 0;
    while at < lines.len() {
        let line = &lines[at];
        let is_inner_doc = line.starts_with(INNER_DOC);
        let is_inner_attribute = line.starts_with(INNER_ATTRIBUTE);
        let is_blank = line.trim().is_empty();
        let is_header = is_inner_doc || is_inner_attribute || is_blank;
        if !is_header {
            break;
        }
        at += 1;
    }
    at
}
